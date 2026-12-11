//! The catalogue of local models Writiq offers, embedded at build time from `models/catalog.json`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelEntry {
    pub id: String,
    pub name: String,
    pub summary: String,
    pub family: String,
    pub parameters: String,
    /// Approximate download size, shown before the exact size is known.
    pub size_bytes: u64,
    pub min_ram_gb: u32,
    pub license: String,
    pub license_url: String,
    pub source_url: String,
    /// How prompts are rendered for this model (see `writiq_engine::prompts::ChatFormat`).
    pub chat_format: String,
    #[serde(default)]
    pub recommended: bool,
    /// Hugging Face repository holding the GGUF file.
    pub repo: String,
    /// Commit hash (preferred) or branch to download from.
    pub revision: String,
    /// The file whose name ends with this suffix is the one downloaded.
    pub file_suffix: String,
    /// Exact file name, when known. Takes precedence over `file_suffix`.
    #[serde(default)]
    pub file: Option<String>,
    /// Expected SHA-256 of the file, when pinned. Otherwise the hash Hugging Face records for the
    /// file at `revision` is used, and recorded locally after verification.
    #[serde(default)]
    pub sha256: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CatalogFile {
    models: Vec<ModelEntry>,
}

const CATALOG_JSON: &str = include_str!("../../../models/catalog.json");

/// All models in the catalogue, recommended first.
pub fn models() -> Vec<ModelEntry> {
    let mut list = serde_json::from_str::<CatalogFile>(CATALOG_JSON)
        .expect("models/catalog.json is valid")
        .models;
    list.sort_by_key(|m| !m.recommended);
    list
}

pub fn find(id: &str) -> Option<ModelEntry> {
    models().into_iter().find(|m| m.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogue_is_well_formed() {
        let list = models();
        assert!(!list.is_empty());
        assert!(list[0].recommended, "a recommended model comes first");
        let mut ids: Vec<_> = list.iter().map(|m| m.id.as_str()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), list.len(), "model ids are unique");
        for m in &list {
            assert!(m.file_suffix.ends_with(".gguf") || m.file.as_deref().is_some_and(|f| f.ends_with(".gguf")));
            assert!(["chatmlNoThink", "chatml", "gemma"].contains(&m.chat_format.as_str()));
            assert!(m.license_url.starts_with("https://") && m.source_url.starts_with("https://"));
            if let Some(h) = &m.sha256 {
                assert_eq!(h.len(), 64);
            }
        }
    }
}
