use crate::error::{fail, Error, Result};
use crate::paths::Paths;
use crate::versions;
use futures_util::{StreamExt, TryStreamExt};
use serde::Serialize;
use serde_json::Value;
use sha1::{Digest, Sha1};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Emitter};

#[derive(Serialize, Clone)]
pub struct Progress {
    pub stage: String,
    pub done: u64,
    pub total: u64,
}

pub fn emit_progress(app: &AppHandle, stage: &str, done: u64, total: u64) {
    let _ = app.emit(
        "install-progress",
        Progress {
            stage: stage.into(),
            done,
            total,
        },
    );
}

pub fn os_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "osx"
    } else {
        "linux"
    }
}

/// Evaluates a Mojang "rules" array. No rules means allowed. Feature flags are all off.
pub fn rules_allow(rules: Option<&Value>) -> bool {
    let Some(rules) = rules.and_then(|r| r.as_array()) else {
        return true;
    };

    if rules.is_empty() {
        return true;
    }

    let mut allowed = false;

    for rule in rules {
        let mut matches = true;

        if let Some(os) = rule.get("os") {
            if let Some(n) = os.get("name").and_then(|v| v.as_str()) {
                matches &= n == os_name();
            }

            if let Some(a) = os.get("arch").and_then(|v| v.as_str()) {
                matches &= (a == "x86") == cfg!(target_arch = "x86");
            }
        }

        if let Some(f) = rule.get("features").and_then(|v| v.as_object()) {
            matches &= f.values().all(|v| v.as_bool() == Some(false));
        }

        if matches {
            allowed = rule.get("action").and_then(|v| v.as_str()) == Some("allow");
        }
    }

    allowed
}

struct Task {
    url: String,
    dest: PathBuf,
    sha1: Option<String>,
}

async fn download(http: &reqwest::Client, t: &Task) -> Result<()> {
    if t.dest.exists() {
        match &t.sha1 {
            Some(want) => {
                let have = tokio::fs::read(&t.dest)
                    .await
                    .ok()
                    .map(|b| hex::encode(Sha1::digest(&b)));

                if have.as_deref() == Some(want.as_str()) {
                    return Ok(());
                }
            }
            None => {
                if std::fs::metadata(&t.dest)
                    .map(|m| m.len() > 0)
                    .unwrap_or(false)
                {
                    return Ok(());
                }
            }
        }
    }

    if let Some(dir) = t.dest.parent() {
        tokio::fs::create_dir_all(dir).await?;
    }

    let mut last = None;

    for _ in 0..3 {
        match http.get(&t.url).send().await.and_then(|r| r.error_for_status()) {
            Ok(r) => match r.bytes().await {
                Ok(bytes) => {
                    if let Some(want) = &t.sha1 {
                        if &hex::encode(Sha1::digest(&bytes)) != want {
                            last = Some(Error::Msg(format!(
                                "Download was corrupt: {}",
                                t.url
                            )));
                            continue;
                        }
                    }

                    let tmp = t.dest.with_extension("part");
                    tokio::fs::write(&tmp, &bytes).await?;
                    tokio::fs::rename(&tmp, &t.dest).await?;

                    return Ok(());
                }
                Err(e) => last = Some(e.into()),
            },
            Err(e) => last = Some(e.into()),
        }
    }

    Err(last.unwrap_or_else(|| Error::Msg("Download failed.".into())))
}

async fn run_all(
    app: &AppHandle,
    http: &reqwest::Client,
    stage: &str,
    tasks: Vec<Task>,
) -> Result<()> {
    let total = tasks.len() as u64;
    let done = Arc::new(AtomicU64::new(0));

    emit_progress(app, stage, 0, total);

    futures_util::stream::iter(tasks.into_iter().map(|t| {
        let http = http.clone();
        let app = app.clone();
        let done = done.clone();
        let stage = stage.to_string();

        async move {
            download(&http, &t).await?;

            let n = done.fetch_add(1, Ordering::SeqCst) + 1;

            if n % 8 == 0 || n == total {
                emit_progress(&app, &stage, n, total);
            }

            Ok::<(), Error>(())
        }
    }))
    .buffer_unordered(16)
    .try_collect::<Vec<()>>()
    .await?;

    Ok(())
}

