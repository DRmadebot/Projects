use super::downloader::download_file;
use super::manager::{DownloadControl, DownloadStatus, Progress, SharedDownloadManager};
use crate::storage::database::SharedDatabase;
use crate::utils::extract_file_name;

use indicatif::MultiProgress;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::{Mutex, mpsc, watch};
pub struct Job {
    pub id: i64,
    pub url: String,
    pub control_rx: watch::Receiver<DownloadControl>,
    pub status_tx: watch::Sender<DownloadStatus>,
    pub progress_tx: watch::Sender<Progress>,
}

const WORKER_COUNT: usize = 4;

pub async fn process_downloads(
    urls: Vec<String>,
    manager: SharedDownloadManager,
    db: SharedDatabase,
) {
    let producer_db = db.clone();
    let client = reqwest::Client::new();
    let mut handles = Vec::new();

    let multi = MultiProgress::new();

    let (tx, rx) = mpsc::channel::<Job>(10);
    let receiver = Arc::new(Mutex::new(rx));
    let producer_manager = manager.clone();
    let mut monitors = Vec::new();

    let producer_handle = tokio::spawn(async move {
        for url in urls {
            let filename = extract_file_name(&url).unwrap_or("unknown").to_string();

            let created_at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs()
                .to_string();

            let db = producer_db.clone();
            let url_for_db = url.clone();
            let filename_for_db = filename.clone();

            let result = tokio::task::spawn_blocking(move || {
                let conn = db.lock().map_err(|e| e.to_string())?;

                crate::storage::downloads::insert_download(
                    &conn,
                    &url_for_db,
                    &filename_for_db,
                    ".",
                    "queued",
                    &created_at,
                )
                .map_err(|e| e.to_string())
            })
            .await;

            let id = match result {
                Ok(Ok(id)) => id,
                Ok(Err(error)) => {
                    eprintln!("Failed to create database record: {error}");
                    continue;
                }
                Err(error) => {
                    eprintln!("Database task failed: {error}");
                    continue;
                }
            };

            let (control_rx, status_tx, status_rx) = {
                let mut manager = producer_manager.lock().await;

                let (control_rx, status_tx) = manager.add_download(id, url.clone());

                let Some(task) = manager.get_download(id) else {
                    eprintln!("Download {id} was not found in manager");
                    continue;
                };

                let status_rx = task.status_rx.clone();

                (control_rx, status_tx, status_rx)
            };

            let monitor_db = producer_db.clone();

            let (progress_tx, progress_rx) = watch::channel(Progress::default());

            monitors.push(tokio::spawn(async move {
                monitor_download_status(id, status_rx, progress_rx, monitor_db).await;
            }));

            let job = Job {
                id,
                url,
                control_rx,
                status_tx,
                progress_tx,
            };

            if tx.send(job).await.is_err() {
                println!("Job dropped: {}", id);
                break;
            }
        }
        monitors
    });
    for worker_id in 0..WORKER_COUNT {
        let worker_receiver = Arc::clone(&receiver);
        let worker_multi = multi.clone();
        let worker_client = client.clone();
        let worker_db = db.clone();
        let worker_handle = tokio::spawn(async move {
            loop {
                let job = {
                    let mut rc = worker_receiver.lock().await;
                    rc.recv().await
                };
                match job {
                    Some(job) => {
                        let file_name = match extract_file_name(&job.url) {
                            Some(name) => name,
                            None => {
                                let _ = worker_multi.println(format!(
                                    "Worker {}: Failed {}: could not determine filename",
                                    worker_id, job.id
                                ));
                                job.status_tx.send_replace(DownloadStatus::Failed);
                                continue;
                            }
                        };
                        let dest = Path::new(file_name);
                        let status_tx = job.status_tx.clone();
                        match download_file(
                            &worker_client,
                            &job.url,
                            dest,
                            worker_multi.clone(),
                            job.control_rx,
                            status_tx.clone(),
                            job.progress_tx,
                        )
                        .await
                        {
                            Ok(_) => {
                                let _ = worker_multi.println(format!(
                                    "Worker {}: Download successful: {} (ID: {})",
                                    worker_id, job.url, job.id
                                ));
                            }
                            Err(e) => {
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
                                        eprintln!(
                                            "Failed to save error for {download_id}: {error}"
                                        );
                                    }
                                    Err(error) => {
                                        eprintln!(
                                            "Database task failed for {download_id}: {error}"
                                        );
                                    }
                                }

                                status_tx.send_replace(DownloadStatus::Failed);

                                let _ = worker_multi.println(format!(
                                    "Worker {}: Failed {}: {}",
                                    worker_id, job.url, error_message
                                ));
                            }
                        }
                    }
                    None => break,
                }
            }
        });
        handles.push(worker_handle);
    }

    for handle in handles {
        if let Err(err) = handle.await {
            println!("Task failed: {}", err);
        }
    }
    match producer_handle.await {
        Ok(monitors) => {
            for monitor in monitors {
                let _ = monitor.await;
            }
        }
        Err(err) => println!("Producer failed: {err}"),
    }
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
            Ok(Err(error)) => eprintln!("Failed to persist download {id}: {error}"),
            Err(error) => eprintln!("Persistence task failed for {id}: {error}"),
        }

        if matches!(
            status,
            Some(DownloadStatus::Completed | DownloadStatus::Failed | DownloadStatus::Cancelled)
        ) {
            break;
        }
    }
}
