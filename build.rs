use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/rsnap.ico");
    println!("cargo:rerun-if-changed=assets/rsnap.rc");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let rc_path = manifest_dir.join("assets").join("rsnap.rc");
    let ico_path = manifest_dir.join("assets").join("rsnap.ico");
    if !rc_path.exists() || !ico_path.exists() {
        println!("cargo:warning=assets/rsnap.rc or assets/rsnap.ico missing, skipping icon embed");
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();

    if target_env == "gnu" {
        let obj_path = out_dir.join("rsnap_icon.o");
        let windres_candidates = ["windres", "x86_64-w64-mingw32-windres"];
        for tool in windres_candidates {
            if let Ok(status) = Command::new(tool)
                .arg("-i")
                .arg(&rc_path)
                .arg("-o")
                .arg(&obj_path)
                .arg("-O")
                .arg("coff")
                .current_dir(manifest_dir.join("assets"))
                .status()
            {
                if status.success() && obj_path.exists() {
                    println!("cargo:rustc-link-arg-bin=rsnap={}", obj_path.display());
                    return;
                }
            }
        }
        println!("cargo:warning=windres not found; executable icon will not be embedded");
    } else if target_env == "msvc" {
        let res_path = out_dir.join("rsnap_icon.res");
        let status = Command::new("rc.exe")
            .arg("/nologo")
            .arg(format!("/fo{}", res_path.display()))
            .arg(&rc_path)
            .current_dir(manifest_dir.join("assets"))
            .status();
        if let Ok(s) = status {
            if s.success() && res_path.exists() {
                println!("cargo:rustc-link-arg-bin=rsnap={}", res_path.display());
                return;
            }
        }
        println!("cargo:warning=rc.exe not found; executable icon will not be embedded");
    }
}
