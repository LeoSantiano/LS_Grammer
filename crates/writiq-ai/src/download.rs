//! Verified, resumable model downloads.
//!
//! A model is fetched from the pinned revision of its Hugging Face repository. Before any bytes
//! are kept, Writiq asks Hugging Face for the file's size and SHA-256 at that revision; the
//! download is hashed as it streams and is only installed if both match. Interrupted downloads
//! resume from where they stopped.

use crate::catalog::ModelEntry;
use crate::store::{Installed, Store};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

const HF: &str = "https://huggingface.co";

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Stage {
    Downloading,
    Verifying,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub received: u64,
    pub total: u64,
    pub stage: Stage,
}

#[derive(Debug)]
pub enum DownloadError {
    Cancelled,
    Network(String),
    NotFound(String),
    Mismatch(String),
    Io(std::io::Error),
}

impl std::fmt::Display for DownloadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Cancelled => write!(f, "Download cancelled."),
            Self::Network(e) => write!(f, "Couldn't reach the model host: {e}"),
            Self::NotFound(e) => write!(f, "The model file wasn't found: {e}"),
            Self::Mismatch(e) => write!(f, "The downloaded file didn't match its published fingerprint, so it was discarded. {e}"),
            Self::Io(e) => write!(f, "Couldn't save the model: {e}"),
        }
    }
}

impl std::error::Error for DownloadError {}

impl From<std::io::Error> for DownloadError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

impl From<reqwest::Error> for DownloadError {
    fn from(e: reqwest::Error) -> Self {
        Self::Network(e.to_string())
    }
}

#[derive(Debug, Deserialize)]
struct TreeEntry {
    path: String,
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    size: u64,
    lfs: Option<Lfs>,
}

#[derive(Debug, Deserialize)]
struct Lfs {
    oid: String,
    size: u64,
}

/// The file to fetch, with the size and hash it must have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub file: String,
    pub size: u64,
    pub sha256: String,
}

