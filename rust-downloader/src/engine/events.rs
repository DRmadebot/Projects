use std::path::PathBuf;
use tokio::sync::mpsc::UnboundedSender;

pub enum Event {
    Started {
        id: i64,
        name: String,
    },
    Note {
        id: i64,
        text: String,
    },
    Progress {
        id: i64,
        downloaded: u64,
        total: Option<u64>,
    },
    Finished {
        id: i64,
        path: PathBuf,
    },
    Cancelled {
        id: i64,
    },
    Failed {
        id: i64,
        error: String,
    },
    Warning(String),
}

pub type Events = UnboundedSender<Event>;
