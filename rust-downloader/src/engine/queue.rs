use super::downloader::download_file;
use super::manager::{DownloadControl, DownloadStatus, Progress, SharedDownloadManager};
use crate::config::Config;
use crate::storage::database::SharedDatabase;
use std::time::Duration;

use super::events::{Event, Events};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::{Mutex, mpsc, watch};

pub struct Request {
    /// `Some` when resuming a download that is already in the database.
    pub id: Option<i64>,
    pub url: String,
    pub dest: PathBuf,
}
pub struct Job {
    pub id: i64,
    pub url: String,
    pub control_rx: watch::Receiver<DownloadControl>,
    pub status_tx: watch::Sender<DownloadStatus>,
    pub progress_tx: watch::Sender<Progress>,
    pub dest: PathBuf, // inside Job, below url
}

pub async fn process_downloads(
    mut requests: mpsc::UnboundedReceiver<Request>,
    manager: SharedDownloadManager,
    db: SharedDatabase,
    events: Events,
    config: Config,
) -> usize {
    let producer_db = db.clone();

    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(config.connect_timeout_secs))
        .read_timeout(Duration::from_secs(config.read_timeout_secs))
        .build()
        .expect("failed to set up the HTTP client");

    let mut handles = Vec::new();

    let (tx, rx) = mpsc::unbounded_channel::<Job>();
    let receiver = Arc::new(Mutex::new(rx));
    let producer_manager = manager.clone();
    let mut monitors = Vec::new();

    let producer_events = events.clone();

    let producer_handle = tokio::spawn(async move {
        let mut failed = 0;
        while let Some(request) = requests.recv().await {
            let Request { id, url, dest } = request;

            if producer_manager.lock().await.is_active_destination(&dest) {
                let _ = producer_events.send(Event::Warning(format!(
                    "{} is already being downloaded",
                    dest.display()
                )));
                failed += 1;
                continue;
            }

            let id = match id {
                Some(id) => id, // resuming: reuse the row
                None => {
                    let filename = dest
                        .file_name()
                        .map(|name| name.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    let destination = dest.to_string_lossy().into_owned();
                    let created_at = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs()
                        .to_string();

                    let db = producer_db.clone();
                    let url_for_db = url.clone();

                    let result = tokio::task::spawn_blocking(move || {
                        let conn = db.lock().map_err(|e| e.to_string())?;
                        crate::storage::downloads::insert_download(
                            &conn,
                            &url_for_db,
                            &filename,
                            &destination,
                            "queued",
                            &created_at,
                        )
                        .map_err(|e| e.to_string())
                    })
                    .await;

                    match result {
                        Ok(Ok(id)) => id,
                        Ok(Err(error)) => {
                            let _ = producer_events.send(Event::Warning(format!(
                                "Failed to create database record: {error}"
                            )));
                            failed += 1;
                            continue;
                        }
                        Err(error) => {
                            let _ = producer_events.send(Event::Warning(format!(
                                "Failed to create database record: {error}"
                            )));
                            failed += 1;
                            continue;
                        }
                    }
                }
            };

            let (control_rx, status_tx, status_rx) = {
                let mut manager = producer_manager.lock().await;

                let (control_rx, status_tx) = manager.add_download(id, url.clone(), dest.clone());

                let Some(task) = manager.get_download(id) else {
                    let _ = producer_events.send(Event::Warning(format!(
                        "Download {id} was not found in manager"
                    )));
                    continue;
                };

                let status_rx = task.status_rx.clone();

                (control_rx, status_tx, status_rx)
            };

            let monitor_db = producer_db.clone();
            let monitor_events = producer_events.clone();
            let (progress_tx, progress_rx) = watch::channel(Progress::default());

            monitors.push(tokio::spawn(async move {
                monitor_download_status(id, status_rx, progress_rx, monitor_db, monitor_events)
                    .await;
            }));

            let job = Job {
                id,
                url,
                dest,
                control_rx,
                status_tx,
                progress_tx,
            };

            if tx.send(job).is_err() {
                let _ = producer_events.send(Event::Warning(format!("Job dropped: {id}")));
                break;
            }
        }

        (monitors, failed)
    });
    for _ in 0..config.workers {
        let max_retries = config.retries;
        let worker_receiver = Arc::clone(&receiver);
        let worker_events = events.clone();
        let worker_client = client.clone();
        let worker_db = db.clone();
        let worker_handle = tokio::spawn(async move {
            let mut failed = 0;
            loop {
                let job = {
                    let mut rc = worker_receiver.lock().await;
                    rc.recv().await
                };
                match job {
                    Some(job) => {
                        let status_tx = job.status_tx.clone();
                        match download_file(
                            &worker_client,
                            &job.url,
                            &job.dest,
                            job.id,
                            worker_events.clone(),
                            job.control_rx,
                            status_tx.clone(),
                            job.progress_tx,
                            max_retries,
                        )
                        .await
                        {
                            Ok(_) => {}
                            Err(e) => {
                                failed += 1;
                                let error_message = e.to_string();

                                // Keep the ID and URL available after the move closure.
                                let download_id = job.id;
                                let error_for_db = error_message.clone();

                                // Clone the DB handle for this specific blocking task.
                                let error_db = worker_db.clone();

                                let result = tokio::task::spawn_blocking(move || {
                                    let conn = error_db.lock().map_err(|e| e.to_string())?;

                                    crate::storage::downloads::update_download_error(
                                        &conn,
                                        download_id,
                                        &error_for_db,
                                    )
                                    .map_err(|e| e.to_string())?;

                                    Ok::<(), String>(())
                                })
                                .await;

                                match result {
                                    Ok(Ok(())) => {}
                                    Ok(Err(error)) => {
                                        let _ = worker_events.send(Event::Warning(format!(
                                            "Failed to create database record: {error}"
                                        )));
                                    }
                                    Err(error) => {
                                        let _ = worker_events.send(Event::Warning(format!(
                                            "Failed to create database record: {error}"
                                        )));
                                    }
                                }

                                status_tx.send_replace(DownloadStatus::Failed);

                                let _ = worker_events.send(Event::Failed {
                                    id: job.id,
                                    error: error_message,
                                });
                            }
                        }
                    }
                    None => break,
                }
            }
            failed
        });
        handles.push(worker_handle);
    }

    let mut failed = 0;
    for handle in handles {
        match handle.await {
            Ok(count) => failed += count,
            Err(err) => {
                let _ = events.send(Event::Warning(format!("Worker task failed: {err}")));
                failed += 1;
            }
        }
    }
    match producer_handle.await {
        Ok((monitors, not_queued)) => {
            failed += not_queued;
            for monitor in monitors {
                let _ = monitor.await;
            }
        }
        Err(err) => {
            let _ = events.send(Event::Warning(format!("Producer task failed: {err}")));
            failed += 1;
        }
    }
    failed
}

