//! Model manifest, SHA-256 verification, atomic import, and status tracking (`docs/05` §3).

use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::types::{
    BackendAvailability, ChecksumStatus, ModelError, ModelId, ModelState, ModelStats, ModelStatus,
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestEntry {
    pub id: ModelId,
    pub file: String,
    pub sha256: String,
    pub bytes: u64,
    pub version: String,
    pub license: String,
    pub source: String,
    pub required: bool,
    pub backend: String,
    pub purpose: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelManifest {
    pub models: Vec<ManifestEntry>,
}

/// Manages on-disk model files, SHA-256 verification, and `ModelStatus` snapshots.
#[derive(Debug)]
pub struct ModelManager {
    models_dir: PathBuf,
    manifest: HashMap<ModelId, ManifestEntry>,
    statuses: HashMap<ModelId, ModelStatus>,
}

impl ModelManager {
    pub fn new(models_dir: impl AsRef<Path>, manifest: ModelManifest) -> Self {
        let models_dir = models_dir.as_ref().to_path_buf();
        let mut manifest_map = HashMap::new();
        for entry in manifest.models {
            manifest_map.insert(entry.id, entry);
        }

        let mut statuses = HashMap::new();
        for &id in ModelId::ALL {
            let entry = manifest_map.get(&id);
            let mut status = ModelStatus {
                id,
                display_name: id.display_name().to_string(),
                purpose: entry
                    .map(|e| e.purpose.clone())
                    .unwrap_or_else(|| id.purpose().to_string()),
                required: entry
                    .map(|e| e.required)
                    .unwrap_or_else(|| id.is_required()),
                state: ModelState::Missing,
                version: entry.map(|e| e.version.clone()),
                size_bytes: entry.map(|e| e.bytes),
                sha256_expected: entry.map(|e| e.sha256.clone()),
                checksum: ChecksumStatus::Unknown,
                backend: entry.map(|e| e.backend.clone()),
                backend_available: BackendAvailability::Available,
                last_loaded_ms: None,
                memory_bytes: None,
                stats: None,
                error_code: None,
            };

            if let Some(e) = entry {
                let target = Self::model_file_path(&models_dir, id, &e.file);
                if target.exists() {
                    if let Ok(meta) = fs::metadata(&target) {
                        status.size_bytes = Some(meta.len());
                    }
                    status.state = ModelState::Imported;
                }
            }
            statuses.insert(id, status);
        }

        Self {
            models_dir,
            manifest: manifest_map,
            statuses,
        }
    }

    fn model_file_path(models_dir: &Path, id: ModelId, filename: &str) -> PathBuf {
        models_dir.join(id.as_str()).join(filename)
    }

    fn incoming_tmp_path(&self, id: ModelId) -> PathBuf {
        self.models_dir
            .join("incoming")
            .join(format!("{}.tmp", id.as_str()))
    }

    pub fn statuses(&self) -> Vec<ModelStatus> {
        ModelId::ALL
            .iter()
            .filter_map(|id| self.statuses.get(id).cloned())
            .collect()
    }

    pub fn status(&self, id: ModelId) -> Option<&ModelStatus> {
        self.statuses.get(&id)
    }

    /// Imports a model file via atomic staging + SHA-256 verification.
    pub fn import_file(
        &mut self,
        id: ModelId,
        source_path: &Path,
    ) -> Result<ModelStatus, ModelError> {
        let entry = self
            .manifest
            .get(&id)
            .cloned()
            .ok_or(ModelError::Missing(id))?;

        let meta = fs::metadata(source_path)
            .map_err(|e| ModelError::LoadFailed(format!("stat source: {e}")))?;
        if meta.len() == 0 {
            return Err(ModelError::LoadFailed("model file is empty".into()));
        }

        let incoming_dir = self.models_dir.join("incoming");
        fs::create_dir_all(&incoming_dir)
            .map_err(|e| ModelError::LoadFailed(format!("create incoming dir: {e}")))?;
        let tmp_path = self.incoming_tmp_path(id);
        fs::copy(source_path, &tmp_path)
            .map_err(|e| ModelError::LoadFailed(format!("copy to staging: {e}")))?;

        let actual_sha = compute_sha256(&tmp_path)?;
        let expected_zero = entry.sha256.chars().all(|c| c == '0');
        let checksum = if expected_zero || entry.sha256.is_empty() {
            ChecksumStatus::Unknown
        } else if actual_sha.eq_ignore_ascii_case(&entry.sha256) {
            ChecksumStatus::Ok
        } else {
            let _ = fs::remove_file(&tmp_path);
            if let Some(st) = self.statuses.get_mut(&id) {
                st.state = ModelState::Error;
                st.checksum = ChecksumStatus::Mismatch;
                st.error_code = Some(1002);
            }
            return Err(ModelError::ChecksumMismatch);
        };

        let dest_dir = self.models_dir.join(id.as_str());
        fs::create_dir_all(&dest_dir)
            .map_err(|e| ModelError::LoadFailed(format!("create model dir: {e}")))?;
        let dest_path = Self::model_file_path(&self.models_dir, id, &entry.file);
        fs::rename(&tmp_path, &dest_path)
            .map_err(|e| ModelError::LoadFailed(format!("atomic install: {e}")))?;

        let st = self.statuses.get_mut(&id).ok_or(ModelError::Missing(id))?;
        st.size_bytes = Some(meta.len());
        st.checksum = checksum;
        st.error_code = None;
        st.state = if checksum == ChecksumStatus::Ok {
            ModelState::Verified
        } else {
            ModelState::Imported
        };
        Ok(st.clone())
    }

    /// Re-verifies an already-installed model file against its manifest SHA-256.
    pub fn verify(&mut self, id: ModelId) -> Result<ModelStatus, ModelError> {
        let entry = self
            .manifest
            .get(&id)
            .cloned()
            .ok_or(ModelError::Missing(id))?;
        let dest_path = Self::model_file_path(&self.models_dir, id, &entry.file);
        if !dest_path.exists() {
            return Err(ModelError::Missing(id));
        }

        let actual_sha = compute_sha256(&dest_path)?;
        let expected_zero = entry.sha256.chars().all(|c| c == '0');
        let checksum = if expected_zero || entry.sha256.is_empty() {
            ChecksumStatus::Unknown
        } else if actual_sha.eq_ignore_ascii_case(&entry.sha256) {
            ChecksumStatus::Ok
        } else {
            if let Some(st) = self.statuses.get_mut(&id) {
                st.state = ModelState::Error;
                st.checksum = ChecksumStatus::Mismatch;
                st.error_code = Some(1002);
            }
            return Err(ModelError::ChecksumMismatch);
        };

        let st = self.statuses.get_mut(&id).ok_or(ModelError::Missing(id))?;
        st.checksum = checksum;
        st.error_code = None;
        st.state = if checksum == ChecksumStatus::Ok {
            ModelState::Verified
        } else {
            ModelState::Imported
        };
        Ok(st.clone())
    }

    /// Marks a verified model as loaded on `backend`.
    pub fn mark_loaded(
        &mut self,
        id: ModelId,
        backend: impl Into<String>,
        now_ms: u64,
        memory_bytes: Option<u64>,
    ) -> Result<ModelStatus, ModelError> {
        let st = self.statuses.get_mut(&id).ok_or(ModelError::Missing(id))?;
        if st.state == ModelState::Missing || st.checksum == ChecksumStatus::Mismatch {
            return Err(ModelError::Missing(id));
        }
        st.state = ModelState::Loaded;
        st.backend = Some(backend.into());
        st.last_loaded_ms = Some(now_ms);
        st.memory_bytes = memory_bytes;
        if st.stats.is_none() {
            st.stats = Some(ModelStats {
                p50_ms: None,
                p95_ms: None,
                calls: 0,
            });
        }
        Ok(st.clone())
    }

    /// Deletes model files from disk and resets status to `Missing`.
    pub fn remove(&mut self, id: ModelId) -> Result<(), ModelError> {
        let dir = self.models_dir.join(id.as_str());
        if dir.exists() {
            fs::remove_dir_all(&dir)
                .map_err(|e| ModelError::LoadFailed(format!("remove model dir: {e}")))?;
        }
        let tmp = self.incoming_tmp_path(id);
        if tmp.exists() {
            let _ = fs::remove_file(&tmp);
        }
        if let Some(st) = self.statuses.get_mut(&id) {
            st.state = ModelState::Missing;
            st.checksum = ChecksumStatus::Unknown;
            st.last_loaded_ms = None;
            st.memory_bytes = None;
            st.error_code = None;
        }
        Ok(())
    }
}

pub fn compute_sha256(path: &Path) -> Result<String, ModelError> {
    let mut file =
        fs::File::open(path).map_err(|e| ModelError::LoadFailed(format!("open for hash: {e}")))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 8192];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| ModelError::LoadFailed(format!("read for hash: {e}")))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!("mika_models_test_{name}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn import_verifies_sha256_and_rejects_tamper() {
        let dir = temp_dir("sha");
        let src = dir.join("whistle_src.bin");
        fs::write(&src, b"whistle-weights-v1").unwrap();
        let real_hash = compute_sha256(&src).unwrap();

        let manifest = ModelManifest {
            models: vec![ManifestEntry {
                id: ModelId::Whistle,
                file: "whistle.bin".into(),
                sha256: real_hash,
                bytes: 18,
                version: "1.0.0".into(),
                license: "MIT".into(),
                source: "local".into(),
                required: true,
                backend: "cactus".into(),
                purpose: "Wake + STT".into(),
            }],
        };

        let mut mgr = ModelManager::new(dir.join("models"), manifest);
        let st = mgr.import_file(ModelId::Whistle, &src).unwrap();
        assert_eq!(st.state, ModelState::Verified);
        assert_eq!(st.checksum, ChecksumStatus::Ok);

        // Tamper with installed file -> verify fails with ChecksumMismatch.
        let installed = dir.join("models").join("whistle").join("whistle.bin");
        fs::write(&installed, b"tampered").unwrap();
        assert!(matches!(
            mgr.verify(ModelId::Whistle),
            Err(ModelError::ChecksumMismatch)
        ));

        // Importing a bad file cleans up incoming temp file.
        let bad_src = dir.join("bad.bin");
        fs::write(&bad_src, b"wrong-bytes").unwrap();
        assert!(matches!(
            mgr.import_file(ModelId::Whistle, &bad_src),
            Err(ModelError::ChecksumMismatch)
        ));
        assert!(!mgr.incoming_tmp_path(ModelId::Whistle).exists());

        let _ = fs::remove_dir_all(&dir);
    }
}
