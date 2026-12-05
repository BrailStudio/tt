use crate::error::Result;
use crate::paths::Paths;
use serde::{Deserialize, Serialize};

const MANIFEST: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

#[derive(Deserialize, Clone, Debug)]
struct Manifest {
    versions: Vec<Entry>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Entry {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub url: String,
    #[serde(rename = "releaseTime")]
    pub release_time: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct VersionView {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(rename = "releaseTime")]
    pub release_time: String,
    pub installed: bool,
}

pub fn is_installed(paths: &Paths, id: &str) -> bool {
    paths.version_json(id).exists() && paths.version_jar(id).exists()
}

pub async fn fetch_entries(http: &reqwest::Client) -> Result<Vec<Entry>> {
    let m: Manifest = http.get(MANIFEST).send().await?.error_for_status()?.json().await?;
    Ok(m.versions)
}

pub async fn list(http: &reqwest::Client, paths: &Paths) -> Result<Vec<VersionView>> {
    match fetch_entries(http).await {
        Ok(entries) => Ok(entries
            .into_iter()
            .map(|e| VersionView {
                installed: is_installed(paths, &e.id),
                id: e.id,
                kind: e.kind,
                release_time: e.release_time,
            })
            .collect()),
        // Offline: show what is already on disk.
        Err(_) => Ok(installed_only(paths)),
    }
}

fn installed_only(paths: &Paths) -> Vec<VersionView> {
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(paths.versions()) {
        for e in rd.flatten() {
            let id = e.file_name().to_string_lossy().to_string();
            if is_installed(paths, &id) {
                let kind = if id.contains('w') || id.contains("pre") || id.contains("rc") { "snapshot" } else { "release" };
                out.push(VersionView { id, kind: kind.into(), release_time: String::new(), installed: true });
            }
        }
    }
    out.sort_by(|a, b| b.id.cmp(&a.id));
    out
}
