use clap::{Parser, Subcommand};
use rust_downloader::engine::manager::{DownloadManager, SharedDownloadManager};
use rust_downloader::engine::queue::Request;
use rust_downloader::{engine, storage, utils};
use std::process::ExitCode;
use std::sync::Arc;
use tokio::sync::{Mutex, mpsc};
mod ui;
use console::{Key, Term};
use std::io::IsTerminal;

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
                let request = new_request(&pair[0], &pair[1])?;
                if requests.iter().any(|r| r.dest == request.dest) {
                    return Err(format!("{} is used twice", request.dest.display()).into());
                }
                requests.push(request);
            }
            let conn = db.lock().map_err(|e| e.to_string())?;
            storage::downloads::mark_interrupted(&conn)?;
            requests
        }
    };

    let manager: SharedDownloadManager = Arc::new(Mutex::new(DownloadManager::new()));

    let (input_tx, mut input_rx) = mpsc::unbounded_channel::<Input>();
    std::thread::spawn(move || read_input(input_tx));

    let (job_tx, job_rx) = mpsc::unbounded_channel::<Request>();
    for request in requests {
        job_tx.send(request)?;
    }
    // `None` once stdin closes: no more jobs can arrive.
    let mut job_tx = Some(job_tx);
    println!("Commands: add <url> <dest> | list | pause <id> | resume <id> | cancel <id> | quit");

    let (event_tx, mut event_rx) = mpsc::unbounded_channel();
    let mut ui = ui::Ui::new();

    let mut download_handle = tokio::spawn(engine::queue::process_downloads(
        job_rx,
        manager.clone(),
        db.clone(),
        event_tx,
    ));

    let failed = loop {
        tokio::select! {
            // The engine finished: this is how the loop ends once input has closed.
            result = &mut download_handle => {
                break result?;
            }
            input = input_rx.recv(), if job_tx.is_some() => {
                match (input, &job_tx) {
                    (Some(Input::Typing(text)), _) => ui.set_input(text),
                    (Some(Input::Line(line)), _) if line.trim() == "quit" => {
                        break manager.lock().await.failed_count();
                    }
                    (Some(Input::Line(line)), Some(sender)) => {
                        ui.print(format!("> {line}")); // keep a record of the command
                        handle_command(&line, &manager, sender, &ui).await;
                    }
                    _ => job_tx = None,
                }
            }
            Some(event) = event_rx.recv() => ui.handle(event),
        }
    };
    while let Ok(event) = event_rx.try_recv() {
        ui.handle(event);
    }
    ui.close_prompt();
    Ok(failed)
}

fn new_request(url: &str, dest: &str) -> Result<Request, Box<dyn std::error::Error>> {
    utils::parse_download_url(url)?;
    let dest = std::path::absolute(dest)?;
    if dest.is_dir() {
        return Err(format!("{} is a folder; give a file name", dest.display()).into());
    }
    Ok(Request {
        id: None,
        url: url.to_string(),
        dest,
    })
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

async fn handle_command(
    line: &str,
    manager: &SharedDownloadManager,
    job_tx: &mpsc::UnboundedSender<Request>,
    ui: &ui::Ui,
) {
    // `add` is handled first, so the destination may contain spaces.
    if let Some(args) = line.trim().strip_prefix("add ") {
        let Some((url, dest)) = args.trim().split_once(' ') else {
            ui.print("Usage: add <url> <dest>".into());
            return;
        };
        match new_request(url, dest.trim().trim_matches('"')) {
            Ok(request) => {
                if job_tx.send(request).is_err() {
                    ui.print("The download queue has stopped".into());
                }
            }
            Err(error) => ui.print(format!("error: {error}")),
        }
        return;
    }

    let manager = manager.lock().await;
    let parts: Vec<&str> = line.split_whitespace().collect();

    match parts.as_slice() {
        [] => {}
        ["list"] => {
            let mut tasks = manager.get_all_downloads();
            tasks.sort_by_key(|task| task.id);
            for task in tasks {
                ui.print(format!(
                    "{} {:?} {}",
                    task.id,
                    *task.status_rx.borrow(),
                    task.url
                ));
            }
        }
        [command @ ("pause" | "resume" | "cancel"), id] => {
            let Ok(id) = id.parse::<i64>() else {
                ui.print(format!("Invalid ID: {id}"));
                return;
            };
            let result = match *command {
                "pause" => manager.pause_download(id),
                "resume" => manager.resume_download(id),
                _ => manager.cancel_download(id),
            };
            if let Err(error) = result {
                ui.print(format!("{command} failed: {error:?}"));
            }
        }
        _ => ui.print(
            "Commands: add <url> <dest> | list | pause <id> | resume <id> | cancel <id> | quit"
                .into(),
        ),
    }
}

enum Input {
    Typing(String), // the line so far
    Line(String),   // Enter was pressed
}

fn read_input(tx: mpsc::UnboundedSender<Input>) {
    // Piped input: read whole lines, as before.
    if !std::io::stdin().is_terminal() || !std::io::stderr().is_terminal() {
        for line in std::io::stdin().lines() {
            let Ok(line) = line else { break };
            if tx.send(Input::Line(line)).is_err() {
                break;
            }
        }
        return;
    }

    let term = Term::stderr();
    let mut buffer = String::new();
    // `read_key` returns one key without echoing it.
    while let Ok(key) = term.read_key() {
        match key {
            Key::Char(c) if !c.is_control() => buffer.push(c),
            Key::Backspace => {
                buffer.pop();
            }
            Key::Enter => {
                // Take the text and leave the buffer empty.
                let line = std::mem::take(&mut buffer);
                let quit = line.trim() == "quit";
                let _ = tx.send(Input::Typing(String::new()));
                // Stop reading after `quit`, so the terminal is left normal.
                if tx.send(Input::Line(line)).is_err() || quit {
                    break;
                }
                continue;
            }
            _ => continue,
        }
        if tx.send(Input::Typing(buffer.clone())).is_err() {
            break;
        }
    }
}
