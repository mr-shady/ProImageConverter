use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/app_icon.ico");
    println!("cargo:rerun-if-changed=assets/app.manifest");
    println!("cargo:rerun-if-changed=build.rs");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let ico = manifest_dir.join("assets").join("app_icon.ico");
    let manifest = manifest_dir.join("assets").join("app.manifest");

    if !ico.exists() || !manifest.exists() {
        return;
    }

    let rc_path = out_dir.join("app.rc");
    let rc_content = format!(
        "1 ICON \"{}\"\n1 24 \"{}\"\n",
        ico.to_string_lossy().replace('\\', "/"),
        manifest.to_string_lossy().replace('\\', "/")
    );
    if fs::write(&rc_path, rc_content).is_err() {
        return;
    }

    let res_path = out_dir.join("app.res");
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();

    let compiled = if target_env == "msvc" {
        try_rc("rc", &rc_path, &res_path)
    } else {
        try_windres("llvm-windres", &rc_path, &res_path)
            || try_windres("x86_64-w64-mingw32-windres", &rc_path, &res_path)
            || try_windres("windres", &rc_path, &res_path)
    };

    if compiled && res_path.exists() {
        println!("cargo:rustc-link-arg-bins={}", res_path.display());
    }
}

fn try_windres(tool: &str, rc: &PathBuf, res: &PathBuf) -> bool {
    Command::new(tool)
        .args(["-O", "coff", "-i"])
        .arg(rc)
        .arg("-o")
        .arg(res)
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn try_rc(tool: &str, rc: &PathBuf, res: &PathBuf) -> bool {
    Command::new(tool)
        .arg("/fo")
        .arg(res)
        .arg(rc)
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}
