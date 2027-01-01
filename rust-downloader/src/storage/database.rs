use rusqlite::Connection;
use std::path::Path;
use std::sync::{Arc, Mutex};

pub type SharedDatabase = Arc<Mutex<Connection>>;

pub fn initialize_database(path: &Path) -> Result<SharedDatabase, rusqlite::Error> {
    let conn = Connection::open(path)?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS downloads (
            id INTEGER PRIMARY KEY,
            url TEXT NOT NULL,
            filename TEXT NOT NULL,
            destination TEXT NOT NULL,
            status TEXT NOT NULL,
            total_size INTEGER,
            downloaded_bytes INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            completed_at TEXT,
            error TEXT,
            etag TEXT,
            last_modified TEXT
        );",
    )?;
    Ok(Arc::new(Mutex::new(conn)))
}
