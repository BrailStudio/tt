use crate::accounts::{dashed, Account, Kind};
use crate::config::Config;
use crate::error::{fail, Result};
use crate::install::{rules_allow, LibraryPlan};
use crate::paths::Paths;
use serde_json::Value;
use std::collections::HashMap;
use std::process::Stdio;
use tauri::{AppHandle, Emitter};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

fn java_binary(cfg: &Config) -> String {
    if let Some(p) = cfg.java_path.as_ref().filter(|p| !p.trim().is_empty()) {
        return p.clone();
    }
    if let Ok(home) = std::env::var("JAVA_HOME") {
        let exe = if cfg!(windows) { "java.exe" } else { "java" };
        let p = std::path::Path::new(&home).join("bin").join(exe);
        if p.exists() {
            return p.to_string_lossy().to_string();
        }
    }
    "java".to_string()
}

fn fill(s: &str, vars: &HashMap<&str, String>) -> String {
    let mut out = s.to_string();
    for (k, v) in vars {
        out = out.replace(&format!("${{{k}}}"), v);
    }
    out
}

fn collect(arr: Option<&Value>, vars: &HashMap<&str, String>) -> Vec<String> {
    let mut out = vec![];
    for a in arr.and_then(|v| v.as_array()).cloned().unwrap_or_default() {
        match &a {
            Value::String(s) => out.push(fill(s, vars)),
            Value::Object(_) => {
                if !rules_allow(a.get("rules")) {
                    continue;
                }
                match &a["value"] {
                    Value::String(s) => out.push(fill(s, vars)),
                    Value::Array(list) => {
                        for v in list {
                            if let Some(s) = v.as_str() {
                                out.push(fill(s, vars));
                            }
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
    out
}

pub struct LaunchInput<'a> {
    pub app: &'a AppHandle,
    pub paths: &'a Paths,
    pub cfg: &'a Config,
    pub account: &'a Account,
    pub version_id: &'a str,
    pub meta: &'a Value,
    pub plan: &'a LibraryPlan,
    pub extra_mods: &'a [std::path::PathBuf],
}

pub async fn start(inp: LaunchInput<'_>) -> Result<()> {
    let LaunchInput { app, paths, cfg, account, version_id, meta, plan, extra_mods } = inp;
    let sep = if cfg!(windows) { ";" } else { ":" };
    let mut cp: Vec<String> = plan.classpath.iter().map(|p| p.to_string_lossy().to_string()).collect();
    cp.push(paths.version_jar(version_id).to_string_lossy().to_string());
    let classpath = cp.join(sep);

    let game_dir = paths.game();
    std::fs::create_dir_all(&game_dir)?;

    let user_type = match account.kind {
        Kind::Microsoft => "msa",
        _ => "legacy",
    };
    let vars: HashMap<&str, String> = HashMap::from([
        ("auth_player_name", account.name.clone()),
        ("version_name", version_id.to_string()),
        ("game_directory", game_dir.to_string_lossy().to_string()),
        ("assets_root", paths.assets().to_string_lossy().to_string()),
        ("game_assets", paths.assets().to_string_lossy().to_string()),
        ("assets_index_name", meta["assetIndex"]["id"].as_str().unwrap_or("legacy").to_string()),
        ("auth_uuid", dashed(&account.uuid)),
        ("auth_access_token", account.access_token.clone()),
        ("auth_session", account.access_token.clone()),
        ("user_type", user_type.to_string()),
        ("user_properties", "{}".to_string()),
        ("version_type", meta["type"].as_str().unwrap_or("release").to_string()),
        ("natives_directory", paths.natives(version_id).to_string_lossy().to_string()),
        ("launcher_name", "FrineLauncher".to_string()),
        ("launcher_version", env!("CARGO_PKG_VERSION").to_string()),
        ("classpath", classpath.clone()),
        ("clientid", String::new()),
        ("auth_xuid", String::new()),
    ]);

    // JVM arguments
    let mut jvm: Vec<String> = vec![format!("-Xmx{}M", cfg.max_ram_mb), "-Xms512M".into()];
    if account.kind == Kind::Elyby {
        jvm.push(format!("-javaagent:{}=ely.by", paths.agent_jar().to_string_lossy()));
    }
    if cfg.optimized_jvm {
        // G1 settings tuned for a client: short pauses, less stutter
        jvm.extend(
            [
                "-XX:+UseG1GC",
                "-XX:+UnlockExperimentalVMOptions",
                "-XX:G1NewSizePercent=20",
                "-XX:G1ReservePercent=20",
                "-XX:MaxGCPauseMillis=50",
                "-XX:G1HeapRegionSize=32M",
            ]
            .map(String::from),
        );
    }
    if let Some(r) = cfg.voice_relay.as_ref().filter(|r| !r.trim().is_empty()) {
        jvm.push(format!("-Dfrine.voice.relay={}", r.trim()));
    }
    if !extra_mods.is_empty() {
        let joined: Vec<String> = extra_mods.iter().map(|p| p.to_string_lossy().to_string()).collect();
        jvm.push(format!("-Dfabric.addMods={}", joined.join(sep)));
    }
    if meta["arguments"]["jvm"].is_array() {
        jvm.extend(collect(Some(&meta["arguments"]["jvm"]), &vars));
    } else {
        jvm.push(format!("-Djava.library.path={}", paths.natives(version_id).to_string_lossy()));
        jvm.push("-cp".into());
        jvm.push(classpath);
    }

    // game arguments
    let game: Vec<String> = if meta["arguments"]["game"].is_array() {
        collect(Some(&meta["arguments"]["game"]), &vars)
    } else if let Some(s) = meta["minecraftArguments"].as_str() {
        s.split_whitespace().map(|p| fill(p, &vars)).collect()
    } else {
        return fail("This version has no launch arguments.");
    };

    let main_class = meta["mainClass"].as_str().unwrap_or("net.minecraft.client.main.Main");
    let mut cmd = Command::new(java_binary(cfg));
    cmd.args(&jvm).arg(main_class).args(&game).current_dir(&game_dir);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).stdin(Stdio::null());
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000); // no console window

    let mut child = cmd.spawn().map_err(|_| {
        crate::error::Error::Msg("Java was not found. Install Java 17 or newer, or set its path in Settings.".into())
    })?;

    if let Some(out) = child.stdout.take() {
        let app = app.clone();
        tokio::spawn(async move {
            let mut lines = BufReader::new(out).lines();
            while let Ok(Some(l)) = lines.next_line().await {
                let _ = app.emit("game-log", l);
            }
        });
    }
    if let Some(err) = child.stderr.take() {
        let app = app.clone();
        tokio::spawn(async move {
            let mut lines = BufReader::new(err).lines();
            while let Ok(Some(l)) = lines.next_line().await {
                let _ = app.emit("game-log", l);
            }
        });
    }
    let app2 = app.clone();
    tokio::spawn(async move {
        let code = child.wait().await.ok().and_then(|s| s.code()).unwrap_or(-1);
        let _ = app2.emit("game-exit", code);
    });
    Ok(())
}