pub fn lib_native_key(lib: &Value) -> Option<String> {
    let n = lib.get("natives")?.get(os_name())?.as_str()?;

    Some(n.replace(
        "${arch}",
        if cfg!(target_pointer_width = "64") {
            "64"
        } else {
            "32"
        },
    ))
}

pub struct LibraryPlan {
    pub classpath: Vec<PathBuf>,
    pub native_jars: Vec<PathBuf>,
}

fn plan_libraries(paths: &Paths, meta: &Value) -> (LibraryPlan, Vec<Task>) {
    let mut plan = LibraryPlan {
        classpath: vec![],
        native_jars: vec![],
    };

    let mut tasks = vec![];

    for lib in meta["libraries"]
        .as_array()
        .cloned()
        .unwrap_or_default()
    {
        if !rules_allow(lib.get("rules")) {
            continue;
        }

        let name = lib["name"].as_str().unwrap_or_default();

        let mut push =
            |a: &Value, classpath: bool, native: bool, plan: &mut LibraryPlan| {
                let (Some(p), Some(u)) =
                    (a["path"].as_str(), a["url"].as_str())
                else {
                    return;
                };

                let dest = paths.libraries().join(p);

                tasks.push(Task {
                    url: u.into(),
                    dest: dest.clone(),
                    sha1: a["sha1"].as_str().map(String::from),
                });

                if classpath {
                    plan.classpath.push(dest.clone());
                }

                if native {
                    plan.native_jars.push(dest);
                }
            };

        if let Some(key) = lib_native_key(&lib) {
            if let Some(a) = lib["downloads"]["classifiers"].get(&key) {
                push(a, false, true, &mut plan);
            }
        } else if let Some(a) = lib["downloads"].get("artifact") {
            let is_native = name.contains(":natives-");
            push(a, true, is_native, &mut plan);
        }
    }

    (plan, tasks)
}

pub fn extract_natives(jars: &[PathBuf], dir: &Path) -> Result<()> {
    std::fs::create_dir_all(dir)?;

    for jar in jars {
        let mut zip = zip::ZipArchive::new(std::fs::File::open(jar)?)?;

        for i in 0..zip.len() {
            let mut f = zip.by_index(i)?;
            let name = f.name().to_string();

            if f.is_dir() || name.starts_with("META-INF") {
                continue;
            }

            let lower = name.to_lowercase();

            if lower.ends_with(".dll")
                || lower.ends_with(".so")
                || lower.ends_with(".dylib")
                || lower.ends_with(".jnilib")
            {
                let base = Path::new(&name)
                    .file_name()
                    .map(|s| s.to_owned())
                    .unwrap_or_default();

                let mut out = std::fs::File::create(dir.join(base))?;
                std::io::copy(&mut f, &mut out)?;
            }
        }
    }

    Ok(())
}

