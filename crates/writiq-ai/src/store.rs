//! Installed models on this device: a folder of GGUF files plus a small manifest recording what
//! was verified when each file was downloaded.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Installed {
    pub id: String,
    pub file: String,
    pub size: u64,
    pub sha256: String,
    /// The repository commit the file came from.
    pub revision: String,
    pub installed_at: u64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Manifest {
    pub models: BTreeMap<String, Installed>,
}

pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn new(dir: impl Into<PathBuf>) -> std::io::Result<Self> {
        let dir = dir.into();
        std::fs::create_dir_all(&dir)?;
        Ok(Self { dir })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn manifest_path(&self) -> PathBuf {
        self.dir.join("manifest.json")
    }

    pub fn manifest(&self) -> Manifest {
        std::fs::read(self.manifest_path())
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    fn save(&self, m: &Manifest) -> std::io::Result<()> {
        let tmp = self.dir.join("manifest.json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(m).expect("manifest serialises"))?;
        std::fs::rename(tmp, self.manifest_path())
    }

    /// An installed model whose file is still present with the recorded size.
    pub fn installed(&self, id: &str) -> Option<(Installed, PathBuf)> {
        let entry = self.manifest().models.get(id)?.clone();
        let path = self.dir.join(&entry.file);
        let len = std::fs::metadata(&path).ok()?.len();
        (len == entry.size).then_some((entry, path))
    }

    pub fn record(&self, entry: Installed) -> std::io::Result<()> {
        let mut m = self.manifest();
        m.models.insert(entry.id.clone(), entry);
        self.save(&m)
    }

    pub fn remove(&self, id: &str) -> std::io::Result<()> {
        let mut m = self.manifest();
        if let Some(e) = m.models.remove(id) {
            let _ = std::fs::remove_file(self.dir.join(&e.file));
        }
        let _ = std::fs::remove_file(self.part_path(id));
        self.save(&m)
    }

    /// Where an unfinished download is kept so it can resume.
    pub fn part_path(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{id}.part"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_and_removes() {
        let dir = std::env::temp_dir().join(format!("writiq-store-{}", std::process::id()));
        let store = Store::new(&dir).unwrap();
        std::fs::write(dir.join("m.gguf"), b"12345").unwrap();
        store
            .record(Installed { id: "m".into(), file: "m.gguf".into(), size: 5, sha256: "x".into(), revision: "r".into(), installed_at: 0 })
            .unwrap();
        assert!(store.installed("m").is_some());
        std::fs::write(dir.join("m.gguf"), b"123").unwrap();
        assert!(store.installed("m").is_none(), "a truncated file is not treated as installed");
        store.remove("m").unwrap();
        assert!(!dir.join("m.gguf").exists());
        let _ = std::fs::remove_dir_all(dir);
    }
}