fn status_to_string(status: DownloadStatus) -> &'static str {
    match status {
        DownloadStatus::Queued => "queued",
        DownloadStatus::Downloading => "downloading",
        DownloadStatus::Paused => "paused",
        DownloadStatus::Completed => "completed",
        DownloadStatus::Failed => "failed",
        DownloadStatus::Cancelled => "cancelled",
    }
}

async fn monitor_download_status(
    id: i64,
    mut status_rx: watch::Receiver<DownloadStatus>,
    progress_rx: watch::Receiver<Progress>,
    db: SharedDatabase,
    events: Events,
) {
    let mut ticker = tokio::time::interval(std::time::Duration::from_secs(1));
    let mut saved = Progress::default();

    loop {
        // `None` means only the timer fired.
        let status = tokio::select! {
            changed = status_rx.changed() => {
                if changed.is_err() {
                    break;
                }
                Some(*status_rx.borrow_and_update())
            }
            _ = ticker.tick() => None,
        };

        let progress = *progress_rx.borrow();

        if status.is_none() && progress == saved {
            continue;
        }

        let db = db.clone();
        let result = tokio::task::spawn_blocking(move || {
            let conn = db.lock().map_err(|e| e.to_string())?;

            crate::storage::downloads::update_download_progress(
                &conn,
                id,
                progress.downloaded as i64,
                progress.total.map(|total| total as i64),
            )
            .map_err(|e| e.to_string())?;

            if let Some(status) = status {
                crate::storage::downloads::update_download_status(
                    &conn,
                    id,
                    status_to_string(status),
                )
                .map_err(|e| e.to_string())?;
            }

            if status == Some(DownloadStatus::Completed) {
                let completed_at = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs()
                    .to_string();

                crate::storage::downloads::update_download_completion(&conn, id, &completed_at)
                    .map_err(|e| e.to_string())?;
            }

            Ok::<(), String>(())
        })
        .await;

        match result {
            Ok(Ok(())) => saved = progress,
            Ok(Err(error)) => {
                let _ = events.send(Event::Warning(format!(
                    "Failed to save download {id}: {error}"
                )));
            }
            Err(error) => {
                let _ = events.send(Event::Warning(format!(
                    "Save task failed for {id}: {error}"
                )));
            }
        }

        if matches!(
            status,
            Some(DownloadStatus::Completed | DownloadStatus::Failed | DownloadStatus::Cancelled)
        ) {
            break;
        }
    }
}
