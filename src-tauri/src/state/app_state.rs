use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{Mutex, RwLock, watch};
use tokio_util::sync::CancellationToken;

use crate::error::AppResult;

use super::persist::{load_registry, save_registry};
use super::registry::Registry;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CancelReason {
    Pause,
    Stop,
    Remove,
}

#[derive(Debug, Clone)]
pub struct ActiveTask {
    pub token: CancellationToken,
    pub reason: Arc<Mutex<Option<CancelReason>>>,
    pub(crate) done_tx: Arc<watch::Sender<()>>,
    pub done: watch::Receiver<()>,
}

impl ActiveTask {
    pub fn new() -> Self {
        let (done_tx, done_rx) = watch::channel(());
        Self {
            token: CancellationToken::new(),
            reason: Arc::new(Mutex::new(None)),
            done_tx: Arc::new(done_tx),
            done: done_rx,
        }
    }

    pub async fn cancel_with(&self, reason: CancelReason) {
        let mut guard = self.reason.lock().await;
        *guard = Some(reason);
        drop(guard);
        self.token.cancel();
    }
}

pub struct AppState {
    pub registry: RwLock<Registry>,
    pub active_tasks: Mutex<HashMap<String, ActiveTask>>,
    pub client: reqwest::Client,
    pub store_path: PathBuf,
    pub default_download_dir: PathBuf,
    persist_lock: Mutex<()>,
}

impl AppState {
    pub async fn initialize(app_data_dir: PathBuf, default_download_dir: PathBuf) -> AppResult<Self> {
        tokio::fs::create_dir_all(&app_data_dir).await?;
        let store_path = app_data_dir.join("downloads.json");
        let registry = load_registry(&store_path).await?;

        let client = reqwest::Client::builder()
            .user_agent("IDM-Linux/0.1")
            .connect_timeout(Duration::from_secs(20))
            .pool_idle_timeout(Duration::from_secs(90))
            .pool_max_idle_per_host(32)
            .tcp_nodelay(true)
            .tcp_keepalive(Duration::from_secs(30))
            .http1_only()
            .redirect(reqwest::redirect::Policy::limited(10))
            .build()
            .map_err(|e| crate::error::AppError::Internal(e.to_string()))?;

        Ok(Self {
            registry: RwLock::new(registry),
            active_tasks: Mutex::new(HashMap::new()),
            client,
            store_path,
            default_download_dir,
            persist_lock: Mutex::new(()),
        })
    }

    pub async fn persist(&self) -> AppResult<()> {
        let _persist_guard = self.persist_lock.lock().await;
        let registry_guard = self.registry.read().await;
        save_registry(&self.store_path, &registry_guard).await
    }
}
