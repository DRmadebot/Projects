use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::sync::{mpsc, watch};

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
    pub command_tx: mpsc::Sender<DownloadCommand>,
}

#[derive(Debug)]
pub enum DownloadCommand {
    Pause,
    Resume,
    Cancel,
}

#[derive(Debug)]
pub enum ManagerError {
    TaskNotFound(u64),
    ChannelClosed(u64),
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
        mpsc::Receiver<DownloadCommand>,
        watch::Sender<DownloadStatus>,
    ) {
        let id = self.next_id;
        self.next_id += 1;

        let (command_tx, command_rx) = mpsc::channel(10);
        let (status_tx, status_rx) = watch::channel(DownloadStatus::Queued);
        let task = DownloadTask {
            id,
            url,
            status_rx,
            command_tx,
        };

        self.tasks.insert(id, task);

        return (id, command_rx, status_tx);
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

    pub async fn send_command(
        &self,
        id: u64,
        command: DownloadCommand,
    ) -> Result<(), ManagerError> {
        let task = self.tasks.get(&id).ok_or(ManagerError::TaskNotFound(id))?;

        task.command_tx
            .send(command)
            .await
            .map_err(|_| ManagerError::ChannelClosed(id))
    }

    pub async fn pause_download(&self, id: u64) -> Result<(), ManagerError> {
        self.send_command(id, DownloadCommand::Pause).await
    }

    pub async fn resume_download(&self, id: u64) -> Result<(), ManagerError> {
        self.send_command(id, DownloadCommand::Resume).await
    }

    pub async fn cancel_download(&self, id: u64) -> Result<(), ManagerError> {
        self.send_command(id, DownloadCommand::Cancel).await
    }
    pub fn get_status(&self, id: u64) -> Option<DownloadStatus> {
        self.tasks.get(&id).map(|task| *task.status_rx.borrow())
    }
}
