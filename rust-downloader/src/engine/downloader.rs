use futures_util::StreamExt;
use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use reqwest::Client;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

pub async fn download_file(
    client: &Client,
    url: &str,
    dest: &Path,
    multi_bar: MultiProgress,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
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

    let mut file = OpenOptions::new().create_new(true).write(true).open(dest)?;
    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;

        file.write_all(&chunk)?;

        pb.inc(chunk.len() as u64);
    }
    pb.finish_with_message("Download complete");

    Ok(())
}
