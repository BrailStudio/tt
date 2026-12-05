//! The launcher-managed performance pack and the in-game menu mod.
//! Files live in <data>/managed/<mc>/, are checked against Modrinth's SHA-512 on every launch,
//! and are passed to Fabric with -Dfabric.addMods, so they never appear in the game's mods folder.
use crate::error::{fail, Error, Result};
use crate::install::emit_progress;
use crate::paths::Paths;
use serde_json::Value;
use sha2::{Digest, Sha512};
use std::collections::HashSet;
use std::path::PathBuf;
use tauri::{AppHandle, Emitter, Manager};

/// (Modrinth slug, name shown in Settings). Fabric API is required by the in-game menu.
const BASE: &[(&str, &str)] = &[
    ("fabric-api", "Fabric API"),
    ("lithium", "Lithium"),
    ("ferrite-core", "FerriteCore"),
];
const SODIUM_SET: &[(&str, &str)] = &[
    ("sodium", "Sodium"),
    ("entityculling", "Entity Culling"),
    ("moreculling", "More Culling"),
    ("immediatelyfast", "ImmediatelyFast"),
    ("modernfix", "ModernFix"),
];
/// Terrain-only Vulkan add-on that is designed to sit next to Sodium (experimental).
const VULKAN_TERRAIN: &[(&str, &str)] = &[("aerogelvk", "AerogelVK (Vulkan terrain)")];
/// Full Vulkan renderer. It replaces Sodium, so Sodium and friends are left out.
const VULKANMOD: &[(&str, &str)] = &[("vulkanmod", "VulkanMod (Vulkan)")];

fn pack_for(renderer: &str) -> Vec<(&'static str, &'static str)> {
    let mut v: Vec<(&str, &str)> = BASE.to_vec();
    match renderer {
        "vulkanmod" => v.extend_from_slice(VULKANMOD),
        "vulkan-terrain" => {
            v.extend_from_slice(SODIUM_SET);
            v.extend_from_slice(VULKAN_TERRAIN);
        }
        _ => v.extend_from_slice(SODIUM_SET),
    }
    v
}

pub fn display_names(renderer: &str) -> Vec<String> {
    let mut v: Vec<String> = pack_for(renderer).iter().map(|(_, n)| n.to_string()).collect();
    v.push("Frine in-game menu (Right Shift)".into());
    v
}

struct Pick {
    project_id: String,
    url: String,
    filename: String,
    sha512: String,
    deps: Vec<String>,
}

