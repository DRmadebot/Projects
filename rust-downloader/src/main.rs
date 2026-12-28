use clap::{Parser, Subcommand};
use engine::manager::{DownloadManager, SharedDownloadManager};
use engine::queue::Request;
use std::process::ExitCode;
use std::sync::Arc;
use tokio::sync::{Mutex, mpsc};
mod engine;
mod storage;
mod utils;

#[derive(Parser)]
#[command(name = "bytedown", version, about = "Concurrent download manager")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Download one or more files
    Get {
        /// Pairs of URL and destination file
        #[arg(required = true, num_args = 1.., value_name = "URL DEST")]
        pairs: Vec<String>,
    },
    /// Resume a paused, interrupted or failed download
    Resume { id: i64 },
    /// List past downloads
    History,
}

#[tokio::main]
async fn main() -> ExitCode {
    // parse() handles --help, --version and bad arguments, then exits.
    let cli = Cli::parse();

    match run(cli.command).await {
        Ok(0) => ExitCode::SUCCESS,
        Ok(failed) => {
            eprintln!("{failed} download(s) failed");
            ExitCode::FAILURE
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Returns how many downloads failed.
async fn run(command: Command) -> Result<usize, Box<dyn std::error::Error>> {
    let db = storage::database::initialize_database()?;

    let requests = match command {
        Command::History => {
            let conn = db.lock().map_err(|e| e.to_string())?;
            print_history(&conn)?;
            return Ok(0);
        }
        Command::Resume { id } => {
            let conn = db.lock().map_err(|e| e.to_string())?;
            storage::downloads::mark_interrupted(&conn)?;
            vec![saved_request(&conn, id)?]
        }
        Command::Get { pairs } => {
            if pairs.len() % 2 != 0 {
                return Err("every URL needs a destination file".into());
            }
            let mut requests: Vec<Request> = Vec::new();
            for pair in pairs.chunks(2) {
                utils::parse_download_url(&pair[0])?;
                let dest = std::path::absolute(&pair[1])?;
                if dest.is_dir() {
                    return Err(format!("{} is a folder; give a file name", dest.display()).into());
                }
                if requests.iter().any(|r| r.dest == dest) {
                    return Err(format!("{} is used twice", dest.display()).into());
                }
                requests.push(Request {
                    id: None,
                    url: pair[0].clone(),
                    dest,
                });
            }
            let conn = db.lock().map_err(|e| e.to_string())?;
            storage::downloads::mark_interrupted(&conn)?;
            requests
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

    let failed = loop {
        tokio::select! {
            result = &mut download_handle => {
                break result?;
            }
            // If stdin closes, this branch is skipped and downloads carry on.
            Some(line) = line_rx.recv() => {
                handle_command(&line, &manager).await;
            }
        }
    };
    Ok(failed)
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