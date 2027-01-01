use super::events::{Event, Events};
use super::manager::{DownloadControl, DownloadStatus, Progress};
use crate::utils::finalize_download;
use crate::utils::stable_hash;
use futures_util::StreamExt;
use reqwest::Client;
use reqwest::header::{ETAG, IF_RANGE, LAST_MODIFIED, RANGE};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use tokio::sync::watch;

#[allow(clippy::too_many_arguments)]
pub async fn download_file(
    client: &Client,
    url: &str,
    dest: &Path,
    id: i64,
    events: Events,
    mut control_rx: watch::Receiver<DownloadControl>,
    status_tx: watch::Sender<DownloadStatus>,
    progress_tx: watch::Sender<Progress>,
    max_retries: u32,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let parsed_url = reqwest::Url::parse(url)?;

    if parsed_url.scheme() != "http" && parsed_url.scheme() != "https" {
        return Err("Only HTTP and HTTPS URLs are supported".into());
    }

    let mut partial_path = dest.as_os_str().to_owned();

    partial_path.push(format!(".{:016x}.part", stable_hash(url)));

    let partial_path = std::path::PathBuf::from(partial_path);
    let validator_path = partial_path.with_extension("validator");
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let note = |text: String| {
        let _ = events.send(Event::Note { id, text });
    };
    let report = |downloaded: u64, total: Option<u64>| {
        progress_tx.send_replace(Progress { downloaded, total });
        let _ = events.send(Event::Progress {
            id,
            downloaded,
            total,
        });
    };

    let name = dest
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let _ = events.send(Event::Started { id, name });

    let mut retries = 0;

    loop {
        let mut control = *control_rx.borrow_and_update();

        while control == DownloadControl::Paused {
            status_tx.send_replace(DownloadStatus::Paused);
            note("Paused".into());

            if control_rx.changed().await.is_err() {
                return Err("Control channel closed".into());
            }

            control = *control_rx.borrow_and_update();
        }

        if control == DownloadControl::Cancelled {
            let _ = std::fs::remove_file(&partial_path);
            let _ = std::fs::remove_file(&validator_path);

            status_tx.send_replace(DownloadStatus::Cancelled);
            let _ = events.send(Event::Cancelled { id });

            return Ok(());
        }

        status_tx.send_replace(DownloadStatus::Downloading);
        note("Downloading".into());

        let mut offset = match std::fs::metadata(&partial_path) {
            Ok(metadata) => metadata.len(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => 0,
            Err(error) => return Err(error.into()),
        };

        let mut request = client.get(parsed_url.clone());

        if offset > 0 {
            if let Ok(validator) = std::fs::read_to_string(&validator_path) {
                request = request.header(IF_RANGE, validator);
            }
            request = request.header(RANGE, format!("bytes={offset}-"));
        }

        let response = match request.send().await {
            Ok(response) if response.status().is_server_error() && retries < max_retries => {
                retries += 1;
                note(format!("Server error, retry {retries}/{max_retries}"));
                tokio::time::sleep(backoff(retries)).await;
                continue;
            }
            Ok(response) => response,
            Err(error) if !error.is_builder() && !error.is_redirect() && retries < max_retries => {
                retries += 1;
                note(format!("Connection lost, retry {retries}/{max_retries}"));
                tokio::time::sleep(backoff(retries)).await;
                continue;
            }
            Err(error) => return Err(error.into()),
        };

        if offset > 0 && response.status() == reqwest::StatusCode::RANGE_NOT_SATISFIABLE {
            let server_size = response
                .headers()
                .get(reqwest::header::CONTENT_RANGE)
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.strip_prefix("bytes */"))
                .and_then(|size| size.parse::<u64>().ok());

            if server_size == Some(offset) {
                let final_path = finalize_download(&partial_path, dest)?;
                let _ = std::fs::remove_file(&validator_path);
                report(offset, Some(offset));
                status_tx.send_replace(DownloadStatus::Completed);
                let _ = events.send(Event::Finished {
                    id,
                    path: final_path,
                });
                return Ok(());
            }

            if server_size.is_some() {
                std::fs::remove_file(&partial_path)?;
                continue;
            }
        }
        if offset > 0 {
            if response.status() == reqwest::StatusCode::PARTIAL_CONTENT {
                let content_range = response
                    .headers()
                    .get(reqwest::header::CONTENT_RANGE)
                    .ok_or("Missing Content-Range header")?
                    .to_str()?;

                let expected_prefix = format!("bytes {offset}-");

                if !content_range.starts_with(&expected_prefix) {
                    return Err("Unexpected Content-Range offset".into());
                }
            } else if response.status() == reqwest::StatusCode::OK {
                // Server ignored Range. Restart from the beginning.
                offset = 0;
            } else {
                response.error_for_status_ref()?;
                return Err("Unexpected HTTP response".into());
            }
        } else {
            response.error_for_status_ref()?;
        }

        if offset == 0 {
            let headers = response.headers();
            let validator = headers
                .get(ETAG)
                .and_then(|value| value.to_str().ok())
                .filter(|etag| !etag.starts_with("W/"))
                .or_else(|| {
                    headers
                        .get(LAST_MODIFIED)
                        .and_then(|value| value.to_str().ok())
                });

            match validator {
                Some(validator) => std::fs::write(&validator_path, validator)?,
                None => {
                    let _ = std::fs::remove_file(&validator_path);
                }
            }
        }

        let total_size = response.content_length().map(|size| size + offset);

        report(offset, total_size);
        let mut stream = response.bytes_stream();

        let mut file = OpenOptions::new()
            .create(true)
            .append(offset > 0)
            .truncate(offset == 0)
            .write(true)
            .open(&partial_path)?;

        let mut paused = false;
        let mut cancelled = false;
        let mut completed = false;
        let mut stream_error = None;

        loop {
            tokio::select! {
                chunk = stream.next() => {
                    match chunk {
                        Some(Ok(chunk)) => {
                            file.write_all(&chunk)?;
                            let downloaded = progress_tx.borrow().downloaded + chunk.len() as u64;
                            report(downloaded, total_size);
                        }
                        Some(Err(error)) => {
                            stream_error = Some(error);
                            break;
                        }
                        None => {
                            completed = true;
                            break;
                        }
                    }
                }

                changed = control_rx.changed() => {
                    if changed.is_err() {
                        return Err("Control channel closed".into());
                    }

                    match *control_rx.borrow_and_update() {
                        DownloadControl::Running => {}
                        DownloadControl::Paused => {
                            paused = true;
                            break;
                        }
                        DownloadControl::Cancelled => {
                            cancelled = true;
                            break;
                        }
                    }
                }
            }
        }

        file.flush()?;
        drop(file);

        if cancelled {
            let _ = std::fs::remove_file(&partial_path);
            let _ = std::fs::remove_file(&validator_path);
            status_tx.send_replace(DownloadStatus::Cancelled);
            let _ = events.send(Event::Cancelled { id });
            return Ok(());
        }

        if paused {
            status_tx.send_replace(DownloadStatus::Paused);
            note("Paused".into());
            continue;
        }

        if let Some(error) = stream_error {
            if retries >= max_retries {
                return Err(error.into());
            }
            retries += 1;
            note(format!("Connection lost, retry {retries}/{max_retries}"));
            tokio::time::sleep(backoff(retries)).await;
            continue;
        }

        if completed {
            let final_path = finalize_download(&partial_path, dest)?;
            let _ = std::fs::remove_file(&validator_path);
            status_tx.send_replace(DownloadStatus::Completed);
            let _ = events.send(Event::Finished {
                id,
                path: final_path,
            });
            return Ok(());
        }
    }
}

fn backoff(retries: u32) -> std::time::Duration {
    std::time::Duration::from_secs(1 << retries.min(5))
}
