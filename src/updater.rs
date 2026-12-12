use crate::json::parse_json;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const GITHUB_LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/DttHiper/OxideBridge/releases/latest";
pub const GITHUB_RELEASES_PAGE: &str = "https://github.com/DttHiper/OxideBridge/releases";
pub const ALLOWED_DOWNLOAD_PREFIX: &str =
    "https://github.com/DttHiper/OxideBridge/releases/download/";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub current: String,
    pub latest: String,
    pub update_available: bool,
    pub name: String,
    pub notes: String,
    pub published_at: String,
    pub url: String,
    pub asset_name: Option<String>,
    pub download_url: Option<String>,
    pub asset_size: u64,
    pub can_direct_install: bool,
    pub install_mode: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckError {
    pub offline: bool,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateStatusSnapshot {
    pub state: String,
    pub progress: u8,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub version: String,
    pub message: String,
    pub error: Option<String>,
    pub installer_path: Option<String>,
}

#[derive(Debug, Clone)]
struct InstallState {
    state: String,
    progress: u8,
    downloaded_bytes: u64,
    total_bytes: u64,
    download_path: Option<PathBuf>,
    version: String,
    message: String,
    error: Option<String>,
    installer_path: Option<String>,
}

impl Default for InstallState {
    fn default() -> Self {
        Self {
            state: "idle".to_string(),
            progress: 0,
            downloaded_bytes: 0,
            total_bytes: 0,
            download_path: None,
            version: String::new(),
            message: String::new(),
            error: None,
            installer_path: None,
        }
    }
}

static INSTALL_STATE: OnceLock<Mutex<InstallState>> = OnceLock::new();

fn state_mutex() -> &'static Mutex<InstallState> {
    INSTALL_STATE.get_or_init(|| Mutex::new(InstallState::default()))
}

fn update_state<F: FnOnce(&mut InstallState)>(f: F) {
    if let Ok(mut guard) = state_mutex().lock() {
        f(&mut guard);
    }
}

/// Compares semantic versions `current` and `latest`, returning `true` when `latest > current`.
pub fn is_newer_semver(current: &str, latest: &str) -> bool {
    let parse = |s: &str| -> Option<(u64, u64, u64)> {
        let trimmed = s.trim().trim_start_matches('v').trim_start_matches('V');
        let core = trimmed.split('-').next().unwrap_or(trimmed);
        let mut parts = core.split('.');
        let maj = parts.next()?.parse::<u64>().ok()?;
        let min = parts.next().unwrap_or("0").parse::<u64>().ok()?;
        let pat = parts.next().unwrap_or("0").parse::<u64>().ok()?;
        Some((maj, min, pat))
    };
    match (parse(current), parse(latest)) {
        (Some(c), Some(l)) => l > c,
        _ => false,
    }
}

pub fn validate_download_url(url: &str) -> bool {
    if !url.starts_with(ALLOWED_DOWNLOAD_PREFIX) || url.len() > 1024 {
        return false;
    }
    if url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return false;
    }
    let forbidden = ['\'', '"', '`', '$', ';', '|', '&', '<', '>', '\\'];
    !url.chars().any(|c| forbidden.contains(&c))
}

pub fn validate_asset_name(name: &str) -> bool {
    if name.is_empty() || name.len() > 128 || name.starts_with('.') || name.contains("..") {
        return false;
    }
    name.chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

pub fn shell_single_quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('\'');
    for ch in s.chars() {
        if ch == '\'' {
            out.push_str("'\\''");
        } else {
            out.push(ch);
        }
    }
    out.push('\'');
    out
}

pub fn ps_single_quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('\'');
    for ch in s.chars() {
        if ch == '\'' {
            out.push_str("''");
        } else {
            out.push(ch);
        }
    }
    out.push('\'');
    out
}

pub fn current_platform() -> &'static str {
    if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "linux") {
        "linux"
    } else {
        "other"
    }
}

