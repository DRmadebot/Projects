use rust_downloader::engine::downloader::download_file;
use rust_downloader::engine::manager::{DownloadControl, DownloadStatus, Progress};
use rust_downloader::utils::stable_hash;
use std::path::{Path, PathBuf};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::{mpsc, watch};

/// A tiny server: answers one request with each response, in order.
async fn serve(responses: Vec<String>) -> (String, tokio::task::JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/file.bin", listener.local_addr().unwrap());

    let handle = tokio::spawn(async move {
        let mut requests = Vec::new();
        for response in responses {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = Vec::new();
            let mut buffer = [0; 1024];
            while !request.windows(4).any(|w| w == b"\r\n\r\n") {
                let n = socket.read(&mut buffer).await.unwrap();
                if n == 0 {
                    break;
                }
                request.extend_from_slice(&buffer[..n]);
            }
            requests.push(String::from_utf8_lossy(&request).to_lowercase());
            socket.write_all(response.as_bytes()).await.unwrap();
            socket.shutdown().await.unwrap();
        }
        requests
    });

    (url, handle)
}

fn response(status: &str, headers: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

/// An empty folder for one test.
fn folder(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("bytedown-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

/// The `.part` and `.validator` paths the downloader will use.
fn side_files(url: &str, dest: &Path) -> (PathBuf, PathBuf) {
    let mut part = dest.as_os_str().to_owned();
    part.push(format!(".{:016x}.part", stable_hash(url)));
    let part = PathBuf::from(part);
    let validator = part.with_extension("validator");
    (part, validator)
}

async fn run(url: &str, dest: &Path, control: DownloadControl, retries: u32) -> DownloadStatus {
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    let (events, _events_rx) = mpsc::unbounded_channel();
    let (_control_tx, control_rx) = watch::channel(control);
    let (status_tx, status_rx) = watch::channel(DownloadStatus::Queued);
    let (progress_tx, _progress_rx) = watch::channel(Progress::default());

    download_file(
        &client,
        url,
        dest,
        1,
        events,
        control_rx,
        status_tx,
        progress_tx,
        retries,
    )
    .await
    .unwrap();

    *status_rx.borrow()
}

#[tokio::test]
async fn downloads_a_new_file() {
    let dir = folder("new");
    let dest = dir.join("file.bin");
    let (url, server) = serve(vec![response("200 OK", "", "helloworld")]).await;

    let status = run(&url, &dest, DownloadControl::Running, 0).await;

    assert_eq!(status, DownloadStatus::Completed);
    assert_eq!(std::fs::read_to_string(&dest).unwrap(), "helloworld");
    assert!(!server.await.unwrap()[0].contains("range:"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
async fn resumes_with_range_and_if_range() {
    let dir = folder("resume");
    let dest = dir.join("file.bin");
    let headers = "Content-Range: bytes 5-9/10\r\nETag: \"v1\"\r\n";
    let (url, server) = serve(vec![response("206 Partial Content", headers, "world")]).await;
    let (part, validator) = side_files(&url, &dest);
    std::fs::write(&part, "hello").unwrap();
    std::fs::write(&validator, "\"v1\"").unwrap();

    run(&url, &dest, DownloadControl::Running, 0).await;

    let request = &server.await.unwrap()[0];
    assert!(request.contains("range: bytes=5-"));
    assert!(request.contains("if-range: \"v1\""));
    assert_eq!(std::fs::read_to_string(&dest).unwrap(), "helloworld");
    std::fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
async fn restarts_when_the_file_changed() {
    let dir = folder("changed");
    let dest = dir.join("file.bin");
    // A 200 in reply to a range request means "here is the whole new file".
    let (url, _server) = serve(vec![response("200 OK", "", "brand new")]).await;
    let (part, validator) = side_files(&url, &dest);
    std::fs::write(&part, "old data that must go").unwrap();
    std::fs::write(&validator, "\"v1\"").unwrap();

    run(&url, &dest, DownloadControl::Running, 0).await;

    assert_eq!(std::fs::read_to_string(&dest).unwrap(), "brand new");
    std::fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
async fn finishes_a_complete_part_file_on_416() {
    let dir = folder("416");
    let dest = dir.join("file.bin");
    let headers = "Content-Range: bytes */10\r\n";
    let (url, _server) = serve(vec![response("416 Range Not Satisfiable", headers, "")]).await;
    let (part, validator) = side_files(&url, &dest);
    std::fs::write(&part, "helloworld").unwrap();
    std::fs::write(&validator, "\"v1\"").unwrap();

    let status = run(&url, &dest, DownloadControl::Running, 0).await;

    assert_eq!(status, DownloadStatus::Completed);
    assert_eq!(std::fs::read_to_string(&dest).unwrap(), "helloworld");
    assert!(!part.exists() && !validator.exists());
    std::fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
async fn retries_after_a_server_error() {
    let dir = folder("retry");
    let dest = dir.join("file.bin");
    let (url, server) = serve(vec![
        response("503 Service Unavailable", "", ""),
        response("200 OK", "", "ok"),
    ])
    .await;

    // Takes about 2 seconds: the first retry delay.
    run(&url, &dest, DownloadControl::Running, 1).await;

    assert_eq!(server.await.unwrap().len(), 2);
    assert_eq!(std::fs::read_to_string(&dest).unwrap(), "ok");
    std::fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
async fn cancel_removes_partial_files() {
    let dir = folder("cancel");
    let dest = dir.join("file.bin");
    let url = "http://127.0.0.1:1/file.bin"; // never contacted
    let (part, validator) = side_files(url, &dest);
    std::fs::write(&part, "half").unwrap();
    std::fs::write(&validator, "\"v1\"").unwrap();

    let status = run(url, &dest, DownloadControl::Cancelled, 0).await;

    assert_eq!(status, DownloadStatus::Cancelled);
    assert!(!part.exists() && !validator.exists() && !dest.exists());
    std::fs::remove_dir_all(dir).unwrap();
}
