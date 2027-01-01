use rust_downloader::engine::manager::{DownloadControl, DownloadManager, DownloadStatus};
use rust_downloader::storage::database::initialize_database;
use rust_downloader::storage::downloads::*;
use std::path::{Path, PathBuf};

#[test]
fn manager_sends_controls_and_blocks_after_cancel() {
    let mut manager = DownloadManager::new();
    let (control_rx, _status_tx) = manager.add_download(1, "url".into(), PathBuf::from("a.bin"));

    manager.pause_download(1).unwrap();
    assert_eq!(*control_rx.borrow(), DownloadControl::Paused);
    manager.resume_download(1).unwrap();
    assert_eq!(*control_rx.borrow(), DownloadControl::Running);
    manager.cancel_download(1).unwrap();
    assert!(manager.resume_download(1).is_err());
    assert!(manager.pause_download(99).is_err());
}

#[test]
fn manager_tracks_busy_destinations_and_failures() {
    let mut manager = DownloadManager::new();
    let (_control_rx, status_tx) = manager.add_download(1, "url".into(), PathBuf::from("a.bin"));

    assert!(manager.is_active_destination(Path::new("a.bin")));
    status_tx.send_replace(DownloadStatus::Failed);
    assert!(!manager.is_active_destination(Path::new("a.bin")));
    assert_eq!(manager.failed_count(), 1);
}

#[test]
fn database_saves_and_updates_downloads() {
    // ":memory:" is a throwaway database that never touches the disk.
    let db = initialize_database(Path::new(":memory:")).unwrap();
    let conn = db.lock().unwrap();

    let first = insert_download(&conn, "url1", "a", "/a", "downloading", "0").unwrap();
    let second = insert_download(&conn, "url2", "b", "/b", "paused", "0").unwrap();
    update_download_progress(&conn, first, 5, Some(10)).unwrap();
    update_download_error(&conn, first, "boom").unwrap();

    assert_eq!(mark_interrupted(&conn).unwrap(), 1);
    let record = get_download_by_id(&conn, first).unwrap().unwrap();
    assert_eq!(record.status, "interrupted");
    assert_eq!(record.downloaded_bytes, 5);
    assert_eq!(record.total_size, Some(10));
    assert_eq!(record.error.as_deref(), Some("boom"));

    clear_download_error(&conn, first).unwrap();
    assert!(
        get_download_by_id(&conn, first)
            .unwrap()
            .unwrap()
            .error
            .is_none()
    );
    // Newest first.
    assert_eq!(get_all_downloads(&conn).unwrap()[0].id, second);
    assert!(get_download_by_id(&conn, 99).unwrap().is_none());
}
