use crate::accounts::{self, Account, AccountView, Kind, Store};
use crate::config::{load_json, save_json, Config};
use crate::error::{fail, Error, Result};
use crate::paths::Paths;
use crate::skins::{self, Skin};
use crate::{elyby, fabric, install, launch, microsoft, mods, versions};
use serde::Serialize;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State};

pub struct AppState {
    pub paths: Paths,
    pub config: Mutex<Config>,
    pub store: Mutex<Store>,
    pub http: reqwest::Client,
    pub busy: Mutex<bool>,
}

impl AppState {
    pub fn load() -> Self {
        let paths = Paths::new();
        let config: Config = load_json(&paths.config_file());
        let store: Store = load_json(&paths.accounts_file());
        let http = reqwest::Client::builder()
            .user_agent(concat!("FrineLauncher/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(std::time::Duration::from_secs(15))
            .build()
            .expect("http client");
        AppState { paths, config: Mutex::new(config), store: Mutex::new(store), http, busy: Mutex::new(false) }
    }
    fn save_store(&self) -> Result<()> {
        let s = self.store.lock().unwrap().clone();
        save_json(&self.paths.accounts_file(), &s)
    }
    fn save_config(&self) -> Result<()> {
        let c = self.config.lock().unwrap().clone();
        save_json(&self.paths.config_file(), &c)
    }
    fn add_account(&self, acc: Account) -> Result<AccountView> {
        let saved = self.store.lock().unwrap().upsert(acc);
        self.save_store()?;
        Ok(AccountView::from(&saved))
    }
}

#[derive(Serialize)]
pub struct Snapshot {
    pub config: Config,
    pub accounts: Vec<AccountView>,
    pub active: Option<String>,
    pub data_dir: String,
    pub version: &'static str,
}

#[tauri::command]
pub fn get_state(state: State<'_, AppState>) -> Snapshot {
    let store = state.store.lock().unwrap();
    Snapshot {
        config: state.config.lock().unwrap().clone(),
        accounts: store.views(),
        active: store.active_account().map(|a| a.id.clone()),
        data_dir: state.paths.root.to_string_lossy().to_string(),
        version: env!("CARGO_PKG_VERSION"),
    }
}

#[tauri::command]
pub fn set_config(state: State<'_, AppState>, config: Config) -> Result<Config> {
    let mut c = config;
    c.max_ram_mb = c.max_ram_mb.clamp(512, 65_536);
    *state.config.lock().unwrap() = c.clone();
    state.save_config()?;
    Ok(c)
}

// ---------- accounts ----------

#[tauri::command]
pub fn add_offline(state: State<'_, AppState>, name: String) -> Result<AccountView> {
    let name = name.trim().to_string();
    if !accounts::valid_offline_name(&name) {
        return fail("Use 3 to 16 letters, numbers or underscores.");
    }
    state.add_account(accounts::offline(&name))
}

#[tauri::command]
pub async fn elyby_login(state: State<'_, AppState>, username: String, password: String) -> Result<AccountView> {
    if username.trim().is_empty() || password.is_empty() {
        return fail("Enter your Ely.by username and password.");
    }
    let acc = elyby::login(&state.http, username.trim(), &password).await?;
    state.add_account(acc)
}

/// Starts Microsoft sign-in. Emits `ms-device-code` so the interface can show the code,
/// then waits until the person finishes in their browser.
#[tauri::command]
pub async fn microsoft_login(app: AppHandle, state: State<'_, AppState>) -> Result<AccountView> {
    let dc = microsoft::request_device_code(&state.http).await?;
    app.emit("ms-device-code", &dc)?;
    let (access, refresh) = microsoft::poll_for_token(&state.http, &dc).await?;
    let acc = microsoft::complete_login(&state.http, &access, refresh).await?;
    state.add_account(acc)
}

#[tauri::command]
pub fn select_account(state: State<'_, AppState>, id: String) -> Result<()> {
    {
        let mut s = state.store.lock().unwrap();
        if s.get(&id).is_none() {
            return fail("That account no longer exists.");
        }
        s.active = Some(id);
    }
    state.save_store()
}

#[tauri::command]
pub fn remove_account(state: State<'_, AppState>, id: String) -> Result<()> {
    {
        let mut s = state.store.lock().unwrap();
        s.accounts.retain(|a| a.id != id);
        if s.active.as_deref() == Some(id.as_str()) {
            s.active = s.accounts.first().map(|a| a.id.clone());
        }
    }
    state.save_store()
}

// ---------- skins ----------

fn account_by_id(state: &AppState, id: &str) -> Result<Account> {
    state.store.lock().unwrap().get(id).cloned().ok_or_else(|| Error::Msg("That account no longer exists.".into()))
}

/// None means "no custom skin" - the interface then shows its built-in default.
#[tauri::command]
pub async fn account_skin(state: State<'_, AppState>, id: String) -> Result<Option<Skin>> {
    let acc = account_by_id(&state, &id)?;
    let r = match acc.kind {
        Kind::Microsoft => skins::mojang_by_uuid(&state.http, &acc.uuid).await,
        Kind::Elyby => skins::elyby_by_name(&state.http, &acc.name).await,
        Kind::Offline => return Ok(None),
    };
    Ok(r.ok())
}

#[tauri::command]
pub async fn lookup_skin(state: State<'_, AppState>, provider: String, name: String) -> Result<Skin> {
    let name = name.trim();
    if name.is_empty() {
        return fail("Enter a player name.");
    }
    match provider.as_str() {
        "elyby" => skins::elyby_by_name(&state.http, name).await,
        _ => skins::mojang_by_name(&state.http, name).await,
    }
}

#[tauri::command]
pub fn skin_from_file(path: String, slim: bool) -> Result<Skin> {
    skins::from_file(&path, slim)
}

#[tauri::command]
pub async fn upload_skin(state: State<'_, AppState>, id: String, path: String, slim: bool) -> Result<()> {
    let mut acc = account_by_id(&state, &id)?;
    if acc.kind != Kind::Microsoft {
        return fail("Only premium (Microsoft) accounts can change their skin from here.");
    }
    if let Some(fresh) = microsoft::refresh_if_needed(&state.http, &acc).await? {
        state.add_account(fresh.clone())?;
        acc = fresh;
    }
    skins::upload_to_mojang(&state.http, &acc, &path, slim).await
}

// ---------- versions and launching ----------

#[tauri::command]
pub async fn list_versions(state: State<'_, AppState>) -> Result<Vec<versions::VersionView>> {
    versions::list(&state.http, &state.paths).await
}

struct BusyGuard<'a>(&'a Mutex<bool>);
impl Drop for BusyGuard<'_> {
    fn drop(&mut self) {
        *self.0.lock().unwrap() = false;
    }
}

