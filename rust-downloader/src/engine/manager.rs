use std::collections::HashMap;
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

#[derive(Debug)]
pub struct DownloadTask {
    pub id: u64,
    pub url: String,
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
    TaskNotFound(u64),
    AlreadyCancelled(u64),
}

pub struct DownloadManager {
    tasks: HashMap<u64, DownloadTask>,
    next_id: u64,
}

pub type SharedDownloadManager = Arc<Mutex<DownloadManager>>;

impl DownloadManager {
    pub fn new() -> Self {
        Self {
            tasks: HashMap::new(),
            next_id: 1,
        }
    }
    pub fn add_download(
        &mut self,
        url: String,
    ) -> (
        u64,
        watch::Receiver<DownloadControl>,
        watch::Sender<DownloadStatus>,
    ) {
        let id = self.next_id;
        self.next_id += 1;

        let (control_tx, control_rx) = watch::channel(DownloadControl::Running);
        let (status_tx, status_rx) = watch::channel(DownloadStatus::Queued);
        let task = DownloadTask {
            id,
            url,
            status_rx,
            control_tx,
        };

        self.tasks.insert(id, task);

        return (id, control_rx, status_tx);
    }

    fn set_control(&self, id: u64, control: DownloadControl) -> Result<(), ManagerError> {
        let task = self.tasks.get(&id).ok_or(ManagerError::TaskNotFound(id))?;

        if *task.control_tx.borrow() == DownloadControl::Cancelled {
            return Err(ManagerError::AlreadyCancelled(id));
        }

        task.control_tx.send_replace(control);

        Ok(())
    }

    pub fn get_download(&self, id: u64) -> Option<&DownloadTask> {
        return self.tasks.get(&id);
    }

    pub fn get_download_mut(&mut self, id: u64) -> Option<&mut DownloadTask> {
        return self.tasks.get_mut(&id);
    }
    pub fn get_all_downloads(&self) -> Vec<&DownloadTask> {
        self.tasks.values().collect()
    }

    pub fn pause_download(&self, id: u64) -> Result<(), ManagerError> {
        self.set_control(id, DownloadControl::Paused)
    }

    pub fn resume_download(&self, id: u64) -> Result<(), ManagerError> {
        self.set_control(id, DownloadControl::Running)
    }

    pub fn cancel_download(&self, id: u64) -> Result<(), ManagerError> {
        self.set_control(id, DownloadControl::Cancelled)
    }
    pub fn get_status(&self, id: u64) -> Option<DownloadStatus> {
        self.tasks.get(&id).map(|task| *task.status_rx.borrow())
    }
}
