//! Crowbar++ Updater / UpdateUserControl port.
//!
//! Replicates the GitHub release check
//! (`api.github.com/repos/ZeqMacaw/Crowbar/releases/latest`), asset
//! selection (`Crowbar_<tag>_<tag>.7z`), status messages, download with
//! unique file names and extraction of the downloaded archive.

use anyhow::{bail, Result};
use std::path::{Path, PathBuf};
use std::process::Command;

pub const DEFAULT_RELEASE_URL: &str =
    "https://api.github.com/repos/ZeqMacaw/Crowbar/releases/latest";
pub const USER_AGENT: &str = "ZeqMacaw_Crowbar";

#[derive(Debug, Clone)]
pub struct ReleaseAsset {
    pub name: String,
    pub url: String,
    pub size: u64,
}

#[derive(Debug, Clone)]
pub struct LatestRelease {
    pub tag: String,
    /// Tag without leading 'v' (e.g. "0.76").
    pub version: String,
    pub body: String,
    pub asset: Option<ReleaseAsset>,
}

#[derive(Debug, Clone)]
pub struct UpdateStatus {
    pub status_message: String,
    pub update_available: bool,
    pub download_is_enabled: bool,
    pub update_is_enabled: bool,
    pub release: Option<LatestRelease>,
}

/// MathModule.BinaryByteUnitsConversion: 1024-based units with up to
/// 2 decimals (T/G/M/K, no "B" suffix below 1 K).
pub fn binary_byte_units(bytes: u64) -> String {
    let mut num = bytes as f64;
    let mut suffix = "";
    if bytes >= 1_099_511_627_776 {
        num = bytes as f64 / 1_099_511_627_776.0;
        suffix = " T";
    } else if bytes >= 1_073_741_824 {
        num = bytes as f64 / 1_073_741_824.0;
        suffix = " G";
    } else if bytes >= 1_048_576 {
        num = bytes as f64 / 1_048_576.0;
        suffix = " M";
    } else if bytes >= 1024 {
        num = bytes as f64 / 1024.0;
        suffix = " K";
    }
    let s = format!("{:.2}", num);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    format!("{}{}", s, suffix)
}

/// Parse the JSON returned by GitHub's releases/latest endpoint.
pub fn parse_latest_release(json: &str) -> Result<LatestRelease> {
    let v: serde_json::Value = serde_json::from_str(json)?;
    let tag = v
        .get("tag_name")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    let version = tag.strip_prefix('v').unwrap_or(&tag).to_string();
    let body = v
        .get("body")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    let mut asset = None;
    if !version.is_empty() {
        let suffix = format!("_{}.7z", version);
        if let Some(arr) = v.get("assets").and_then(|a| a.as_array()) {
            for a in arr {
                let name = a.get("name").and_then(|x| x.as_str()).unwrap_or("");
                if name.starts_with("Crowbar_") && name.ends_with(&suffix) {
                    asset = Some(ReleaseAsset {
                        name: name.to_string(),
                        url: a
                            .get("browser_download_url")
                            .and_then(|x| x.as_str())
                            .unwrap_or("")
                            .to_string(),
                        size: a.get("size").and_then(|x| x.as_u64()).unwrap_or(0),
                    });
                    break;
                }
            }
        }
    }
    Ok(LatestRelease {
        tag,
        version,
        body,
        asset,
    })
}

fn parse_version(s: &str) -> (u64, u64, u64, u64) {
    let s = s.trim().trim_start_matches('v');
    let mut p = [0u64; 4];
    for (i, part) in s.split('.').take(4).enumerate() {
        p[i] = part
            .split('-')
            .next()
            .unwrap_or("")
            .parse::<u64>()
            .unwrap_or(0);
    }
    (p[0], p[1], p[2], p[3])
}

/// System.Version.ToString(2): major.minor.
fn version_to_string_2(v: (u64, u64, u64, u64)) -> String {
    format!("{}.{}", v.0, v.1)
}

