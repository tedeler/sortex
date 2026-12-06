//! Update check against the releases of a GitHub or Gitea repository, and
//! installing the Debian package of a release.

use anyhow::{Context, Result, anyhow, bail};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateInfo {
    pub current: String,
    pub latest: String,
    pub url: String,
    pub newer: bool,
    /// The Debian package of the release for this machine, if there is one.
    pub asset: Option<Asset>,
}

/// A downloadable file of a release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asset {
    pub name: String,
    pub url: String,
    pub size: u64,
}

/// Debian name of the architecture this program was built for.
pub fn deb_arch() -> &'static str {
    match std::env::consts::ARCH {
        "x86_64" => "amd64",
        "aarch64" => "arm64",
        "x86" => "i386",
        "arm" => "armhf",
        other => other,
    }
}

/// Pick the Debian package for `arch` from the `assets` list of a release
/// (GitHub and Gitea use the same field names). An `_all.deb` also fits.
pub fn pick_deb(assets: &serde_json::Value, arch: &str) -> Option<Asset> {
    let list = assets.as_array()?;
    let debs: Vec<Asset> = list
        .iter()
        .filter_map(|a| {
            let name = a["name"].as_str()?.to_string();
            let url = a["browser_download_url"].as_str()?.to_string();
            // the name becomes a file name: nothing that leaves the download folder
            if !name.ends_with(".deb") || name.contains('/') || name.starts_with('.') {
                return None;
            }
            Some(Asset { name, url, size: a["size"].as_u64().unwrap_or(0) })
        })
        .collect();
    let arch_suffix = format!("_{arch}.deb");
    debs.iter()
        .find(|a| a.name.ends_with(&arch_suffix))
        .or_else(|| debs.iter().find(|a| a.name.ends_with("_all.deb")))
        .cloned()
}

/// Why the running program cannot replace itself with a Debian package, or
/// None if it can: it must be the packaged program and pkexec and apt-get must exist.
pub fn install_blocker() -> Option<String> {
    let exe = running_exe();
    if !exe.starts_with("/usr/") {
        return Some("Sortex läuft nicht aus dem installierten Paket; Updates lassen sich nur dort einspielen.".into());
    }
    for tool in ["pkexec", "apt-get"] {
        if find_in_path(tool).is_none() {
            return Some(format!("{tool} fehlt; das Update lässt sich nicht direkt installieren."));
        }
    }
    None
}

fn find_in_path(tool: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH").unwrap_or_else(|| "/usr/sbin:/usr/bin:/sbin:/bin".into());
    std::env::split_paths(&path).map(|d| d.join(tool)).find(|p| p.is_file())
}

/// Path of the running program. After a package update replaced the file,
/// Linux reports it as "… (deleted)"; the new file sits at the old path.
pub fn running_exe() -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("/usr/bin/sortex"));
    let s = exe.to_string_lossy();
    match s.strip_suffix(" (deleted)") {
        Some(p) => PathBuf::from(p),
        None => exe,
    }
}

fn agent(timeout: Duration) -> ureq::Agent {
    ureq::Agent::new_with_config(
        ureq::Agent::config_builder()
            .timeout_global(Some(timeout))
            .http_status_as_error(false)
            .build(),
    )
}

/// Download `asset` into a new folder below the temp directory.
/// `progress` gets the share done (0..1) now and then.
pub fn download(asset: &Asset, current: &str, mut progress: impl FnMut(f64)) -> Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("sortex-update-{}", std::process::id()));
    std::fs::create_dir_all(&dir).with_context(|| format!("{} lässt sich nicht anlegen", dir.display()))?;
    let dest = dir.join(&asset.name);
    let part = dir.join(format!("{}.part", asset.name));
    let mut resp = agent(Duration::from_secs(600))
        .get(&asset.url)
        .header("Accept", "application/octet-stream")
        .header("User-Agent", &format!("Sortex/{current}"))
        .call()
        .map_err(|e| anyhow!("Download fehlgeschlagen: {e}"))?;
    let status = resp.status().as_u16();
    if !(200..300).contains(&status) {
        bail!("Download fehlgeschlagen: Server meldet Fehler {status}");
    }
    let total = resp
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(asset.size);
    let mut reader = resp.body_mut().with_config().limit(1 << 30).reader();
    let mut file = std::fs::File::create(&part).with_context(|| format!("{} lässt sich nicht schreiben", part.display()))?;
    let mut buf = vec![0u8; 64 * 1024];
    let mut done: u64 = 0;
    loop {
        let n = reader.read(&mut buf).context("Download abgebrochen")?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).context("Download lässt sich nicht speichern")?;
        done += n as u64;
        if total > 0 {
            progress((done as f64 / total as f64).min(1.0));
        }
    }
    file.flush()?;
    drop(file);
    if total > 0 && done != total {
        bail!("Download unvollständig ({done} von {total} Bytes)");
    }
    std::fs::rename(&part, &dest)?;
    Ok(dest)
}

