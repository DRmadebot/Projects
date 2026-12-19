mod engine;
mod utils;

#[tokio::main]
async fn main() {
    let urls: Vec<String> = std::env::args().skip(1).collect();

    if urls.is_empty() {
        println!("Usage: rust-downloader <URL>");
        return;
    }

    engine::queue::process_downloads(urls).await;
}
