#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use oxide_bridge::server;
use std::env;
#[cfg(target_os = "windows")]
use std::fs;
#[cfg(target_os = "windows")]
use std::path::PathBuf;
#[cfg(target_os = "windows")]
use std::process::Command;

fn localized(english: &'static str, turkish: &'static str) -> &'static str {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetUserDefaultUILanguage() -> u16;
        }
        // The low ten bits of a LANGID identify the primary language.
        if unsafe { GetUserDefaultUILanguage() } & 0x03ff == 0x1f {
            return turkish;
        }
    }
    #[cfg(not(windows))]
    let _ = turkish;
    english
}

fn main() {
    let resource_dir = env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()));

    let port = match server::start_embedded_ephemeral(resource_dir) {
        Ok(p) => p,
        Err(e) => {
            let message = localized("Could not start the OxideBridge server.", "OxideBridge sunucusu başlatılamadı.");
            show_error(&format!("{}\n{}", message, e));
            return;
        }
    };

    let url = format!("http://127.0.0.1:{}/", port);

    #[cfg(target_os = "windows")]
    {
        launch_windows_desktop(&url);
    }

    #[cfg(not(target_os = "windows"))]
    {
        println!("OxideBridge Studio listening on {}", url);
        server::open_url(&url);
        loop {
            std::thread::sleep(std::time::Duration::from_secs(3600));
        }
    }
}

#[cfg(target_os = "windows")]
fn find_chromium_browser() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();

    if let Ok(local) = env::var("LOCALAPPDATA") {
        candidates.push(PathBuf::from(&local).join(r"Microsoft\Edge\Application\msedge.exe"));
        candidates.push(PathBuf::from(&local).join(r"Google\Chrome\Application\chrome.exe"));
        candidates.push(PathBuf::from(&local).join(r"BraveSoftware\Brave-Browser\Application\brave.exe"));
    }
    if let Ok(pf86) = env::var("ProgramFiles(x86)") {
        candidates.push(PathBuf::from(&pf86).join(r"Microsoft\Edge\Application\msedge.exe"));
        candidates.push(PathBuf::from(&pf86).join(r"Google\Chrome\Application\chrome.exe"));
        candidates.push(PathBuf::from(&pf86).join(r"BraveSoftware\Brave-Browser\Application\brave.exe"));
    }
    if let Ok(pf) = env::var("ProgramFiles") {
        candidates.push(PathBuf::from(&pf).join(r"Microsoft\Edge\Application\msedge.exe"));
        candidates.push(PathBuf::from(&pf).join(r"Google\Chrome\Application\chrome.exe"));
        candidates.push(PathBuf::from(&pf).join(r"BraveSoftware\Brave-Browser\Application\brave.exe"));
    }

    candidates.into_iter().find(|p| p.is_file())
}

#[cfg(target_os = "windows")]
fn launch_windows_desktop(url: &str) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    if let Some(browser) = find_chromium_browser() {
        let profile_dir = env::var("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|_| env::temp_dir())
            .join("OxideBridge")
            .join("WebProfile");
        let _ = fs::create_dir_all(&profile_dir);

        let mut cmd = Command::new(&browser);
        cmd.arg(format!("--app={}", url))
            .arg(format!("--user-data-dir={}", profile_dir.display()))
            .arg("--window-size=1280,820")
            .arg("--no-first-run")
            .arg("--no-default-browser-check")
            .arg("--disable-extensions")
            .creation_flags(CREATE_NO_WINDOW);

        if let Ok(mut child) = cmd.spawn() {
            let _ = child.wait();
            return;
        }
    }

    // Fallback: open in default browser and keep server alive until user closes the dialog.
    server::open_url(url);
    show_info(&format!(
        "{}\n{}\n\n{}",
        localized("OxideBridge opened in your browser.", "OxideBridge tarayıcınızda açıldı."),
        url,
        localized("Click OK to stop the server and close the app.",
                  "Sunucuyu durdurup uygulamayı kapatmak için Tamam'a tıklayın.")
    ));
}

#[cfg(target_os = "windows")]
fn show_message_box(title: &str, text: &str, flags: u32) {
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(
            hwnd: *mut core::ffi::c_void,
            lp_text: *const u16,
            lp_caption: *const u16,
            u_type: u32,
        ) -> i32;
    }
    let title_w: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
    let text_w: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        MessageBoxW(
            core::ptr::null_mut(),
            text_w.as_ptr(),
            title_w.as_ptr(),
            flags,
        );
    }
}

#[cfg(target_os = "windows")]
fn show_info(msg: &str) {
    show_message_box("OxideBridge", msg, 0x0000_0040); // MB_ICONINFORMATION
}

fn show_error(msg: &str) {
    #[cfg(target_os = "windows")]
    {
        show_message_box(localized("OxideBridge Error", "OxideBridge Hatası"), msg, 0x0000_0010); // MB_ICONERROR
    }
    #[cfg(not(target_os = "windows"))]
    {
        eprintln!("{}", msg);
    }
}
