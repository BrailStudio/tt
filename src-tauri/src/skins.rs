use crate::accounts::Account;
use crate::error::{fail, Error, Result};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde::Serialize;

#[derive(Serialize, Clone, Debug)]
pub struct Skin {
    /// data:image/png;base64,...
    pub data_url: String,
    pub slim: bool,
}

fn to_data_url(bytes: &[u8]) -> String {
    format!("data:image/png;base64,{}", B64.encode(bytes))
}

/// Only 64x64 and legacy 64x32 skins are valid.
fn check_png(bytes: &[u8]) -> Result<()> {
    if bytes.len() < 24 || &bytes[0..8] != b"\x89PNG\r\n\x1a\n" {
        return fail("That file is not a PNG image.");
    }
    let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    if w != 64 || (h != 64 && h != 32) {
        return fail(format!("A skin must be 64x64 (or 64x32) pixels. This image is {w}x{h}."));
    }
    Ok(())
}

async fn fetch_png(http: &reqwest::Client, url: &str) -> Result<Vec<u8>> {
    let r = http.get(url).send().await?;
    if !r.status().is_success() {
        return fail("No skin found.");
    }
    let b = r.bytes().await?.to_vec();
    check_png(&b)?;
    Ok(b)
}

pub async fn mojang_by_uuid(http: &reqwest::Client, uuid: &str) -> Result<Skin> {
    let prof: serde_json::Value = http
        .get(format!("https://sessionserver.mojang.com/session/minecraft/profile/{uuid}"))
        .send()
        .await?
        .json()
        .await
        .map_err(|_| Error::Msg("Could not read that Minecraft profile.".into()))?;
    let value = prof["properties"]
        .as_array()
        .and_then(|a| a.iter().find(|p| p["name"] == "textures"))
        .and_then(|p| p["value"].as_str())
        .ok_or_else(|| Error::Msg("This player has no skin data.".into()))?;
    let tex: serde_json::Value = serde_json::from_slice(&B64.decode(value)?)?;
    let skin = &tex["textures"]["SKIN"];
    let url = skin["url"].as_str().ok_or_else(|| Error::Msg("This player uses a default skin.".into()))?;
    let slim = skin["metadata"]["model"] == "slim";
    let bytes = fetch_png(http, url).await?;
    Ok(Skin { data_url: to_data_url(&bytes), slim })
}

pub async fn mojang_by_name(http: &reqwest::Client, name: &str) -> Result<Skin> {
    let r = http
        .get(format!("https://api.mojang.com/users/profiles/minecraft/{name}"))
        .send()
        .await?;
    if !r.status().is_success() {
        return fail(format!("No Minecraft player named \"{name}\"."));
    }
    let v: serde_json::Value = r.json().await?;
    let id = v["id"].as_str().ok_or_else(|| Error::Msg("Player not found.".into()))?;
    mojang_by_uuid(http, id).await
}

pub async fn elyby_by_name(http: &reqwest::Client, name: &str) -> Result<Skin> {
    if let Ok(r) = http.get(format!("http://skinsystem.ely.by/textures/{name}")).send().await {
        if r.status().is_success() {
            if let Ok(v) = r.json::<serde_json::Value>().await {
                if let Some(url) = v["SKIN"]["url"].as_str() {
                    let slim = v["SKIN"]["metadata"]["model"] == "slim";
                    let bytes = fetch_png(http, url).await?;
                    return Ok(Skin { data_url: to_data_url(&bytes), slim });
                }
            }
        }
    }
    let bytes = fetch_png(http, &format!("http://skinsystem.ely.by/skins/{name}.png"))
        .await
        .map_err(|_| Error::Msg(format!("Ely.by has no skin for \"{name}\".")))?;
    Ok(Skin { data_url: to_data_url(&bytes), slim: false })
}

pub fn from_file(path: &str, slim: bool) -> Result<Skin> {
    let bytes = std::fs::read(path)?;
    check_png(&bytes)?;
    Ok(Skin { data_url: to_data_url(&bytes), slim })
}

/// Changes the skin of a premium account on Mojang's servers.
pub async fn upload_to_mojang(http: &reqwest::Client, acc: &Account, path: &str, slim: bool) -> Result<()> {
    let bytes = std::fs::read(path)?;
    check_png(&bytes)?;
    let form = reqwest::multipart::Form::new()
        .text("variant", if slim { "slim" } else { "classic" })
        .part(
            "file",
            reqwest::multipart::Part::bytes(bytes).file_name("skin.png").mime_str("image/png")?,
        );
    let r = http
        .post("https://api.minecraftservices.com/minecraft/profile/skins")
        .bearer_auth(&acc.access_token)
        .multipart(form)
        .send()
        .await?;
    if !r.status().is_success() {
        return fail("Mojang did not accept the skin. Try again in a minute.");
    }
    Ok(())
}