/// Returns the `.app` bundle directory if the current executable is running inside a macOS `.app` bundle.
pub fn current_macos_app_bundle() -> Option<PathBuf> {
    let exe = env::current_exe().ok()?;
    let macos_dir = exe.parent()?;
    if macos_dir.file_name().and_then(|s| s.to_str()) != Some("MacOS") {
        return None;
    }
    let contents_dir = macos_dir.parent()?;
    if contents_dir.file_name().and_then(|s| s.to_str()) != Some("Contents") {
        return None;
    }
    let app_dir = contents_dir.parent()?;
    let name = app_dir.file_name().and_then(|s| s.to_str())?;
    if name.ends_with(".app") && app_dir.is_dir() {
        Some(app_dir.to_path_buf())
    } else {
        None
    }
}

pub fn detect_install_mode(platform: &str, has_asset: bool, in_macos_bundle: bool) -> &'static str {
    if !has_asset {
        return "open_release_page";
    }
    match platform {
        "macos" => {
            if in_macos_bundle {
                "replace_app"
            } else {
                "open_installer"
            }
        }
        "windows" => "replace_app",
        _ => "open_release_page",
    }
}

pub fn parse_release_info(
    raw_json: &str,
    current_version: &str,
    platform: &str,
    in_macos_bundle: bool,
) -> Result<ReleaseInfo, String> {
    let json = parse_json(raw_json)?;
    let latest = json
        .get_str("tag_name")
        .unwrap_or(current_version)
        .to_string();
    let name = json
        .get_str("name")
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(&latest)
        .to_string();
    let notes = json.get_str("body").unwrap_or("").to_string();
    let published_at = json.get_str("published_at").unwrap_or("").to_string();
    let url = json
        .get_str("html_url")
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(GITHUB_RELEASES_PAGE)
        .to_string();
    let update_available = is_newer_semver(current_version, &latest);

    let mut chosen: Option<(String, String, u64, u8)> = None;
    if let Some(assets) = json.get_array("assets") {
        for item in assets {
            let Some(aname) = item.get_str("name") else {
                continue;
            };
            let Some(durl) = item.get_str("browser_download_url") else {
                continue;
            };
            if !validate_asset_name(aname) || !validate_download_url(durl) {
                continue;
            }
            let lower = aname.to_ascii_lowercase();
            let priority = match platform {
                "macos" => {
                    if lower == "oxidebridge.dmg" {
                        Some(2)
                    } else if lower.ends_with(".dmg") {
                        Some(1)
                    } else {
                        None
                    }
                }
                "windows" => {
                    if lower == "oxidebridge-windows-x64.zip" {
                        Some(3)
                    } else if lower.ends_with(".zip") && lower.contains("win") {
                        Some(2)
                    } else if lower.ends_with(".zip") {
                        Some(1)
                    } else {
                        None
                    }
                }
                _ => None,
            };
            let Some(prio) = priority else {
                continue;
            };
            let size = item
                .get_number("size")
                .map(|n| if n.is_finite() && n > 0.0 { n as u64 } else { 0 })
                .unwrap_or(0);
            if chosen.as_ref().map_or(true, |c| prio > c.3) {
                chosen = Some((aname.to_string(), durl.to_string(), size, prio));
            }
        }
    }

    let (asset_name, download_url, asset_size) = match chosen {
        Some((n, u, sz, _)) => (Some(n), Some(u), sz),
        None => (None, None, 0),
    };
    let has_asset = download_url.is_some();
    let install_mode = detect_install_mode(platform, has_asset, in_macos_bundle).to_string();
    let can_direct_install = has_asset && matches!(platform, "macos" | "windows");

    Ok(ReleaseInfo {
        current: current_version.to_string(),
        latest,
        update_available,
        name,
        notes,
        published_at,
        url,
        asset_name,
        download_url,
        asset_size,
        can_direct_install,
        install_mode,
    })
}

