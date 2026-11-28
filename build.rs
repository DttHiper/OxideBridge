use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=desktop/windows/oxidebridge.rc");
    println!("cargo:rerun-if-changed=desktop/windows/OxideBridge.ico");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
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
        let windres_candidates = ["x86_64-w64-mingw32-windres", "windres"];
        for tool in windres_candidates {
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
            if let Ok(s) = status {
                if s.success() {
                    println!("cargo:rustc-link-arg-bin=OxideBridge={}", res_obj.display());
                    return;
                }
            }
        }
    } else if target_env == "msvc" {
        let res_file = out_dir.join("oxidebridge.res");
        let status = Command::new("rc.exe")
            .arg("/fo")
            .arg(&res_file)
            .arg("/i")
            .arg(&win_dir)
            .arg(&rc_path)
            .status();
        if let Ok(s) = status {
            if s.success() {
                println!("cargo:rustc-link-arg-bin=OxideBridge={}", res_file.display());
            }
        }
    }
}
