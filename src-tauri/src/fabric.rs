//! Fabric loader support: fetches the loader profile for a Minecraft version.
use crate::error::Result;
use crate::paths::Paths;
use serde_json::Value;

/// Returns the Fabric launch profile for `mc`, or None if Fabric does not support that version.
/// Falls back to the last saved profile when offline.
pub async fn profile(http: &reqwest::Client, paths: &Paths, mc: &str) -> Result<Option<Value>> {
    let cache = paths.version_dir(mc).join("fabric-profile.json");
    match fetch(http, mc).await {
        Ok(Some(p)) => {
            if let Some(dir) = cache.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(&cache, serde_json::to_vec(&p)?);
            Ok(Some(p))
        }
        Ok(None) => Ok(None),
        Err(_) => Ok(std::fs::read(&cache).ok().and_then(|b| serde_json::from_slice(&b).ok())),
    }
}

async fn fetch(http: &reqwest::Client, mc: &str) -> Result<Option<Value>> {
    let r = http.get(format!("https://meta.fabricmc.net/v2/versions/loader/{mc}")).send().await?;
    if !r.status().is_success() {
        return Ok(None);
    }
    let list: Value = r.json().await?;
    let Some(loader) = list
        .as_array()
        .and_then(|a| a.iter().find(|l| l["loader"]["stable"] == true))
        .and_then(|l| l["loader"]["version"].as_str())
    else {
        return Ok(None);
    };
    let r = http
        .get(format!("https://meta.fabricmc.net/v2/versions/loader/{mc}/{loader}/profile/json"))
        .send()
        .await?;
    if !r.status().is_success() {
        return Ok(None);
    }
    Ok(Some(r.json().await?))
}

/// "group:artifact:version[:classifier]" -> "group/path/artifact/version/artifact-version.jar"
pub fn maven_path(name: &str) -> Option<String> {
    let mut p = name.split(':');
    let (g, a, v) = (p.next()?, p.next()?, p.next()?);
    let file = match p.next() {
        Some(c) => format!("{a}-{v}-{c}.jar"),
        None => format!("{a}-{v}.jar"),
    };
    Some(format!("{}/{a}/{v}/{file}", g.replace('.', "/")))
}