/// Updater.CheckForUpdate_DoWork status logic.
pub fn check_release_status(
    current_version: &str,
    json: &str,
    download_is_enabled: bool,
    update_is_enabled: bool,
) -> UpdateStatus {
    let release = parse_latest_release(json).ok();
    let (msg, available) = match &release {
        None => (
            "Unable to get update info. Please try again later.".to_string(),
            false,
        ),
        Some(r) if r.version.is_empty() || r.asset.is_none() => (
            "Unable to get update info. Please try again later.".to_string(),
            false,
        ),
        Some(r) => {
            let remote = parse_version(&format!("{}.0.0", r.version));
            let current = parse_version(current_version);
            if remote > current {
                let size = r.asset.as_ref().map(|a| a.size).unwrap_or(0);
                (
                    format!(
                        "Update to version {} available.   Size: {}",
                        version_to_string_2(remote),
                        binary_byte_units(size)
                    ),
                    true,
                )
            } else {
                ("Crowbar++ is up to date.".to_string(), false)
            }
        }
    };
    UpdateStatus {
        status_message: msg,
        update_available: available,
        download_is_enabled,
        update_is_enabled,
        release,
    }
}

/// Fetch releases/latest JSON. Uses curl so no TLS crate is required on
/// either Linux or Windows (Windows 10+ ships curl.exe).
pub fn fetch_latest_release_json(
    url: &str,
    user_agent: &str,
    curl: Option<&Path>,
) -> Result<String> {
    let tool = curl
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| crate::tools::find_tool("CURL_PATH", &["curl", "curl.exe"]));
    let output = Command::new(&tool)
        .args(["-fsSL", "-A", user_agent, url])
        .output()
        .map_err(|e| anyhow::anyhow!("could not run curl ({}): {}", tool.display(), e))?;
    if !output.status.success() {
        bail!(
            "curl failed with {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Download the selected release asset to `download_dir`, using
/// GetTestedPathFileName for unique names.
pub fn download_release_asset(
    asset: &ReleaseAsset,
    download_dir: &Path,
    curl: Option<&Path>,
) -> Result<PathBuf> {
    if asset.url.is_empty() {
        bail!("release asset has no download URL");
    }
    std::fs::create_dir_all(download_dir)?;
    let dest = crate::tools::tested_path_file(&download_dir.join(&asset.name));
    let tool = curl
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| crate::tools::find_tool("CURL_PATH", &["curl", "curl.exe"]));
    let status = Command::new(&tool)
        .args(["-fsSL", "-A", USER_AGENT, "-o"])
        .arg(&dest)
        .arg(&asset.url)
        .status()
        .map_err(|e| anyhow::anyhow!("could not run curl ({}): {}", tool.display(), e))?;
    if !status.success() {
        let _ = std::fs::remove_file(&dest);
        bail!("curl download failed with {}", status);
    }
    Ok(dest)
}

/// Update_DoWork/Decompress: extract the downloaded archive into the
/// chosen update folder (the ++ extracts with 7zr then launches the
/// extracted CrowbarLauncher). Returns the extractor output.
pub fn extract_update_archive(
    archive: &Path,
    target_dir: &Path,
    sevenz: Option<&Path>,
) -> Result<String> {
    if !archive.is_file() {
        bail!("update archive not found: {}", archive.display());
    }
    std::fs::create_dir_all(target_dir)?;
    let tool = sevenz.map(|p| p.to_path_buf()).unwrap_or_else(|| {
        crate::tools::find_tool(
            "SEVENZ_PATH",
            &["7z", "7zr", "7za", "7z.exe", "7zr.exe"],
        )
    });
    let output = Command::new(&tool)
        .arg("x")
        .arg(archive)
        .arg(format!("-o{}", target_dir.display()))
        .arg("-y")
        .output()
        .map_err(|e| anyhow::anyhow!("could not run 7z ({}): {}", tool.display(), e))?;
    if !output.status.success() {
        bail!(
            "7z extraction failed with {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// UpdateCopySettingsIsChecked: copy the current settings file next to
/// the extracted version so the new version can reuse it.
pub fn copy_settings_to_update_dir(target_dir: &Path) -> Result<Option<PathBuf>> {
    let src = crate::settings::settings_path();
    if !src.is_file() {
        return Ok(None);
    }
    std::fs::create_dir_all(target_dir)?;
    let dst = target_dir.join("settings.txt");
    std::fs::copy(&src, &dst)?;
    Ok(Some(dst))
}


/// Update target folder: UpdateUpdateDownloadPath when UpdateToNewPath is
/// checked, otherwise the running executable's folder (like the ++
/// extracting into the current version folder), falling back to
/// `download_dir` when the exe path is unavailable.
pub fn resolve_update_target(
    settings: &crate::settings::Settings,
    download_dir: &Path,
) -> PathBuf {
    if settings.update_to_new_path && !settings.update_download_path_new.trim().is_empty() {
        return PathBuf::from(&settings.update_download_path_new);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            return dir.to_path_buf();
        }
    }
    download_dir.to_path_buf()
}

/// Directory variant of GetTestedPath: append (1), (2)... when it exists.
pub fn tested_path_dir(path: &Path) -> PathBuf {
    PathBuf::from(crate::filemanager::get_tested_path(
        &path.to_string_lossy(),
    ))
}

/// Whether a process with the given PID still exists.
pub fn pid_exists(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    if cfg!(target_os = "linux") {
        Path::new(&format!("/proc/{}", pid)).exists()
    } else if cfg!(unix) {
        Command::new("kill")
            .args(["-0", &pid.to_string()])
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    } else {
        Command::new("tasklist")
            .args(["/FI", &format!("PID eq {}", pid), "/NH"])
            .output()
            .map(|o| {
                let s = String::from_utf8_lossy(&o.stdout);
                s.contains(&pid.to_string())
            })
            .unwrap_or(false)
    }
}

/// Wait until `pid` exits (the ++ CrowbarLauncher waits for Crowbar to
/// close before replacing files). Returns true when the PID is gone.
pub fn wait_for_pid_exit(pid: u32, timeout: std::time::Duration) -> bool {
    let start = std::time::Instant::now();
    loop {
        if !pid_exists(pid) {
            return true;
        }
        if start.elapsed() >= timeout {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

/// Copy an extracted update tree over the current installation folder
/// (launcher replacement step). Existing files are overwritten; files
/// not present in the update are left untouched.
pub fn apply_extracted_update(source: &Path, target: &Path) -> Result<usize> {
    if !source.is_dir() {
        bail!("extracted update folder not found: {}", source.display());
    }
    let cs = std::fs::canonicalize(source).unwrap_or_else(|_| source.to_path_buf());
    let ct = if target.exists() {
        std::fs::canonicalize(target).unwrap_or_else(|_| target.to_path_buf())
    } else {
        target.to_path_buf()
    };
    if cs == ct {
        bail!("source and target update folders are the same");
    }
    std::fs::create_dir_all(target)?;
    fn copy_tree(src: &Path, dst: &Path, count: &mut usize) -> Result<()> {
        for e in std::fs::read_dir(src)? {
            let e = e?;
            let p = e.path();
            let to = dst.join(e.file_name());
            if p.is_dir() {
                std::fs::create_dir_all(&to)?;
                copy_tree(&p, &to, count)?;
            } else if p.is_file() {
                if let Some(parent) = to.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::copy(&p, &to)?;
                *count += 1;
            }
        }
        Ok(())
    }
    let mut count = 0;
    copy_tree(source, target, &mut count)?;
    Ok(count)
}

/// Spawn the current executable in `update-launcher` mode: it waits for
/// `pid` (this process) to exit, applies `source` over `target`, copies
/// settings and optionally relaunches the new executable.
pub fn spawn_update_launcher(
    source: &Path,
    target: &Path,
    launch_exe: Option<&Path>,
    settings_file: Option<&Path>,
) -> Result<u32> {
    let exe = std::env::current_exe()?;
    let mut cmd = Command::new(&exe);
    cmd.arg("update-launcher")
        .arg("--wait-pid")
        .arg(std::process::id().to_string())
        .arg("--source")
        .arg(source)
        .arg("--target")
        .arg(target);
    if let Some(e) = launch_exe {
        cmd.arg("--launch-exe").arg(e);
    }
    if let Some(s) = settings_file {
        cmd.arg("--settings-file").arg(s);
    }
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    let child = cmd.spawn()?;
    Ok(child.id())
}
