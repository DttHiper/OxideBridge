use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=desktop/windows/oxidebridge.rc");
    println!("cargo:rerun-if-changed=desktop/windows/OxideBridge.ico");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let win_dir = manifest_dir.join("desktop").join("windows");
    let rc_path = win_dir.join("oxidebridge.rc");
    let ico_path = win_dir.join("OxideBridge.ico");

    if !rc_path.is_file() || !ico_path.is_file() {
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();

    if target_env == "gnu" {
        let res_obj = out_dir.join("oxidebridge_res.o");
        for tool in ["x86_64-w64-mingw32-windres", "windres"] {
            let status = Command::new(tool)
                .arg("-i")
                .arg(&rc_path)
                .arg("-I")
                .arg(&win_dir)
                .arg("-o")
                .arg(&res_obj)
                .arg("-O")
                .arg("coff")
                .status();
            if status.is_ok_and(|s| s.success()) {
                println!("cargo:rustc-link-arg-bin=OxideBridge={}", res_obj.display());
                return;
            }
        }
    } else if target_env == "msvc" {
        let res_file = out_dir.join("oxidebridge.res");
        let rc_tool = find_msvc_rc().unwrap_or_else(|| PathBuf::from("rc.exe"));
        let status = Command::new(rc_tool)
            .arg("/fo")
            .arg(&res_file)
            .arg("/i")
            .arg(&win_dir)
            .arg(&rc_path)
            .status();
        if status.is_ok_and(|s| s.success()) {
            println!("cargo:rustc-link-arg-bin=OxideBridge={}", res_file.display());
        }
    }
}

fn find_msvc_rc() -> Option<PathBuf> {
    if let Ok(path_var) = env::var("PATH") {
        for dir in env::split_paths(&path_var) {
            let candidate = dir.join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    let kits_bin = PathBuf::from(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(entries) = fs::read_dir(&kits_bin) {
        let mut versions: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|x| x.path()))
            .filter(|p| p.is_dir())
            .collect();
        versions.sort();
        for ver in versions.into_iter().rev() {
            let rc = ver.join("x64").join("rc.exe");
            if rc.is_file() {
                return Some(rc);
            }
        }
    }
    None
}