/// Makes sure a vanilla version is fully on disk.
/// Returns its parsed JSON and the library plan.
pub async fn ensure_installed(
    app: &AppHandle,
    http: &reqwest::Client,
    paths: &Paths,
    id: &str,
) -> Result<(Value, LibraryPlan)> {
    // 1. version json
    emit_progress(app, "Reading version", 0, 1);

    let json_path = paths.version_json(id);

    if !json_path.exists() {
        let entries = versions::fetch_entries(http).await?;

        let entry = entries
            .iter()
            .find(|e| e.id == id)
            .ok_or_else(|| Error::Msg(format!("Version {id} was not found.")))?;

        download(
            http,
            &Task {
                url: entry.url.clone(),
                dest: json_path.clone(),
                sha1: None,
            },
        )
        .await?;
    }

    let meta: Value =
        serde_json::from_slice(&tokio::fs::read(&json_path).await?)?;

    if meta.get("inheritsFrom").is_some() {
        return fail("Modded versions (Fabric, Forge) are not supported in v0.1.0.");
    }

    // 2. client jar
    let client = &meta["downloads"]["client"];

    let (Some(url), Some(sha)) =
        (client["url"].as_str(), client["sha1"].as_str())
    else {
        return fail("This version has no client download.");
    };

    // FIX 1: Added http argument
    run_all(
        app,
        http,
        "Game files",
        vec![Task {
            url: url.into(),
            dest: paths.version_jar(id),
            sha1: Some(sha.into()),
        }],
    )
    .await?;

    // 3. libraries
    let (plan, tasks) = plan_libraries(paths, &meta);

    // FIX 2: Added http argument
    run_all(app, http, "Libraries", tasks).await?;

    // 4. assets
    let idx = &meta["assetIndex"];

    let (Some(idx_id), Some(idx_url)) =
        (idx["id"].as_str(), idx["url"].as_str())
    else {
        return fail("This version has no asset index.");
    };

    let idx_path = paths
        .assets()
        .join("indexes")
        .join(format!("{idx_id}.json"));

    download(
        http,
        &Task {
            url: idx_url.into(),
            dest: idx_path.clone(),
            sha1: idx["sha1"].as_str().map(String::from),
        },
    )
    .await?;

    let index: Value =
        serde_json::from_slice(&tokio::fs::read(&idx_path).await?)?;

    let mut tasks = vec![];

    if let Some(objs) = index["objects"].as_object() {
        for (_, o) in objs {
            if let Some(hash) = o["hash"].as_str() {
                let pre = &hash[..2];

                tasks.push(Task {
                    url: format!(
                        "https://resources.download.minecraft.net/{pre}/{hash}"
                    ),
                    dest: paths
                        .assets()
                        .join("objects")
                        .join(pre)
                        .join(hash),
                    sha1: Some(hash.to_string()),
                });
            }
        }
    }

    // FIX 3: Added http argument
    run_all(app, http, "Sounds and textures", tasks).await?;

    // 5. natives
    emit_progress(app, "Preparing", 0, 1);

    let natives = paths.natives(id);
    let jars = plan.native_jars.clone();

    tokio::task::spawn_blocking(move || {
        extract_natives(&jars, &natives)
    })
    .await??;

    emit_progress(app, "Ready", 1, 1);

    Ok((meta, plan))
}

/// Merges a Fabric launch profile into a vanilla version.
pub async fn apply_fabric(
    app: &AppHandle,
    http: &reqwest::Client,
    paths: &Paths,
    meta: &mut Value,
    plan: &mut LibraryPlan,
    profile: &Value,
) -> Result<()> {
    let mut tasks = vec![];
    let mut added: Vec<PathBuf> = vec![];

    for lib in profile["libraries"]
        .as_array()
        .cloned()
        .unwrap_or_default()
    {
        let Some(rel) = lib["name"]
            .as_str()
            .and_then(crate::fabric::maven_path)
        else {
            continue;
        };

        let mut base = lib["url"]
            .as_str()
            .unwrap_or("https://maven.fabricmc.net/")
            .to_string();

        if !base.ends_with('/') {
            base.push('/');
        }

        let dest = paths.libraries().join(&rel);

        tasks.push(Task {
            url: format!("{base}{rel}"),
            dest: dest.clone(),
            sha1: lib["sha1"].as_str().map(String::from),
        });

        added.push(dest);
    }

    // FIX 4: Added http argument
    run_all(app, http, "Fabric", tasks).await?;

    added.extend(plan.classpath.drain(..));
    plan.classpath = added;

    if let Some(m) = profile["mainClass"].as_str() {
        meta["mainClass"] = Value::String(m.to_string());
    }

    for key in ["jvm", "game"] {
        if let Some(extra) = profile["arguments"][key].as_array() {
            if let Some(dst) = meta["arguments"][key].as_array_mut() {
                dst.extend(extra.iter().cloned());
            }
        }
    }

    Ok(())
}