/// The command that installs a downloaded package: apt-get also pulls in new
/// dependencies, pkexec asks for the password in a system dialog.
pub fn install_command(deb: &Path) -> Command {
    let mut cmd = Command::new("pkexec");
    cmd.args(["apt-get", "install", "-y", "--allow-downgrades", "-o", "Dpkg::Options::=--force-confold"])
        .arg(deb);
    cmd
}

/// Install a downloaded package. Blocks until apt-get is done.
pub fn install(deb: &Path) -> Result<()> {
    if !deb.is_absolute() {
        bail!("Paketpfad muss absolut sein");
    }
    let out = install_command(deb)
        .stdin(std::process::Stdio::null())
        .output()
        .context("pkexec lässt sich nicht starten")?;
    match out.status.code() {
        Some(0) => Ok(()),
        // pkexec: dialog dismissed or not authorised
        Some(126) | Some(127) => bail!("Installation abgebrochen (keine Berechtigung erteilt)"),
        _ => {
            let err = String::from_utf8_lossy(&out.stderr);
            let msg: Vec<&str> = err
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty() && !l.starts_with("N:") && !l.starts_with("W:"))
                .collect();
            let tail = msg.iter().rev().take(3).rev().cloned().collect::<Vec<_>>().join(" ");
            if tail.is_empty() {
                bail!("Installation fehlgeschlagen ({})", out.status)
            }
            bail!("Installation fehlgeschlagen: {tail}")
        }
    }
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
    let mut resp = agent(Duration::from_secs(20))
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
    let asset = pick_deb(&v["assets"], deb_arch());
    Ok(UpdateInfo { newer: is_newer(&latest, current), current: current.to_string(), latest, url, asset })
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

    #[test]
    fn deb_asset() {
        let assets = serde_json::json!([
            {"name": "sortex_0.3.0-1_arm64.deb", "browser_download_url": "https://x/arm", "size": 5},
            {"name": "sortex_0.3.0-1_amd64.deb", "browser_download_url": "https://x/amd", "size": 7},
            {"name": "notes.txt", "browser_download_url": "https://x/txt"}
        ]);
        let a = pick_deb(&assets, "amd64").unwrap();
        assert_eq!(a, Asset { name: "sortex_0.3.0-1_amd64.deb".into(), url: "https://x/amd".into(), size: 7 });
        assert_eq!(pick_deb(&assets, "arm64").unwrap().url, "https://x/arm");
        assert!(pick_deb(&assets, "riscv64").is_none());
        let all = serde_json::json!([{"name": "sortex_1_all.deb", "browser_download_url": "https://x/all"}]);
        assert_eq!(pick_deb(&all, "amd64").unwrap().url, "https://x/all");
        let evil = serde_json::json!([{"name": "../x_amd64.deb", "browser_download_url": "https://x/e"}]);
        assert!(pick_deb(&evil, "amd64").is_none());
        assert!(pick_deb(&serde_json::Value::Null, "amd64").is_none());
    }

    /// Serve `body` once over plain HTTP on a free local port.
    fn serve_once(body: Vec<u8>) -> String {
        use std::io::{BufRead, BufReader};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let mut r = BufReader::new(s.try_clone().unwrap());
            let mut line = String::new();
            while r.read_line(&mut line).unwrap() > 2 {
                line.clear();
            }
            write!(s, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).unwrap();
            s.write_all(&body).unwrap();
        });
        format!("http://127.0.0.1:{port}/sortex_9.9.9-1_amd64.deb")
    }

    #[test]
    fn download_file() {
        let body: Vec<u8> = (0..300_000u32).map(|i| (i % 251) as u8).collect();
        let url = serve_once(body.clone());
        let asset = Asset { name: "sortex_9.9.9-1_amd64.deb".into(), url, size: body.len() as u64 };
        let mut last = 0.0;
        let path = download(&asset, "0.0.1", |p| last = p).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), body);
        assert_eq!(last, 1.0);
        assert!(path.is_absolute());
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn install_cmd() {
        let c = install_command(Path::new("/tmp/a/sortex_1_amd64.deb"));
        assert_eq!(c.get_program(), "pkexec");
        let args: Vec<_> = c.get_args().map(|a| a.to_string_lossy().into_owned()).collect();
        assert_eq!(args.first().map(String::as_str), Some("apt-get"));
        assert_eq!(args.last().map(String::as_str), Some("/tmp/a/sortex_1_amd64.deb"));
    }
}
