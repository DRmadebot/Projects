use super::manager::{DownloadControl, DownloadStatus, Progress};
use futures_util::StreamExt;
use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use reqwest::Client;
use reqwest::header::RANGE;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use tokio::sync::watch;
pub async fn download_file(
    client: &Client,
    url: &str,
    dest: &Path,
    multi_bar: MultiProgress,
    mut control_rx: watch::Receiver<DownloadControl>,
    status_tx: watch::Sender<DownloadStatus>,
    progress_tx: watch::Sender<Progress>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let parsed_url = reqwest::Url::parse(url)?;

    if parsed_url.scheme() != "http" && parsed_url.scheme() != "https" {
        return Err("Only HTTP and HTTPS URLs are supported".into());
    }

    let mut partial_path = dest.as_os_str().to_owned();
    partial_path.push(".part");

    let partial_path = std::path::PathBuf::from(partial_path);

    let pb = multi_bar.add(ProgressBar::new_spinner());

    pb.enable_steady_tick(std::time::Duration::from_millis(100));

    pb.set_style(ProgressStyle::with_template(
        "{spinner} Downloaded: {bytes} | Speed: {bytes_per_sec} {msg}",
    )?);

    loop {
        let mut control = *control_rx.borrow_and_update();

        while control == DownloadControl::Paused {
            status_tx.send_replace(DownloadStatus::Paused);
            pb.set_message("Paused");

            if control_rx.changed().await.is_err() {
                return Err("Control channel closed".into());
            }

            control = *control_rx.borrow_and_update();
        }

        if control == DownloadControl::Cancelled {
            let _ = std::fs::remove_file(&partial_path);

            status_tx.send_replace(DownloadStatus::Cancelled);
            pb.finish_with_message("Cancelled");

            return Ok(());
        }

        status_tx.send_replace(DownloadStatus::Downloading);
        pb.set_message("Downloading");

        let mut offset = match std::fs::metadata(&partial_path) {
            Ok(metadata) => metadata.len(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => 0,
            Err(error) => return Err(error.into()),
        };

        let mut request = client.get(parsed_url.clone());

        if offset > 0 {
            request = request.header(RANGE, format!("bytes={offset}-"));
        }

        let response = request.send().await?;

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

        let total_size = response.content_length().map(|size| size + offset);

        if let Some(size) = total_size {
            pb.set_length(size);

            pb.set_style(ProgressStyle::with_template(
                "{bar:40.cyan/blue} {percent}% {bytes}/{total_bytes} {bytes_per_sec} {msg}",
            )?);
        }
        pb.set_position(offset);
        progress_tx.send_replace(Progress {
            downloaded: offset,
            total: total_size,
        });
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

        loop {
            tokio::select! {
                chunk = stream.next() => {
                    match chunk {
                        Some(Ok(chunk)) => {
                            file.write_all(&chunk)?;
                            pb.inc(chunk.len() as u64);
                            progress_tx.send_modify(|p| p.downloaded += chunk.len() as u64);
                        }
                        Some(Err(error)) => {
                            return Err(error.into());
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
            status_tx.send_replace(DownloadStatus::Cancelled);
            pb.finish_with_message("Cancelled");
            return Ok(());
        }

        if paused {
            status_tx.send_replace(DownloadStatus::Paused);
            pb.set_message("Paused");
            continue;
        }

        if completed {
            std::fs::rename(&partial_path, dest)?;
            status_tx.send_replace(DownloadStatus::Completed);
            pb.finish_with_message("Download complete");
            return Ok(());
        }
    }
}
