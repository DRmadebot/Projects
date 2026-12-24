use engine::manager::{DownloadManager, SharedDownloadManager};
use engine::queue::Request;
use std::sync::Arc;
use tokio::sync::{Mutex, mpsc};
mod engine;
mod storage;
mod utils;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = storage::database::initialize_database()?;
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();

    let requests = match args.as_slice() {
        ["history"] => {
            let conn = db.lock().map_err(|e| e.to_string())?;
            print_history(&conn)?;
            return Ok(());
        }
        ["resume", id] => {
            let conn = db.lock().map_err(|e| e.to_string())?;
            storage::downloads::mark_interrupted(&conn)?;
            vec![saved_request(&conn, id.parse()?)?]
        }
        pairs if !pairs.is_empty() && pairs.len() % 2 == 0 => {
            let mut requests: Vec<Request> = Vec::new();
            for pair in pairs.chunks(2) {
                utils::parse_download_url(pair[0])?;
                let dest = std::path::absolute(pair[1])?;
                if dest.is_dir() {
                    return Err(format!("{} is a folder; give a file name", dest.display()).into());
                }
                if requests.iter().any(|r| r.dest == dest) {
                    return Err(format!("{} is used twice", dest.display()).into());
                }
                requests.push(Request {
                    id: None,
                    url: pair[0].to_string(),
                    dest,
                });
            }
            let conn = db.lock().map_err(|e| e.to_string())?;
            storage::downloads::mark_interrupted(&conn)?;
            requests
        }
        _ => {
            println!("Usage: rust-downloader <URL> <DEST> [<URL> <DEST>...]");
            println!("       rust-downloader resume <ID>");
            println!("       rust-downloader history");
            return Ok(());
        }
    };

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
        requests,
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

fn saved_request(
    conn: &rusqlite::Connection,
    id: i64,
) -> Result<Request, Box<dyn std::error::Error>> {
    let record = storage::downloads::get_download_by_id(conn, id)?
        .ok_or_else(|| format!("No download with ID {id}"))?;

    if !["paused", "interrupted", "failed"].contains(&record.status.as_str()) {
        return Err(format!("Download {id} is {}, so it can't be resumed", record.status).into());
    }

    let dest = std::path::PathBuf::from(record.destination);
    if dest.is_dir() {
        return Err("This is an old record with no saved file path".into());
    }

    storage::downloads::clear_download_error(conn, id)?;

    Ok(Request {
        id: Some(id),
        url: record.url,
        dest,
    })
}

fn print_history(conn: &rusqlite::Connection) -> Result<(), rusqlite::Error> {
    for record in storage::downloads::get_all_downloads(conn)? {
        let total = record
            .total_size
            .map_or("?".to_string(), |total| total.to_string());

        println!(
            "{} {} {}/{} bytes {}",
            record.id, record.status, record.downloaded_bytes, total, record.url
        );

        if let Some(error) = record.error {
            println!("    error: {error}");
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
