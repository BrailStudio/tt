use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Microsoft,
    Elyby,
    Offline,
}

/// Stored on disk. Tokens never leave the Rust side.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Account {
    pub id: String,
    pub kind: Kind,
    pub name: String,
    /// 32 hex characters, no dashes
    pub uuid: String,
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub client_token: Option<String>,
    /// unix seconds when access_token stops being valid (Microsoft only)
    pub expires_at: Option<u64>,
}

/// What the interface is allowed to see.
#[derive(Serialize, Clone, Debug)]
pub struct AccountView {
    pub id: String,
    pub kind: Kind,
    pub name: String,
    pub uuid: String,
}

impl From<&Account> for AccountView {
    fn from(a: &Account) -> Self {
        AccountView { id: a.id.clone(), kind: a.kind, name: a.name.clone(), uuid: a.uuid.clone() }
    }
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Store {
    pub accounts: Vec<Account>,
    pub active: Option<String>,
}

impl Store {
    pub fn get(&self, id: &str) -> Option<&Account> {
        self.accounts.iter().find(|a| a.id == id)
    }
    pub fn active_account(&self) -> Option<&Account> {
        self.active.as_deref().and_then(|id| self.get(id)).or_else(|| self.accounts.first())
    }
    /// Insert or replace (same kind + uuid), and make it the active account.
    pub fn upsert(&mut self, acc: Account) -> Account {
        let id = acc.id.clone();
        if let Some(slot) = self.accounts.iter_mut().find(|a| a.kind == acc.kind && a.uuid == acc.uuid) {
            let keep_id = slot.id.clone();
            *slot = Account { id: keep_id.clone(), ..acc };
            self.active = Some(keep_id);
            return slot.clone();
        }
        self.accounts.push(acc.clone());
        self.active = Some(id);
        acc
    }
    pub fn views(&self) -> Vec<AccountView> {
        self.accounts.iter().map(AccountView::from).collect()
    }
}

pub fn valid_offline_name(name: &str) -> bool {
    (3..=16).contains(&name.len()) && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Same scheme the game uses for offline players: MD5 of "OfflinePlayer:<name>" with UUID v3 bits.
pub fn offline_uuid(name: &str) -> String {
    let mut d = md5::compute(format!("OfflinePlayer:{name}").as_bytes()).0;
    d[6] = (d[6] & 0x0f) | 0x30;
    d[8] = (d[8] & 0x3f) | 0x80;
    hex::encode(d)
}

pub fn new_id() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}

pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn dashed(uuid: &str) -> String {
    if uuid.len() != 32 {
        return uuid.to_string();
    }
    format!("{}-{}-{}-{}-{}", &uuid[0..8], &uuid[8..12], &uuid[12..16], &uuid[16..20], &uuid[20..32])
}

pub fn offline(name: &str) -> Account {
    Account {
        id: new_id(),
        kind: Kind::Offline,
        name: name.to_string(),
        uuid: offline_uuid(name),
        access_token: "0".into(),
        refresh_token: None,
        client_token: None,
        expires_at: None,
    }
}
