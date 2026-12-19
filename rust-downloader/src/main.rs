use futures_util::StreamExt;
use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use std::fs::OpenOptions;
use std::io::Write;
use std::sync::Arc;
use tokio::sync::{Mutex, mpsc};

#[tokio::main]
async fn main() {
    let urls: Vec<String> = std::env::args().skip(1).collect();

    let num_args = urls.len();

    let mut handles = Vec::new();

    let multi = MultiProgress::new();

    if num_args < 1 {
        println!("Usage: rust-downloader <URL>");
        return;
    }

    let (tx, rx) = mpsc::channel::<String>(10);
    let receiver = Arc::new(Mutex::new(rx));
    const WORKER_COUNT: usize = 4;

    let producer_handle = tokio::spawn(async move {
        for url in urls {
            if tx.send(url).await.is_err() {
                println!("dropped");
                return;
            }
        }
    });
    handles.push(producer_handle);
    for worker_id in 0..WORKER_COUNT {
        let worker_receiver = Arc::clone(&receiver);
        let worker_multi = multi.clone();
        let worker_handle = tokio::spawn(async move {
            loop {
                let url = {
                    let mut rc = worker_receiver.lock().await;
                    rc.recv().await
                };
                match url {
                    Some(s) => match check_url(&s, worker_multi.clone()).await {
                        Ok(_) => {
                            let _ = worker_multi.println(format!(
                                "Worker {}: Download successful: {}",
                                worker_id, s
                            ));
                        }
                        Err(e) => {
                            let _ = worker_multi
                                .println(format!("Worker {}: Failed {}: {}", worker_id, s, e));
                        }
                    },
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
}

async fn check_url(
    url: &str,
    multi_bar: MultiProgress,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let client = reqwest::Client::new();
    let response = client.get(url).send().await?.error_for_status()?;
    let total_size: Option<u64> = response.content_length();

    let pb = match total_size {
        Some(size) => ProgressBar::new(size),
        None => {
            let s = ProgressBar::new_spinner();
            s.enable_steady_tick(std::time::Duration::from_millis(100));
            s
        }
    };
    let pb = multi_bar.add(pb);

    let ps = match total_size {
        Some(_size) => ProgressStyle::with_template(
            "{bar:40.cyan/blue} {percent}% {bytes}/{total_bytes} {bytes_per_sec} {msg}",
        ),
        None => {
            ProgressStyle::with_template("{spinner} Downloaded: {bytes} | Speed: {bytes_per_sec}")
        }
    }?;

    pb.set_style(ps);
    let mut stream = response.bytes_stream();

    let file_name = extract_file_name(url).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Could not determine filename from URL",
        )
    })?;

    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(file_name)?;
    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;

        file.write_all(&chunk)?;

        pb.inc(chunk.len() as u64);
    }
    pb.finish_with_message("Download complete");

    Ok(())
}

fn extract_file_name(url: &str) -> Option<&str> {
    url.rsplit('/').next().filter(|file| !file.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_filename_from_url() {
        assert_eq!(
            extract_file_name("https://example.com/files/report.pdf"),
            Some("report.pdf")
        );
    }

    #[test]
    fn returns_none_for_trailing_slash() {
        assert_eq!(extract_file_name("https://example.com/files/"), None);
    }

    #[test]
    fn returns_none_for_root_url() {
        assert_eq!(extract_file_name("https://example.com/"), None);
    }
}