#[tauri::command]
pub async fn launch_game(app: AppHandle, state: State<'_, AppState>, version_id: String) -> Result<()> {
    {
        let mut b = state.busy.lock().unwrap();
        if *b {
            return fail("Already preparing a launch.");
        }
        *b = true;
    }
    let _guard = BusyGuard(&state.busy);

    let current = {
        let s = state.store.lock().unwrap();
        let a = s.active_account().cloned();
        a
    };
    let mut acc = current.ok_or_else(|| Error::Msg("Add an account first.".into()))?;

    // make sure the sign-in is still good
    match acc.kind {
        Kind::Microsoft => {
            if let Some(fresh) = microsoft::refresh_if_needed(&state.http, &acc).await? {
                state.add_account(fresh.clone())?;
                acc = fresh;
            }
        }
        Kind::Elyby => {
            if let Some(fresh) = elyby::ensure_valid(&state.http, &acc).await? {
                state.add_account(fresh.clone())?;
                acc = fresh;
            }
            install::emit_progress(&app, "Ely.by agent", 0, 1);
            elyby::ensure_agent(&state.http, &state.paths.agent_jar()).await?;
        }
        Kind::Offline => {}
    }

    let (mut meta, mut plan) = install::ensure_installed(&app, &state.http, &state.paths, &version_id).await?;
    let cfg = state.config.lock().unwrap().clone();

    // performance pack + in-game menu (needs Fabric). Any failure falls back to plain vanilla.
    let mut extra_mods: Vec<std::path::PathBuf> = vec![];
    if cfg.perf_boost {
        match try_boost(&app, &state, &version_id, &cfg.renderer, &mut meta, &mut plan).await {
            Ok(m) if m.is_empty() => {
                let _ = app.emit("game-log", format!("[Frine] Performance boost is not available for {version_id}. Starting normally."));
            }
            Ok(m) => {
                let _ = app.emit("game-log", format!("[Frine] Performance boost on: {} mods loaded for {version_id}.", m.len()));
                extra_mods = m;
            }
            Err(e) => {
                let _ = app.emit("game-log", format!("[Frine] Performance boost skipped: {e}"));
            }
        }
    }
    {
        let mut c = state.config.lock().unwrap();
        c.last_version = Some(version_id.clone());
    }
    let _ = state.save_config();

    launch::start(launch::LaunchInput {
        app: &app,
        paths: &state.paths,
        cfg: &cfg,
        account: &acc,
        version_id: &version_id,
        meta: &meta,
        plan: &plan,
        extra_mods: &extra_mods,
    })
    .await?;
    if cfg.close_on_launch {
        if let Some(w) = app.get_webview_window("main") {
            let _ = w.hide();
        }
    }
    Ok(())
}

/// Returns the managed mod jars to load, or an empty list when this version has no Fabric support.
async fn try_boost(
    app: &AppHandle,
    state: &AppState,
    mc: &str,
    renderer: &str,
    meta: &mut serde_json::Value,
    plan: &mut install::LibraryPlan,
) -> Result<Vec<std::path::PathBuf>> {
    let Some(profile) = fabric::profile(&state.http, &state.paths, mc).await? else {
        return Ok(vec![]);
    };
    let jars = mods::prepare(app, &state.http, &state.paths, mc, renderer).await?;
    if jars.is_empty() {
        return Ok(vec![]);
    }
    install::apply_fabric(app, &state.http, &state.paths, meta, plan, &profile).await?;
    Ok(jars)
}

/// Names only, for a read-only list in Settings. Players cannot add, remove or toggle individual mods.
#[tauri::command]
pub fn perf_pack_info(state: State<'_, AppState>) -> Vec<String> {
    let renderer = state.config.lock().unwrap().renderer.clone();
    mods::display_names(&renderer)
}
