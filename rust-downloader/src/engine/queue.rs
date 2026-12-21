use super::downloader::download_file;
use super::manager::{DownloadControl, DownloadStatus, SharedDownloadManager};
use crate::utils::extract_file_name;

use indicatif::MultiProgress;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::{Mutex, mpsc, watch};
pub struct Job {
    pub id: u64,
    pub url: String,
    pub control_rx: watch::Receiver<DownloadControl>,
    pub status_tx: watch::Sender<DownloadStatus>,
}

const WORKER_COUNT: usize = 4;

pub async fn process_downloads(urls: Vec<String>, manager: SharedDownloadManager) {
    let client = reqwest::Client::new();
    let mut handles = Vec::new();

    let multi = MultiProgress::new();

    let (tx, rx) = mpsc::channel::<Job>(10);
    let receiver = Arc::new(Mutex::new(rx));
    let producer_manager = manager.clone();
    let producer_handle = tokio::spawn(async move {
        for url in urls {
            let (id, control_rx, status_tx) = {
                let mut manager = producer_manager.lock().await;
                manager.add_download(url.clone())
            };

            let job = Job {
                id,
                url,
                control_rx,
                status_tx,
            };

            if tx.send(job).await.is_err() {
                println!("Job dropped: {}", id);
                return;
            }
        }
    });
    handles.push(producer_handle);
    for worker_id in 0..WORKER_COUNT {
        let worker_receiver = Arc::clone(&receiver);
        let worker_multi = multi.clone();
        let worker_client = client.clone();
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
                                status_tx.send_replace(DownloadStatus::Failed);

                                let _ = worker_multi.println(format!(
                                    "Worker {}: Failed {}: {}",
                                    worker_id, job.url, e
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
}
