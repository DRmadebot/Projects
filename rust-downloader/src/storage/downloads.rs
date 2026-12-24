use rusqlite::{Connection, params};
pub struct DownloadRecord {
    pub id: i64,
    pub url: String,
    pub filename: String,
    pub destination: String,
    pub status: String,
    pub total_size: Option<i64>,
    pub downloaded_bytes: i64,
    pub created_at: String,
    pub completed_at: Option<String>,
    pub error: Option<String>,
    pub etag: Option<String>,
    pub last_modified: Option<String>,
}

pub fn insert_download(
    conn: &Connection,
    url: &str,
    filename: &str,
    destination: &str,
    status: &str,
    created_at: &str,
) -> Result<i64, rusqlite::Error> {
    conn.execute(
        "INSERT INTO downloads (url, filename, destination, status, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![url, filename, destination, status, created_at],
    )?;

    let id = conn.last_insert_rowid();

    Ok(id)
}

pub fn get_download_by_id(
    conn: &Connection,
    id: i64,
) -> Result<Option<DownloadRecord>, rusqlite::Error> {
    let mut stmt = conn.prepare("SELECT * FROM downloads WHERE id = ?1")?;

    let result = stmt.query_row(params![id], |row| {
        Ok(DownloadRecord {
            id: row.get(0)?,
            url: row.get(1)?,
            filename: row.get(2)?,
            destination: row.get(3)?,
            status: row.get(4)?,
            total_size: row.get(5)?,
            downloaded_bytes: row.get(6)?,
            created_at: row.get(7)?,
            completed_at: row.get(8)?,
            error: row.get(9)?,
            etag: row.get(10)?,
            last_modified: row.get(11)?,
        })
    });

    match result {
        Ok(record) => Ok(Some(record)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(error) => Err(error),
    }
}

pub fn update_download_status(
    conn: &Connection,
    id: i64,
    status: &str,
) -> Result<bool, rusqlite::Error> {
    let rows_affected = conn.execute(
        "UPDATE downloads
         SET status = ?1
         WHERE id = ?2",
        params![status, id],
    )?;

    Ok(rows_affected > 0)
}

pub fn update_download_completion(
    conn: &Connection,
    id: i64,
    completed_at: &str,
) -> Result<bool, rusqlite::Error> {
    let rows_affected = conn.execute(
        "UPDATE downloads
        SET completed_at = ?1
        WHERE id=?2",
        params![completed_at, id],
    )?;

    Ok(rows_affected > 0)
}

pub fn update_download_error(
    conn: &Connection,
    id: i64,
    err: &str,
) -> Result<bool, rusqlite::Error> {
    let rows_affected = conn.execute(
        "UPDATE downloads
        SET error = ?1
        WHERE id=?2",
        params![err, id],
    )?;

    Ok(rows_affected > 0)
}

pub fn update_download_progress(
    conn: &Connection,
    id: i64,
    downloaded_bytes: i64,
    total_size: Option<i64>,
) -> Result<bool, rusqlite::Error> {
    let rows_affected = conn.execute(
        "UPDATE downloads
         SET downloaded_bytes = ?1, total_size = ?2
         WHERE id = ?3",
        params![downloaded_bytes, total_size, id],
    )?;

    Ok(rows_affected > 0)
}

pub fn get_all_downloads(conn: &Connection) -> Result<Vec<DownloadRecord>, rusqlite::Error> {
    let mut stmt = conn.prepare("SELECT * FROM downloads ORDER BY id DESC")?;

    let records = stmt.query_map([], |row| {
        Ok(DownloadRecord {
            id: row.get(0)?,
            url: row.get(1)?,
            filename: row.get(2)?,
            destination: row.get(3)?,
            status: row.get(4)?,
            total_size: row.get(5)?,
            downloaded_bytes: row.get(6)?,
            created_at: row.get(7)?,
            completed_at: row.get(8)?,
            error: row.get(9)?,
            etag: row.get(10)?,
            last_modified: row.get(11)?,
        })
    })?;

    records.collect()
}

pub fn mark_interrupted(conn: &Connection) -> Result<usize, rusqlite::Error> {
    conn.execute(
        "UPDATE downloads
         SET status = 'interrupted'
         WHERE status IN ('queued', 'downloading')",
        [],
    )
}

pub fn clear_download_error(conn: &Connection, id: i64) -> Result<usize, rusqlite::Error> {
    conn.execute(
        "UPDATE downloads SET error = NULL WHERE id = ?1",
        params![id],
    )
}
