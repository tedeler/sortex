//! Update check against the releases of a GitHub or Gitea repository.

use anyhow::{Context, Result, anyhow, bail};
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateInfo {
    pub current: String,
    pub latest: String,
    pub url: String,
    pub newer: bool,
}

/// Turn the repository address into the API URL of the latest release.
///
/// * `https://github.com/owner/repo(.git)` → `https://api.github.com/repos/owner/repo/releases/latest`
/// * `https://gitea.local/owner/repo` → `https://gitea.local/api/v1/repos/owner/repo/releases/latest`
pub fn api_url(repo_url: &str) -> Result<String> {
    let u = repo_url.trim().trim_end_matches('/').trim_end_matches(".git");
    let (scheme, rest) = u.split_once("://").ok_or_else(|| anyhow!("Update-Adresse muss mit http(s):// beginnen"))?;
    let mut parts = rest.split('/');
    let host = parts.next().unwrap_or_default();
    let owner = parts.next().unwrap_or_default();
    let repo = parts.next().unwrap_or_default();
    if host.is_empty() || owner.is_empty() || repo.is_empty() {
        bail!("Update-Adresse braucht die Form https://host/besitzer/repository");
    }
    Ok(if host.eq_ignore_ascii_case("github.com") || host.eq_ignore_ascii_case("www.github.com") {
        format!("https://api.github.com/repos/{owner}/{repo}/releases/latest")
    } else {
        format!("{scheme}://{host}/api/v1/repos/{owner}/{repo}/releases/latest")
    })
}

fn parse_version(v: &str) -> Vec<u64> {
    v.trim()
        .trim_start_matches(['v', 'V'])
        .split(['.', '-', '+'])
        .take(3)
        .map(|p| p.parse().unwrap_or(0))
        .collect()
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    let mut a = parse_version(latest);
    let mut b = parse_version(current);
    a.resize(3, 0);
    b.resize(3, 0);
    a > b
}

pub fn check(repo_url: &str, current: &str) -> Result<UpdateInfo> {
    let api = api_url(repo_url)?;
    let agent = ureq::Agent::new_with_config(
        ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(20)))
            .http_status_as_error(false)
            .build(),
    );
    let mut resp = agent
        .get(&api)
        .header("Accept", "application/json")
        .header("User-Agent", &format!("Sortex/{current}"))
        .call()
        .map_err(|e| anyhow!("Update-Server nicht erreichbar: {e}"))?;
    let status = resp.status().as_u16();
    if status == 404 {
        bail!("Für dieses Repository gibt es noch kein Release");
    }
    if !(200..300).contains(&status) {
        bail!("Update-Server meldet Fehler {status}");
    }
    let v: serde_json::Value = resp.body_mut().read_json().context("Unerwartete Antwort des Update-Servers")?;
    let latest = v["tag_name"].as_str().unwrap_or_default().to_string();
    if latest.is_empty() {
        bail!("Das Release hat keine Versionsnummer");
    }
    let url = v["html_url"].as_str().unwrap_or(repo_url).to_string();
    Ok(UpdateInfo { newer: is_newer(&latest, current), current: current.to_string(), latest, url })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_urls() {
        assert_eq!(
            api_url("https://github.com/torsten/sortex.git").unwrap(),
            "https://api.github.com/repos/torsten/sortex/releases/latest"
        );
        assert_eq!(
            api_url("http://gitea.local:3000/torsten/sortex/").unwrap(),
            "http://gitea.local:3000/api/v1/repos/torsten/sortex/releases/latest"
        );
        assert!(api_url("github.com/x").is_err());
    }

    #[test]
    fn versions() {
        assert!(is_newer("v0.2.0", "0.1.9"));
        assert!(is_newer("1.0", "0.9.9"));
        assert!(!is_newer("v0.1.0", "0.1.0"));
        assert!(!is_newer("0.1.0", "0.2.0"));
    }
}
