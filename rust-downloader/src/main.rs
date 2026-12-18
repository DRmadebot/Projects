use futures_util::StreamExt;
use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use std::fs::OpenOptions;
use std::io::Write;

#[tokio::main]
async fn main() {
    let urls: Vec<String> = std::env::args().skip(1).collect();

    let num_args = urls.len();

    let mut handles = Vec::new();

    let multi = MultiProgress::new();

    if num_args < 1 {
        println!("Usage: rust-downloader <URL>");
    } else {
        for url in urls {
            let multi = multi.clone();

            let handle = tokio::spawn(async move { check_url(&url, multi).await });
            handles.push(handle);
        }
    }
    for handle in handles {
        match handle.await {
            Ok(Ok(())) => println!("Download Successful"),
            Ok(Err(e)) => println!("Download Failed. Error : {}", e),
            Err(err) => println!("Tokio task failed or cancelled. Error : {}", err),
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
        None => ProgressBar::new_spinner(),
    };
    let pb = multi_bar.add(pb);

    let ps = match total_size {
        Some(_size) => ProgressStyle::with_template(
            "{bar:40.cyan/blue} {percent}% {bytes}/{total_bytes} {bytes_per_sec}",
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
