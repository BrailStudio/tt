//! Ely.by sign-in (Yggdrasil-style authserver) and the authlib-injector agent that lets the game use it.
use crate::accounts::{new_id, Account, Kind};
use crate::error::{fail, Error, Result};
use serde::Deserialize;
use serde_json::json;
use std::path::Path;

const AUTH: &str = "https://authserver.ely.by/auth";

#[derive(Deserialize)]
struct AuthResp {
    #[serde(rename = "accessToken")]
    access_token: Option<String>,
    #[serde(rename = "clientToken")]
    client_token: Option<String>,
    #[serde(rename = "selectedProfile")]
    selected_profile: Option<Profile>,
    error: Option<String>,
    #[serde(rename = "errorMessage")]
    error_message: Option<String>,
}

#[derive(Deserialize)]
struct Profile {
    id: String,
    name: String,
}

/// `password` may be "password:totp" when the account uses two-factor sign-in.
pub async fn login(http: &reqwest::Client, username: &str, password: &str) -> Result<Account> {
    let client_token = new_id();
    let resp = http
        .post(format!("{AUTH}/authenticate"))
        .json(&json!({
            "username": username,
            "password": password,
            "clientToken": client_token,
            "requestUser": false
        }))
        .send()
        .await?;
    let status = resp.status();
    let body: AuthResp = resp.json().await.map_err(|_| Error::Msg("Ely.by sent an unexpected answer.".into()))?;
    if !status.is_success() || body.access_token.is_none() {
        let m = body.error_message.or(body.error).unwrap_or_else(|| "Sign-in failed.".into());
        if m.to_lowercase().contains("two factor") || m.to_lowercase().contains("two-factor") {
            return fail("This account uses two-factor sign-in. Enter your password followed by a colon and the code, like  mypassword:123456");
        }
        return fail(format!("Ely.by: {m}"));
    }
    let profile = body.selected_profile.ok_or_else(|| Error::Msg("This Ely.by account has no game profile.".into()))?;
    Ok(Account {
        id: new_id(),
        kind: Kind::Elyby,
        name: profile.name,
        uuid: profile.id,
        access_token: body.access_token.unwrap_or_default(),
        refresh_token: None,
        client_token: body.client_token.or(Some(client_token)),
        expires_at: None,
    })
}

/// Checks the stored token; refreshes it when Ely.by no longer accepts it.
pub async fn ensure_valid(http: &reqwest::Client, acc: &Account) -> Result<Option<Account>> {
    let client_token = acc.client_token.clone().unwrap_or_default();
    let ok = http
        .post(format!("{AUTH}/validate"))
        .json(&json!({ "accessToken": acc.access_token }))
        .send()
        .await?
        .status()
        .as_u16()
        == 204;
    if ok {
        return Ok(None);
    }
    let body: AuthResp = http
        .post(format!("{AUTH}/refresh"))
        .json(&json!({ "accessToken": acc.access_token, "clientToken": client_token }))
        .send()
        .await?
        .json()
        .await
        .map_err(|_| Error::Msg("Your Ely.by session expired. Sign in again from Accounts.".into()))?;
    match body.access_token {
        Some(t) => {
            let mut fresh = acc.clone();
            fresh.access_token = t;
            if let Some(c) = body.client_token {
                fresh.client_token = Some(c);
            }
            Ok(Some(fresh))
        }
        None => fail("Your Ely.by session expired. Sign in again from Accounts."),
    }
}

/// Downloads the authlib-injector agent once. It redirects the game's sign-in checks to Ely.by.
pub async fn ensure_agent(http: &reqwest::Client, dest: &Path) -> Result<()> {
    if dest.exists() && std::fs::metadata(dest).map(|m| m.len() > 10_000).unwrap_or(false) {
        return Ok(());
    }
    let meta: serde_json::Value = http
        .get("https://authlib-injector.yushi.moe/artifact/latest.json")
        .send()
        .await?
        .json()
        .await?;
    let url = meta["download_url"]
        .as_str()
        .ok_or_else(|| Error::Msg("Could not find the Ely.by game agent to download.".into()))?;
    let bytes = http.get(url).send().await?.error_for_status()?.bytes().await?;
    if let Some(dir) = dest.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(dest, &bytes)?;
    Ok(())
}
