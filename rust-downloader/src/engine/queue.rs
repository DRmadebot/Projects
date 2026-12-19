use super::downloader::download_file;
use crate::utils::extract_file_name;
use indicatif::MultiProgress;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::{Mutex, mpsc};

const WORKER_COUNT: usize = 4;

pub async fn process_downloads(urls: Vec<String>) {
    let client = reqwest::Client::new();
    let mut handles = Vec::new();

    let multi = MultiProgress::new();

    let (tx, rx) = mpsc::channel::<String>(10);
    let receiver = Arc::new(Mutex::new(rx));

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
        let worker_client = client.clone();
        let worker_handle = tokio::spawn(async move {
            loop {
                let url = {
                    let mut rc = worker_receiver.lock().await;
                    rc.recv().await
                };
                match url {
                    Some(s) => {
                        let file_name = match extract_file_name(&s) {
                            Some(name) => name,
                            None => {
                                let _ = worker_multi.println(format!(
                                    "Worker {}: Failed {}: could not determine filename",
                                    worker_id, s
                                ));
                                continue;
                            }
                        };
                        let dest = Path::new(file_name);
                        match download_file(&worker_client, &s, dest, worker_multi.clone()).await {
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
