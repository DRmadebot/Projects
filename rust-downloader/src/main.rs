use engine::manager::{DownloadManager, SharedDownloadManager};
use std::sync::Arc;
use tokio::sync::{Mutex, mpsc};

mod engine;
mod storage;
mod utils;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = storage::database::initialize_database()?;

    let urls: Vec<String> = std::env::args().skip(1).collect();

    if urls.is_empty() {
        println!("Usage: rust-downloader <URL>...");
        return Ok(());
    }

    let manager: SharedDownloadManager = Arc::new(Mutex::new(DownloadManager::new()));

    // A plain thread for stdin, so a pending read never blocks shutdown.
    let (line_tx, mut line_rx) = mpsc::unbounded_channel::<String>();

    std::thread::spawn(move || {
        for line in std::io::stdin().lines() {
            let Ok(line) = line else { break };
            if line_tx.send(line).is_err() {
                break;
            }
        }
    });

    let mut download_handle = tokio::spawn(engine::queue::process_downloads(
        urls,
        manager.clone(),
        db.clone(),
    ));

    loop {
        tokio::select! {
            result = &mut download_handle => {
                if let Err(error) = result {
                    eprintln!("Download processing failed: {error}");
                }
                break;
            }
            // If stdin closes, this branch is skipped and downloads carry on.
            Some(line) = line_rx.recv() => {
                handle_command(&line, &manager).await;
            }
        }
    }
    Ok(())
}

async fn handle_command(line: &str, manager: &SharedDownloadManager) {
    let manager = manager.lock().await;
    let parts: Vec<&str> = line.split_whitespace().collect();

    match parts.as_slice() {
        [] => {}
        ["list"] => {
            let mut tasks = manager.get_all_downloads();
            tasks.sort_by_key(|task| task.id);
            for task in tasks {
                println!("{} {:?} {}", task.id, *task.status_rx.borrow(), task.url);
            }
        }
        [command @ ("pause" | "resume" | "cancel"), id] => {
            let Ok(id) = id.parse::<i64>() else {
                println!("Invalid ID: {id}");
                return;
            };
            let result = match *command {
                "pause" => manager.pause_download(id),
                "resume" => manager.resume_download(id),
                _ => manager.cancel_download(id),
            };
            if let Err(error) = result {
                println!("{command} failed: {error:?}");
            }
        }
        _ => println!("Commands: list | pause <id> | resume <id> | cancel <id>"),
    }
}