async fn newest(http: &reqwest::Client, project: &str, mc: &str) -> Result<Option<Pick>> {
    let r = http
        .get(format!("https://api.modrinth.com/v2/project/{project}/version"))
        .query(&[("loaders", "[\"fabric\"]".to_string()), ("game_versions", format!("[\"{mc}\"]"))])
        .send()
        .await?;
    if !r.status().is_success() {
        return Ok(None);
    }
    let versions: Vec<Value> = r.json().await?;
    let v = versions
        .iter()
        .find(|v| v["version_type"] == "release")
        .or_else(|| versions.first());
    let Some(v) = v else { return Ok(None) };
    let files = v["files"].as_array().cloned().unwrap_or_default();
    let Some(f) = files.iter().find(|f| f["primary"] == true).or_else(|| files.first()) else {
        return Ok(None);
    };
    let (Some(url), Some(filename), Some(sha512)) =
        (f["url"].as_str(), f["filename"].as_str(), f["hashes"]["sha512"].as_str())
    else {
        return Ok(None);
    };
    let deps = v["dependencies"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .filter(|d| d["dependency_type"] == "required")
        .filter_map(|d| d["project_id"].as_str().map(String::from))
        .collect();
    Ok(Some(Pick {
        project_id: v["project_id"].as_str().unwrap_or(project).to_string(),
        url: url.into(),
        filename: filename.into(),
        sha512: sha512.to_lowercase(),
        deps,
    }))
}

fn sha512_of(path: &PathBuf) -> Option<String> {
    std::fs::read(path).ok().map(|b| hex::encode(Sha512::digest(&b)))
}

struct Resolved {
    picks: Vec<Pick>,
    found: HashSet<String>,
    online: bool,
}

async fn resolve(http: &reqwest::Client, mc: &str, slugs: &[(&str, &str)]) -> Resolved {
    let mut picks: Vec<Pick> = vec![];
    let mut seen: HashSet<String> = HashSet::new();
    let mut found: HashSet<String> = HashSet::new();
    let mut queue: Vec<String> = slugs.iter().map(|(s, _)| s.to_string()).collect();
    let mut online = true;
    while let Some(slug) = queue.pop() {
        match newest(http, &slug, mc).await {
            Ok(Some(p)) => {
                found.insert(slug.clone());
                if seen.insert(p.project_id.clone()) {
                    queue.extend(p.deps.iter().cloned());
                    picks.push(p);
                }
            }
            Ok(None) => {}
            Err(_) => {
                online = false;
                break;
            }
        }
    }
    Resolved { picks, found, online }
}

/// Downloads (or verifies) the pack for `mc` and returns the jar paths to hand to Fabric.
/// Mods that do not exist for this Minecraft version are skipped. If the chosen Vulkan renderer
/// has no release for this version, the normal Sodium pack is used instead.
pub async fn prepare(app: &AppHandle, http: &reqwest::Client, paths: &Paths, mc: &str, renderer: &str) -> Result<Vec<PathBuf>> {
    let dir = paths.managed(mc);
    std::fs::create_dir_all(&dir)?;

    let mut r = resolve(http, mc, &pack_for(renderer)).await;
    if r.online {
        let note = |m: String| {
            let _ = app.emit("game-log", m);
        };
        if renderer == "vulkanmod" && !r.found.contains("vulkanmod") {
            note(format!("[Frine] VulkanMod has no release for {mc}. Using Sodium instead."));
            r = resolve(http, mc, &pack_for("sodium")).await;
        } else if renderer == "vulkan-terrain" && !r.found.contains("aerogelvk") {
            note(format!("[Frine] The Vulkan terrain add-on has no release for {mc}. Using Sodium only."));
        }
    }
    let (picks, online) = (r.picks, r.online);

    let mut out: Vec<PathBuf> = vec![];
    if online {
        let total = picks.len() as u64;
        let mut keep: HashSet<String> = HashSet::new();
        for (i, p) in picks.iter().enumerate() {
            emit_progress(app, "Performance pack", i as u64, total);
            let dest = dir.join(&p.filename);
            if sha512_of(&dest).as_deref() != Some(p.sha512.as_str()) {
                let bytes = http.get(&p.url).send().await?.error_for_status()?.bytes().await?;
                if hex::encode(Sha512::digest(&bytes)) != p.sha512 {
                    return fail(format!("{} did not match its checksum.", p.filename));
                }
                std::fs::write(&dest, &bytes)?;
            }
            keep.insert(p.filename.clone());
            out.push(dest);
        }
        // remove anything that is not on the list (old versions, or files someone dropped in)
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if name != "frine-client.jar" && !keep.contains(&name) {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        }
    } else {
        // offline: use what is already here
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().to_string();
                if n.ends_with(".jar") && n != "frine-client.jar" {
                    out.push(e.path());
                }
            }
        }
        if out.is_empty() {
            return Err(Error::Msg("Performance pack unavailable offline the first time.".into()));
        }
    }

    // the in-game menu, shipped inside the launcher
    let name = format!("frine-client-{mc}.jar");
    let mut candidates: Vec<PathBuf> = vec![];
    if let Ok(res) = app.path().resource_dir() {
        candidates.push(res.join("mods").join(&name));
    }
    if let Some(m) = option_env!("CARGO_MANIFEST_DIR") {
        candidates.push(PathBuf::from(m).join("mods").join(&name));
    }
    if let Some(src) = candidates.into_iter().find(|p| p.exists()) {
        let dest = dir.join("frine-client.jar");
        std::fs::copy(src, &dest)?;
        out.push(dest);
    }
    emit_progress(app, "Performance pack", 1, 1);
    Ok(out)
}
