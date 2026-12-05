//! Microsoft (premium) sign-in using the OAuth device-code flow.
//! You must register your own Azure app and build with FRINE_MS_CLIENT_ID set (see README).
use crate::accounts::{new_id, now_secs, Account, Kind};
use crate::error::{fail, Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::time::{Duration, Instant};

const SCOPE: &str = "XboxLive.signin offline_access";
const DEVICE_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode";
const TOKEN_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/token";

fn client_id() -> Result<&'static str> {
    match option_env!("FRINE_MS_CLIENT_ID") {
        Some(id) if !id.is_empty() => Ok(id),
        _ => fail("Microsoft sign-in is not set up in this build. Register an Azure app and build with FRINE_MS_CLIENT_ID (see README)."),
    }
}

#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct DeviceCode {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub expires_in: u64,
    #[serde(default = "five")]
    pub interval: u64,
}
fn five() -> u64 { 5 }

#[derive(Deserialize, Debug)]
struct TokenResp {
    access_token: Option<String>,
    refresh_token: Option<String>,
    error: Option<String>,
    error_description: Option<String>,
}

pub async fn request_device_code(http: &reqwest::Client) -> Result<DeviceCode> {
    let r = http
        .post(DEVICE_URL)
        .form(&[("client_id", client_id()?), ("scope", SCOPE)])
        .send()
        .await?;
    if !r.status().is_success() {
        let t = r.text().await.unwrap_or_default();
        return fail(format!("Microsoft refused the sign-in request: {t}"));
    }
    Ok(r.json().await?)
}

/// Waits until the person finishes signing in, then returns (ms_access, ms_refresh).
pub async fn poll_for_token(http: &reqwest::Client, dc: &DeviceCode) -> Result<(String, String)> {
    let deadline = Instant::now() + Duration::from_secs(dc.expires_in);
    let mut interval = dc.interval.max(1);
    loop {
        tokio::time::sleep(Duration::from_secs(interval)).await;
        if Instant::now() > deadline {
            return fail("The sign-in code expired. Start again.");
        }
        let t: TokenResp = http
            .post(TOKEN_URL)
            .form(&[
                ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
                ("client_id", client_id()?),
                ("device_code", dc.device_code.as_str()),
            ])
            .send()
            .await?
            .json()
            .await?;
        if let (Some(a), Some(r)) = (t.access_token.clone(), t.refresh_token.clone()) {
            return Ok((a, r));
        }
        match t.error.as_deref() {
            Some("authorization_pending") => continue,
            Some("slow_down") => interval += 5,
            Some("authorization_declined") => return fail("Sign-in was declined."),
            Some("expired_token") => return fail("The sign-in code expired. Start again."),
            other => {
                return fail(format!(
                    "Sign-in failed: {}",
                    t.error_description.unwrap_or_else(|| other.unwrap_or("unknown error").to_string())
                ))
            }
        }
    }
}

async fn refresh_ms(http: &reqwest::Client, refresh: &str) -> Result<(String, String)> {
    let t: TokenResp = http
        .post(TOKEN_URL)
        .form(&[
            ("grant_type", "refresh_token"),
            ("client_id", client_id()?),
            ("refresh_token", refresh),
            ("scope", SCOPE),
        ])
        .send()
        .await?
        .json()
        .await?;
    match (t.access_token, t.refresh_token) {
        (Some(a), Some(r)) => Ok((a, r)),
        _ => fail("Your Microsoft session expired. Sign in again from Accounts."),
    }
}

/// Microsoft token -> Xbox Live -> XSTS -> Minecraft services -> profile.
async fn minecraft_session(http: &reqwest::Client, ms_access: &str, ms_refresh: String) -> Result<Account> {
    let xbl: serde_json::Value = http
        .post("https://user.auth.xboxlive.com/user/authenticate")
        .json(&json!({
            "Properties": { "AuthMethod": "RPS", "SiteName": "user.auth.xboxlive.com", "RpsTicket": format!("d={ms_access}") },
            "RelyingParty": "http://auth.xboxlive.com",
            "TokenType": "JWT"
        }))
        .send()
        .await?
        .json()
        .await?;
    let xbl_token = xbl["Token"].as_str().ok_or_else(|| Error::Msg("Xbox Live sign-in failed.".into()))?;
    let uhs = xbl["DisplayClaims"]["xui"][0]["uhs"].as_str().unwrap_or_default().to_string();

    let xsts_resp = http
        .post("https://xsts.auth.xboxlive.com/xsts/authorize")
        .json(&json!({
            "Properties": { "SandboxId": "RETAIL", "UserTokens": [xbl_token] },
            "RelyingParty": "rp://api.minecraftservices.com/",
            "TokenType": "JWT"
        }))
        .send()
        .await?;
    let xsts: serde_json::Value = xsts_resp.json().await?;
    if let Some(code) = xsts["XErr"].as_u64() {
        return fail(match code {
            2148916233 => "This Microsoft account has no Xbox profile. Create one at xbox.com, then try again.".to_string(),
            2148916235 => "Xbox Live is not available in your country.".to_string(),
            2148916238 => "This is a child account. Add it to a Microsoft family group to continue.".to_string(),
            c => format!("Xbox sign-in was refused (code {c})."),
        });
    }
    let xsts_token = xsts["Token"].as_str().ok_or_else(|| Error::Msg("Xbox sign-in failed.".into()))?;

    let mc: serde_json::Value = http
        .post("https://api.minecraftservices.com/authentication/login_with_xbox")
        .json(&json!({ "identityToken": format!("XBL3.0 x={uhs};{xsts_token}") }))
        .send()
        .await?
        .json()
        .await?;
    let mc_token = mc["access_token"].as_str().ok_or_else(|| Error::Msg("Minecraft sign-in failed.".into()))?.to_string();
    let expires_in = mc["expires_in"].as_u64().unwrap_or(86_400);

    let pr = http
        .get("https://api.minecraftservices.com/minecraft/profile")
        .bearer_auth(&mc_token)
        .send()
        .await?;
    if pr.status().as_u16() == 404 {
        return fail("This Microsoft account does not own Minecraft: Java Edition.");
    }
    let profile: serde_json::Value = pr.json().await?;
    let (id, name) = match (profile["id"].as_str(), profile["name"].as_str()) {
        (Some(i), Some(n)) => (i.to_string(), n.to_string()),
        _ => return fail("Could not read the Minecraft profile."),
    };
    Ok(Account {
        id: new_id(),
        kind: Kind::Microsoft,
        name,
        uuid: id,
        access_token: mc_token,
        refresh_token: Some(ms_refresh),
        client_token: None,
        expires_at: Some(now_secs() + expires_in),
    })
}

pub async fn complete_login(http: &reqwest::Client, ms_access: &str, ms_refresh: String) -> Result<Account> {
    minecraft_session(http, ms_access, ms_refresh).await
}

/// Returns a fresh copy of the account if its token is near expiry.
pub async fn refresh_if_needed(http: &reqwest::Client, acc: &Account) -> Result<Option<Account>> {
    let exp = acc.expires_at.unwrap_or(0);
    if now_secs() + 120 < exp {
        return Ok(None);
    }
    let refresh = acc
        .refresh_token
        .clone()
        .ok_or_else(|| Error::Msg("Your Microsoft session expired. Sign in again from Accounts.".into()))?;
    let (a, r) = refresh_ms(http, &refresh).await?;
    let mut fresh = minecraft_session(http, &a, r).await?;
    fresh.id = acc.id.clone();
    Ok(Some(fresh))
}
