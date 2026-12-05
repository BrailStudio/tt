use std::path::PathBuf;

#[derive(Clone)]
pub struct Paths {
    pub root: PathBuf,
}

impl Paths {
    pub fn new() -> Self {
        let root = dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("FrineLauncher");
        Paths { root }
    }
    pub fn config_file(&self) -> PathBuf { self.root.join("config.json") }
    pub fn accounts_file(&self) -> PathBuf { self.root.join("accounts.json") }
    pub fn versions(&self) -> PathBuf { self.root.join("versions") }
    pub fn version_dir(&self, id: &str) -> PathBuf { self.versions().join(id) }
    pub fn version_json(&self, id: &str) -> PathBuf { self.version_dir(id).join(format!("{id}.json")) }
    pub fn version_jar(&self, id: &str) -> PathBuf { self.version_dir(id).join(format!("{id}.jar")) }
    pub fn natives(&self, id: &str) -> PathBuf { self.version_dir(id).join("natives") }
    pub fn libraries(&self) -> PathBuf { self.root.join("libraries") }
    pub fn assets(&self) -> PathBuf { self.root.join("assets") }
    pub fn game(&self) -> PathBuf { self.root.join("minecraft") }
    /// Launcher-owned mods. Never inside the game folder, never shown to the player.
    pub fn managed(&self, mc: &str) -> PathBuf { self.root.join("managed").join(mc) }
    pub fn agent_jar(&self) -> PathBuf { self.root.join("tools").join("authlib-injector.jar") }
}