fn looks_like_offline_stderr(stderr: &str) -> bool {
    let lower = stderr.to_ascii_lowercase();
    lower.contains("could not resolve")
        || lower.contains("failed to connect")
        || lower.contains("connection timed out")
        || lower.contains("timed out")
        || lower.contains("network is unreachable")
        || lower.contains("name resolution")
        || lower.contains("unable to connect")
        || lower.contains("no such host")
        || lower.contains("remote name could not be resolved")
}

fn fetch_latest_release_json() -> Result<String, CheckError> {
    #[cfg(not(windows))]
    {
        let out = Command::new("curl")
            .args([
                "-fsSL",
                "--connect-timeout",
                "3",
                "--max-time",
                "6",
                "-H",
                "Accept: application/vnd.github+json",
                "-H",
                "User-Agent: OxideBridge-App",
                GITHUB_LATEST_RELEASE_API,
            ])
            .output()
            .map_err(|e| CheckError {
                offline: true,
                message: format!("curl failed: {}", e),
            })?;
        if !out.status.success() {
            let code = out.status.code().unwrap_or(-1);
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            let offline = matches!(code, 6 | 7 | 28 | 35 | 52 | 56)
                || looks_like_offline_stderr(&stderr);
            return Err(CheckError {
                offline,
                message: if stderr.is_empty() {
                    format!("Update check failed (exit {})", code)
                } else {
                    format!("Update check failed: {}", stderr)
                },
            });
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let ps_cmd = format!(
            "$ProgressPreference='SilentlyContinue'; \
             [System.Net.ServicePointManager]::SecurityProtocol = [System.Net.SecurityProtocolType]::Tls12; \
             (Invoke-WebRequest -UseBasicParsing -TimeoutSec 6 -Headers @{{'Accept'='application/vnd.github+json';'User-Agent'='OxideBridge-App'}} -Uri '{}').Content",
            GITHUB_LATEST_RELEASE_API
        );
        let out = Command::new("powershell")
            .creation_flags(CREATE_NO_WINDOW)
            .args(["-NoProfile", "-Command", &ps_cmd])
            .output()
            .map_err(|e| CheckError {
                offline: true,
                message: format!("powershell failed: {}", e),
            })?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            return Err(CheckError {
                offline: looks_like_offline_stderr(&stderr) || stderr.is_empty(),
                message: if stderr.is_empty() {
                    "Update check failed".to_string()
                } else {
                    format!("Update check failed: {}", stderr)
                },
            });
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }
}

pub fn check_latest_release(current_version: &str) -> Result<ReleaseInfo, CheckError> {
    let raw = fetch_latest_release_json()?;
    parse_release_info(
        &raw,
        current_version,
        current_platform(),
        current_macos_app_bundle().is_some(),
    )
    .map_err(|e| CheckError {
        offline: false,
        message: format!("Invalid GitHub response: {}", e),
    })
}

pub fn get_install_status() -> UpdateStatusSnapshot {
    let Ok(mut guard) = state_mutex().lock() else {
        return UpdateStatusSnapshot {
            state: "idle".to_string(),
            progress: 0,
            downloaded_bytes: 0,
            total_bytes: 0,
            version: String::new(),
            message: String::new(),
            error: None,
            installer_path: None,
        };
    };

    if guard.state == "downloading" {
        if let Some(ref path) = guard.download_path {
            if let Ok(meta) = fs::metadata(path) {
                let dl = meta.len();
                guard.downloaded_bytes = dl;
                if guard.total_bytes > 0 {
                    let pct = ((dl.saturating_mul(100)) / guard.total_bytes).min(99);
                    guard.progress = pct as u8;
                }
            }
        }
    }

    UpdateStatusSnapshot {
        state: guard.state.clone(),
        progress: guard.progress,
        downloaded_bytes: guard.downloaded_bytes,
        total_bytes: guard.total_bytes,
        version: guard.version.clone(),
        message: guard.message.clone(),
        error: guard.error.clone(),
        installer_path: guard.installer_path.clone(),
    }
}

pub fn start_direct_install(
    download_url: String,
    asset_name: String,
    version: String,
    expected_size: u64,
) -> Result<UpdateStatusSnapshot, String> {
    if !validate_download_url(&download_url) {
        return Err("Untrusted or invalid download URL".to_string());
    }
    if !validate_asset_name(&asset_name) {
        return Err("Invalid release asset filename".to_string());
    }

    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let tmp_dir = env::temp_dir().join(format!("oxidebridge_update_{}_{}", std::process::id(), now_ms));
    fs::create_dir_all(&tmp_dir)
        .map_err(|e| format!("Failed to create temporary update directory: {}", e))?;
    let dest_path = tmp_dir.join(&asset_name);

    {
        let mut guard = state_mutex()
            .lock()
            .map_err(|_| "Failed to lock updater state".to_string())?;
        if matches!(
            guard.state.as_str(),
            "downloading" | "extracting" | "installing" | "restarting"
        ) {
            return Err("An update installation is already in progress".to_string());
        }
        guard.state = "downloading".to_string();
        guard.progress = 0;
        guard.downloaded_bytes = 0;
        guard.total_bytes = expected_size;
        guard.download_path = Some(dest_path.clone());
        guard.version = version.clone();
        guard.message = format!("Downloading {}", asset_name);
        guard.error = None;
        guard.installer_path = None;
    }

    let snap = get_install_status();
    thread::spawn(move || {
        run_install_worker(&download_url, &asset_name, &tmp_dir, &dest_path, &version);
    });
    Ok(snap)
}

fn fail_install(msg: String) {
    update_state(|s| {
        s.state = "error".to_string();
        s.error = Some(msg.clone());
        s.message = msg;
    });
}

fn download_file(url: &str, dest: &Path) -> Result<(), String> {
    #[cfg(not(windows))]
    {
        let out = Command::new("curl")
            .args([
                "-fSL",
                "--connect-timeout",
                "10",
                "--max-time",
                "300",
                "-o",
            ])
            .arg(dest)
            .arg(url)
            .output()
            .map_err(|e| format!("Failed to run curl: {}", e))?;
        if !out.status.success() {
            return Err(format!(
                "Download failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let curl_res = Command::new("curl.exe")
            .creation_flags(CREATE_NO_WINDOW)
            .args([
                "-fSL",
                "--connect-timeout",
                "10",
                "--max-time",
                "300",
                "-o",
            ])
            .arg(dest)
            .arg(url)
            .output();
        match curl_res {
            Ok(out) if out.status.success() => {}
            _ => {
                let ps_cmd = format!(
                    "$ProgressPreference='SilentlyContinue'; \
                     [System.Net.ServicePointManager]::SecurityProtocol = [System.Net.SecurityProtocolType]::Tls12; \
                     (New-Object System.Net.WebClient).DownloadFile({}, {})",
                    ps_single_quote(url),
                    ps_single_quote(&dest.to_string_lossy())
                );
                let out = Command::new("powershell")
                    .creation_flags(CREATE_NO_WINDOW)
                    .args(["-NoProfile", "-Command", &ps_cmd])
                    .output()
                    .map_err(|e| format!("Failed to run powershell downloader: {}", e))?;
                if !out.status.success() {
                    return Err(format!(
                        "Download failed: {}",
                        String::from_utf8_lossy(&out.stderr).trim()
                    ));
                }
            }
        }
    }

    let meta = fs::metadata(dest).map_err(|_| "Downloaded file is missing".to_string())?;
    if meta.len() <= 1024 {
        return Err("Downloaded update package is invalid or empty".to_string());
    }
    Ok(())
}

fn dir_is_writable(dir: &Path) -> bool {
    let probe = dir.join(format!(".oxide_write_probe_{}", std::process::id()));
    match fs::write(&probe, b"ok") {
        Ok(_) => {
            let _ = fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

fn run_install_worker(
    download_url: &str,
    _asset_name: &str,
    tmp_dir: &Path,
    dest_path: &Path,
    _version: &str,
) {
    if let Err(e) = download_file(download_url, dest_path) {
        fail_install(e);
        return;
    }

    #[cfg(target_os = "macos")]
    {
        install_macos(tmp_dir, dest_path);
    }
    #[cfg(target_os = "windows")]
    {
        install_windows(tmp_dir, dest_path);
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        let _ = tmp_dir;
        fail_install("Direct update installation is only supported on macOS and Windows.".to_string());
    }
}

#[cfg(target_os = "macos")]
fn find_app_in_mount(mnt: &Path) -> Option<PathBuf> {
    let preferred = mnt.join("OxideBridge.app");
    if preferred.is_dir() {
        return Some(preferred);
    }
    let rd = fs::read_dir(mnt).ok()?;
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_dir()
            && p.file_name()
                .and_then(|s| s.to_str())
                .is_some_and(|n| n.ends_with(".app"))
        {
            return Some(p);
        }
    }
    None
}

#[cfg(target_os = "macos")]
fn detach_dmg(mnt: &Path) {
    let ok = Command::new("hdiutil")
        .arg("detach")
        .arg(mnt)
        .arg("-quiet")
        .status()
        .is_ok_and(|s| s.success());
    if !ok {
        let _ = Command::new("hdiutil")
            .arg("detach")
            .arg(mnt)
            .arg("-force")
            .arg("-quiet")
            .status();
    }
}

#[cfg(target_os = "macos")]
fn install_macos(tmp_dir: &Path, dmg_path: &Path) {
    let Some(target_app) = current_macos_app_bundle() else {
        let _ = Command::new("open").arg(dmg_path).spawn();
        update_state(|s| {
            s.state = "opened_installer".to_string();
            s.progress = 100;
            s.installer_path = Some(dmg_path.to_string_lossy().into_owned());
            s.message = "Opened DMG installer".to_string();
        });
        return;
    };

    update_state(|s| {
        s.state = "extracting".to_string();
        s.progress = 92;
        s.message = "Extracting macOS application bundle...".to_string();
    });

    let mnt = tmp_dir.join("mnt");
    if let Err(e) = fs::create_dir_all(&mnt) {
        fail_install(format!("Failed to create mount directory: {}", e));
        return;
    }

    let attach_out = Command::new("hdiutil")
        .args(["attach", "-nobrowse", "-readonly", "-quiet", "-mountpoint"])
        .arg(&mnt)
        .arg(dmg_path)
        .output();
    match attach_out {
        Ok(o) if o.status.success() => {}
        Ok(o) => {
            fail_install(format!(
                "Failed to mount DMG: {}",
                String::from_utf8_lossy(&o.stderr).trim()
            ));
            return;
        }
        Err(e) => {
            fail_install(format!("Failed to run hdiutil: {}", e));
            return;
        }
    }

    let staged_app = tmp_dir.join("OxideBridge.app");
    let copy_res = match find_app_in_mount(&mnt) {
        Some(src_app) => Command::new("ditto")
            .arg(&src_app)
            .arg(&staged_app)
            .output()
            .map_err(|e| format!("Failed to run ditto: {}", e))
            .and_then(|o| {
                if o.status.success() {
                    Ok(())
                } else {
                    Err(format!(
                        "Failed to copy app bundle: {}",
                        String::from_utf8_lossy(&o.stderr).trim()
                    ))
                }
            }),
        None => Err("Could not find OxideBridge.app inside downloaded DMG".to_string()),
    };

    detach_dmg(&mnt);

    if let Err(e) = copy_res {
        fail_install(e);
        return;
    }

    let _ = Command::new("xattr").args(["-cr"]).arg(&staged_app).status();

    let parent_dir = target_app.parent().unwrap_or(Path::new("/Applications"));
    if !dir_is_writable(parent_dir) {
        let _ = Command::new("open").arg(dmg_path).spawn();
        update_state(|s| {
            s.state = "opened_installer".to_string();
            s.progress = 100;
            s.installer_path = Some(dmg_path.to_string_lossy().into_owned());
            s.message = "Opened DMG installer (target folder requires admin permissions)".to_string();
        });
        return;
    }

    update_state(|s| {
        s.state = "installing".to_string();
        s.progress = 96;
        s.message = "Installing update and restarting...".to_string();
    });

    let backup_app = tmp_dir.join("OxideBridge.app.bak");
    let pid = std::process::id();
    let script_path = tmp_dir.join("apply_update.sh");
    let script = format!(
        "#!/bin/sh\n\
         PID={pid}\n\
         TARGET={target}\n\
         STAGED={staged}\n\
         BACKUP={backup}\n\
         TMPDIR={tmpdir}\n\
         i=0\n\
         while kill -0 \"$PID\" 2>/dev/null && [ $i -lt 50 ]; do\n\
           sleep 0.2\n\
           i=$((i + 1))\n\
         done\n\
         rm -rf \"$BACKUP\"\n\
         if [ -e \"$TARGET\" ]; then\n\
           mv \"$TARGET\" \"$BACKUP\" || exit 1\n\
         fi\n\
         if ! mv \"$STAGED\" \"$TARGET\"; then\n\
           [ -e \"$BACKUP\" ] && mv \"$BACKUP\" \"$TARGET\"\n\
           exit 1\n\
         fi\n\
         rm -rf \"$BACKUP\"\n\
         xattr -cr \"$TARGET\" >/dev/null 2>&1 || true\n\
         open -n \"$TARGET\" || open \"$TARGET\"\n\
         rm -rf \"$TMPDIR\"\n",
        pid = pid,
        target = shell_single_quote(&target_app.to_string_lossy()),
        staged = shell_single_quote(&staged_app.to_string_lossy()),
        backup = shell_single_quote(&backup_app.to_string_lossy()),
        tmpdir = shell_single_quote(&tmp_dir.to_string_lossy()),
    );

    if let Err(e) = fs::write(&script_path, script) {
        fail_install(format!("Failed to write update script: {}", e));
        return;
    }

    if let Err(e) = Command::new("/bin/sh")
        .arg(&script_path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        fail_install(format!("Failed to launch update helper: {}", e));
        return;
    }

    update_state(|s| {
        s.state = "restarting".to_string();
        s.progress = 100;
        s.message = "Restarting OxideBridge...".to_string();
    });

    thread::sleep(Duration::from_millis(1200));
    std::process::exit(0);
}

#[cfg(target_os = "windows")]
fn find_windows_payload_dir(extracted: &Path) -> Option<PathBuf> {
    if extracted.join("OxideBridge.exe").is_file() {
        return Some(extracted.to_path_buf());
    }
    let rd = fs::read_dir(extracted).ok()?;
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_dir() && p.join("OxideBridge.exe").is_file() {
            return Some(p);
        }
    }
    None
}

#[cfg(target_os = "windows")]
fn install_windows(tmp_dir: &Path, zip_path: &Path) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    update_state(|s| {
        s.state = "extracting".to_string();
        s.progress = 92;
        s.message = "Extracting Windows update archive...".to_string();
    });

    let extracted = tmp_dir.join("extracted");
    let expand_cmd = format!(
        "$ProgressPreference='SilentlyContinue'; Expand-Archive -LiteralPath {} -DestinationPath {} -Force",
        ps_single_quote(&zip_path.to_string_lossy()),
        ps_single_quote(&extracted.to_string_lossy())
    );
    let expand_out = Command::new("powershell")
        .creation_flags(CREATE_NO_WINDOW)
        .args(["-NoProfile", "-Command", &expand_cmd])
        .output();
    match expand_out {
        Ok(o) if o.status.success() => {}
        Ok(o) => {
            fail_install(format!(
                "Failed to extract update ZIP: {}",
                String::from_utf8_lossy(&o.stderr).trim()
            ));
            return;
        }
        Err(e) => {
            fail_install(format!("Failed to run Expand-Archive: {}", e));
            return;
        }
    }

    let Some(payload_dir) = find_windows_payload_dir(&extracted) else {
        fail_install("Could not find OxideBridge.exe inside downloaded ZIP".to_string());
        return;
    };

    let Ok(exe_path) = env::current_exe() else {
        let _ = Command::new("explorer.exe").arg(&payload_dir).spawn();
        update_state(|s| {
            s.state = "opened_installer".to_string();
            s.progress = 100;
            s.installer_path = Some(payload_dir.to_string_lossy().into_owned());
            s.message = "Opened extracted update folder".to_string();
        });
        return;
    };
    let install_dir = exe_path.parent().unwrap_or(Path::new("."));
    let exe_name = exe_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("OxideBridge.exe");
    let relaunch_exe = if exe_name.eq_ignore_ascii_case("OxideBridge.exe") {
        install_dir.join("OxideBridge.exe")
    } else {
        install_dir.join(exe_name)
    };

    if !dir_is_writable(install_dir) {
        let _ = Command::new("explorer.exe").arg(&payload_dir).spawn();
        update_state(|s| {
            s.state = "opened_installer".to_string();
            s.progress = 100;
            s.installer_path = Some(payload_dir.to_string_lossy().into_owned());
            s.message = "Opened extracted update folder (install directory is read-only)".to_string();
        });
        return;
    }

    update_state(|s| {
        s.state = "installing".to_string();
        s.progress = 96;
        s.message = "Installing update and restarting...".to_string();
    });

    let script_path = tmp_dir.join("apply_update.ps1");
    let script = format!(
        "$ErrorActionPreference = 'Stop'\n\
         $pidToWait = {pid}\n\
         $src = {src}\n\
         $dst = {dst}\n\
         $relaunch = {relaunch}\n\
         $tmpDir = {tmpdir}\n\
         for ($i = 0; $i -lt 75; $i++) {{\n\
           if (-not (Get-Process -Id $pidToWait -ErrorAction SilentlyContinue)) {{ break }}\n\
           Start-Sleep -Milliseconds 200\n\
         }}\n\
         Copy-Item -Path (Join-Path $src '*') -Destination $dst -Recurse -Force\n\
         if (Test-Path $relaunch) {{\n\
           Start-Process -FilePath $relaunch -WorkingDirectory $dst\n\
         }}\n\
         Remove-Item -Path $tmpDir -Recurse -Force -ErrorAction SilentlyContinue\n",
        pid = std::process::id(),
        src = ps_single_quote(&payload_dir.to_string_lossy()),
        dst = ps_single_quote(&install_dir.to_string_lossy()),
        relaunch = ps_single_quote(&relaunch_exe.to_string_lossy()),
        tmpdir = ps_single_quote(&tmp_dir.to_string_lossy()),
    );

    if let Err(e) = fs::write(&script_path, script) {
        fail_install(format!("Failed to write update script: {}", e));
        return;
    }

    if let Err(e) = Command::new("powershell.exe")
        .creation_flags(CREATE_NO_WINDOW)
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-WindowStyle",
            "Hidden",
            "-File",
        ])
        .arg(&script_path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        fail_install(format!("Failed to launch update helper: {}", e));
        return;
    }

    update_state(|s| {
        s.state = "restarting".to_string();
        s.progress = 100;
        s.message = "Restarting OxideBridge...".to_string();
    });

    thread::sleep(Duration::from_millis(1200));
    std::process::exit(0);
}
