use std::fs::OpenOptions;
use std::io::Write;

fn main() {
    let v: Vec<String> = std::env::args().collect();
    match v.get(1) {
        Some(url) => match check_url(url) {
            Ok(()) => println!("Download Successful"),
            Err(e) => println!("Error: {}", e),
        },
        None => println!("Usage: rust-downloader <URL>"),
    }
}

fn check_url(url: &str) -> Result<(), Box<dyn std::error::Error>> {
    let client = reqwest::blocking::Client::new();
    let response = client.get(url).send()?.error_for_status()?;

    let body = response.bytes()?;

    let file_name = extract_file_name(url).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Could not determine filename from URL",
        )
    })?;

    save_file(file_name, &body)?;
    Ok(())
}

fn extract_file_name(url: &str) -> Option<&str> {
    url.rsplit('/').next().filter(|file| !file.is_empty())
}

fn save_file(path: &str, contents: &[u8]) -> Result<(), std::io::Error> {
    let mut file = OpenOptions::new().create_new(true).write(true).open(path)?;
    file.write_all(contents)?;
    Ok(())
}