pub fn client() -> Result<reqwest::Client, DownloadError> {
    Ok(reqwest::Client::builder()
        .user_agent(concat!("Writiq/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(30))
        .read_timeout(Duration::from_secs(60))
        .build()?)
}

/// Choose the file in a repository listing that the catalogue entry refers to.
pub fn pick_target(entry: &ModelEntry, listing_json: &str) -> Result<Target, DownloadError> {
    let tree: Vec<TreeEntry> =
        serde_json::from_str(listing_json).map_err(|e| DownloadError::Network(format!("unexpected listing: {e}")))?;
    let mut candidates: Vec<&TreeEntry> = tree
        .iter()
        .filter(|t| t.kind == "file" && !t.path.contains('/'))
        .filter(|t| match &entry.file {
            Some(f) => &t.path == f,
            None => t.path.to_lowercase().ends_with(&entry.file_suffix.to_lowercase()),
        })
        .collect();
    // Prefer the shortest name: "Model-Q4_K_M.gguf" over "Model-UD-Q4_K_M.gguf".
    candidates.sort_by_key(|t| t.path.len());
    let t = candidates
        .first()
        .ok_or_else(|| DownloadError::NotFound(format!("no file ending in {} in {}", entry.file_suffix, entry.repo)))?;
    let lfs = t
        .lfs
        .as_ref()
        .ok_or_else(|| DownloadError::NotFound(format!("{} has no published fingerprint", t.path)))?;
    let sha = lfs.oid.trim_start_matches("sha256:").to_lowercase();
    if let Some(pinned) = &entry.sha256 {
        if !pinned.eq_ignore_ascii_case(&sha) {
            return Err(DownloadError::Mismatch(format!(
                "Hugging Face lists {sha} for {} but Writiq expects {pinned}.",
                t.path
            )));
        }
    }
    Ok(Target { file: t.path.clone(), size: lfs.size.max(t.size), sha256: sha })
}

/// Download and verify a model, reporting progress. Returns the installed record.
pub async fn download(
    entry: &ModelEntry,
    store: &Store,
    cancel: &AtomicBool,
    mut on_progress: impl FnMut(Progress),
) -> Result<Installed, DownloadError> {
    let client = client()?;

    // 1. What exactly should arrive?
    let listing_url = format!("{HF}/api/models/{}/tree/{}", entry.repo, entry.revision);
    let resp = client.get(&listing_url).send().await?;
    if !resp.status().is_success() {
        return Err(DownloadError::NotFound(format!("{} ({})", listing_url, resp.status())));
    }
    let target = pick_target(entry, &resp.text().await?)?;

    // 2. Resume or start the transfer, hashing everything already on disk first.
    let part = store.part_path(&entry.id);
    let mut hasher = Sha256::new();
    let mut have: u64 = 0;
    if let Ok(mut f) = tokio::fs::File::open(&part).await {
        let len = f.metadata().await?.len();
        if len <= target.size {
            let mut buf = vec![0u8; 1 << 20];
            loop {
                let n = f.read(&mut buf).await?;
                if n == 0 {
                    break;
                }
                hasher.update(&buf[..n]);
                have += n as u64;
            }
        } else {
            drop(f);
            tokio::fs::remove_file(&part).await?;
        }
    }

    let url = format!("{HF}/{}/resolve/{}/{}", entry.repo, entry.revision, target.file);
    let mut revision = entry.revision.clone();
    if have < target.size {
        let mut req = client.get(&url);
        if have > 0 {
            req = req.header(reqwest::header::RANGE, format!("bytes={have}-"));
        }
        let mut resp = req.send().await?;
        if let Some(commit) = resp.headers().get("x-repo-commit").and_then(|v| v.to_str().ok()) {
            revision = commit.to_string();
        }
        match resp.status().as_u16() {
            206 => {}
            200 if have > 0 => {
                // The server ignored the range: start again.
                hasher = Sha256::new();
                have = 0;
                tokio::fs::remove_file(&part).await.ok();
            }
            200 => {}
            s => return Err(DownloadError::Network(format!("{url} returned {s}"))),
        }
        let mut out = tokio::fs::OpenOptions::new().create(true).append(true).open(&part).await?;
        let mut last_report = 0u64;
        while let Some(chunk) = resp.chunk().await? {
            if cancel.load(Ordering::Relaxed) {
                out.flush().await?;
                return Err(DownloadError::Cancelled);
            }
            out.write_all(&chunk).await?;
            hasher.update(&chunk);
            have += chunk.len() as u64;
            if have > target.size {
                drop(out);
                tokio::fs::remove_file(&part).await.ok();
                return Err(DownloadError::Mismatch("The file is larger than published.".into()));
            }
            if have - last_report >= 1 << 20 || have == target.size {
                last_report = have;
                on_progress(Progress { received: have, total: target.size, stage: Stage::Downloading });
            }
        }
        out.flush().await?;
        out.sync_all().await?;
    }

    // 3. Verify before installing.
    on_progress(Progress { received: have, total: target.size, stage: Stage::Verifying });
    let digest = hex::encode(hasher.finalize());
    if have != target.size || digest != target.sha256 {
        tokio::fs::remove_file(&part).await.ok();
        return Err(DownloadError::Mismatch(format!(
            "Expected {} bytes with SHA-256 {}, got {have} bytes with {digest}.",
            target.size, target.sha256
        )));
    }
    let final_path = store.dir().join(&target.file);
    tokio::fs::rename(&part, &final_path).await?;
    let installed = Installed {
        id: entry.id.clone(),
        file: target.file,
        size: target.size,
        sha256: digest,
        revision,
        installed_at: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0),
    };
    store.record(installed.clone())?;
    Ok(installed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog;

    const LISTING: &str = r#"[
      {"type":"file","oid":"a","size":1519,"path":".gitattributes"},
      {"type":"file","oid":"b","size":1280000000,"path":"Qwen3.5-2B-UD-Q4_K_M.gguf","lfs":{"oid":"1111111111111111111111111111111111111111111111111111111111111111","size":1280000000,"pointerSize":135}},
      {"type":"file","oid":"c","size":1270000000,"path":"Qwen3.5-2B-Q4_K_M.gguf","lfs":{"oid":"2222222222222222222222222222222222222222222222222222222222222222","size":1270000000,"pointerSize":135}},
      {"type":"directory","oid":"d","size":0,"path":"BF16"}
    ]"#;

    #[test]
    fn picks_the_plain_quantisation() {
        let entry = catalog::find("qwen3.5-2b").unwrap();
        let t = pick_target(&entry, LISTING).unwrap();
        assert_eq!(t.file, "Qwen3.5-2B-Q4_K_M.gguf");
        assert_eq!(t.size, 1_270_000_000);
        assert_eq!(t.sha256, "2".repeat(64));
    }

    #[test]
    fn rejects_a_hash_that_differs_from_the_pin() {
        let mut entry = catalog::find("qwen3.5-2b").unwrap();
        entry.sha256 = Some("3".repeat(64));
        assert!(matches!(pick_target(&entry, LISTING), Err(DownloadError::Mismatch(_))));
    }

    #[test]
    fn reports_a_missing_file() {
        let mut entry = catalog::find("qwen3.5-2b").unwrap();
        entry.file_suffix = "Q2_K.gguf".into();
        assert!(matches!(pick_target(&entry, LISTING), Err(DownloadError::NotFound(_))));
    }
}
