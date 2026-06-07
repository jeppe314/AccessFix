use std::path::{Path, PathBuf};

use tokio::fs;

use crate::error::{AppError, AppResult};

pub struct StorageClient {
    base_path: PathBuf,
}

impl StorageClient {
    pub fn new(base_path: &str) -> Self {
        Self {
            base_path: PathBuf::from(base_path),
        }
    }

    pub async fn ensure_dir(&self, subpath: &str) -> AppResult<PathBuf> {
        let path = self.base_path.join(subpath);
        fs::create_dir_all(&path)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to create storage dir: {e}")))?;
        Ok(path)
    }

    pub fn scan_dir(&self, scan_id: &str) -> PathBuf {
        self.base_path.join("scans").join(scan_id)
    }

    pub fn public_url(&self, relative_path: &str) -> String {
        format!("/storage/{relative_path}")
    }

    pub fn relative_from_absolute(&self, absolute: &str) -> Option<String> {
        let abs = Path::new(absolute);
        abs.strip_prefix(&self.base_path)
            .ok()
            .map(|p| p.to_string_lossy().to_string())
    }
}
