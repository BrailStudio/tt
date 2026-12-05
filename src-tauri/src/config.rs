use crate::error::Result;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Config {
    pub max_ram_mb: u32,
    pub java_path: Option<String>,
    pub close_on_launch: bool,
    pub show_snapshots: bool,
    pub perf_boost: bool,
    pub optimized_jvm: bool,
    /// "sodium" (default), "vulkan-terrain" (Sodium + a terrain-only Vulkan add-on) or "vulkanmod"
    pub renderer: String,
    pub voice_relay: Option<String>,
    pub last_version: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            max_ram_mb: 2048,
            java_path: None,
            close_on_launch: false,
            show_snapshots: false,
            perf_boost: true,
            optimized_jvm: true,
            renderer: "sodium".to_string(),
            voice_relay: None,
            last_version: None,
        }
    }
}

pub fn load_json<T: DeserializeOwned + Default>(path: &Path) -> T {
    std::fs::read(path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

pub fn save_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(value)?)?;
    std::fs::rename(tmp, path)?;
    Ok(())
}
