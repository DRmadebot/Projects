use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::sync::watch;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadStatus {
    Queued,
    Downloading,
    Paused,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Progress {
    pub downloaded: u64,
    pub total: Option<u64>,
}

#[derive(Debug)]
pub struct DownloadTask {
    pub id: i64,
    pub url: String,
    pub dest: PathBuf,
    pub status_rx: watch::Receiver<DownloadStatus>,
    pub control_tx: watch::Sender<DownloadControl>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadControl {
    Running,
    Paused,
    Cancelled,
}

#[derive(Debug)]
pub enum ManagerError {
    TaskNotFound(i64),
    AlreadyCancelled(i64),
}

pub struct DownloadManager {
    tasks: HashMap<i64, DownloadTask>,
}

pub type SharedDownloadManager = Arc<Mutex<DownloadManager>>;

impl DownloadManager {
    pub fn new() -> Self {
        Self {
            tasks: HashMap::new(),
        }
    }
    pub fn add_download(
        &mut self,
        id: i64,
        url: String,
        dest: PathBuf,
    ) -> (
        watch::Receiver<DownloadControl>,
        watch::Sender<DownloadStatus>,
    ) {
        let (control_tx, control_rx) = watch::channel(DownloadControl::Running);
        let (status_tx, status_rx) = watch::channel(DownloadStatus::Queued);
        let task = DownloadTask {
            id,
            url,
            dest,
            status_rx,
            control_tx,
        };

        self.tasks.insert(id, task);

        return (control_rx, status_tx);
    }

    fn set_control(&self, id: i64, control: DownloadControl) -> Result<(), ManagerError> {
        let task = self.tasks.get(&id).ok_or(ManagerError::TaskNotFound(id))?;

        if *task.control_tx.borrow() == DownloadControl::Cancelled {
            return Err(ManagerError::AlreadyCancelled(id));
        }

        task.control_tx.send_replace(control);

        Ok(())
    }

    pub fn get_download(&self, id: i64) -> Option<&DownloadTask> {
        return self.tasks.get(&id);
    }

    pub fn get_download_mut(&mut self, id: i64) -> Option<&mut DownloadTask> {
        return self.tasks.get_mut(&id);
    }
    pub fn get_all_downloads(&self) -> Vec<&DownloadTask> {
        self.tasks.values().collect()
    }

    pub fn pause_download(&self, id: i64) -> Result<(), ManagerError> {
        self.set_control(id, DownloadControl::Paused)
    }

    pub fn resume_download(&self, id: i64) -> Result<(), ManagerError> {
        self.set_control(id, DownloadControl::Running)
    }

    pub fn cancel_download(&self, id: i64) -> Result<(), ManagerError> {
        self.set_control(id, DownloadControl::Cancelled)
    }
    pub fn get_status(&self, id: i64) -> Option<DownloadStatus> {
        self.tasks.get(&id).map(|task| *task.status_rx.borrow())
    }

    pub fn is_active_destination(&self, dest: &Path) -> bool {
        self.tasks.values().any(|task| {
            task.dest == dest
                && matches!(
                    *task.status_rx.borrow(),
                    DownloadStatus::Queued | DownloadStatus::Downloading | DownloadStatus::Paused
                )
        })
    }

    pub fn failed_count(&self) -> usize {
        self.tasks
            .values()
            .filter(|task| *task.status_rx.borrow() == DownloadStatus::Failed)
            .count()
    }
}

impl Default for DownloadManager {
    fn default() -> Self {
        return Self::new();
    }
}
