use chrono::{DateTime, Local};
use console::{StyledObject, style, truncate_str};
use indicatif::HumanBytes;
use rust_downloader::storage::downloads::get_all_downloads;

pub fn history_text(conn: &rusqlite::Connection) -> Result<String, rusqlite::Error> {
    let records = get_all_downloads(conn)?;
    if records.is_empty() {
        return Ok("No downloads yet.".into());
    }

    // `>4` right-aligns in 4 characters, `<11` left-aligns in 11.
    let header = format!(
        "{:>4}  {:<11}  {:>11}  {:<12}  {}",
        "ID", "STATUS", "SIZE", "ADDED", "FILE"
    );
    let mut lines = vec![style(header).bold().to_string()];

    for record in records {
        // Show how much we have if the full size is unknown.
        let bytes = record.total_size.unwrap_or(record.downloaded_bytes);
        // `HumanBytes` turns 100000 into "97.66 KiB".
        let size = HumanBytes(bytes.max(0) as u64).to_string();

        // Same widths as the header, so the columns line up.
        lines.push(format!(
            "{:>4}  {:<11}  {:>11}  {:<12}  {}",
            record.id,
            colored(&record.status),
            size,
            date(&record.created_at),
            truncate_str(&record.filename, 40, "..."), // shorten long names
        ));

        if let Some(error) = record.error {
            lines.push(style(format!("      {error}")).red().to_string());
        }
    }
    Ok(lines.join("\n"))
}

// Picks a colour for each status.
fn colored(status: &str) -> StyledObject<&str> {
    match status {
        "completed" => style(status).green(),
        "failed" => style(status).red(),
        "paused" | "interrupted" => style(status).color256(173),
        "downloading" => style(status).color256(166),
        _ => style(status).dim(),
    }
}

// Returns "?" if the stored text isn't a valid time.
fn date(seconds: &str) -> String {
    seconds
        .parse()
        .ok()
        .and_then(|secs| DateTime::from_timestamp(secs, 0))
        .map(|utc| utc.with_timezone(&Local).format("%d %b %H:%M").to_string())
        .unwrap_or_else(|| "?".into())
}
