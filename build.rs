use std::{env, fs, path::{Path, PathBuf}, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/TM-Notes.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows")
        || env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") { return; }
    let kits = PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap_or_default()).join("Windows Kits/10/bin");
    let mut candidates: Vec<_> = fs::read_dir(&kits).into_iter().flatten().flatten()
        .map(|e| e.path().join("x64/rc.exe")).filter(|p| p.is_file()).collect();
    candidates.sort();
    let Some(rc) = candidates.last() else {
        println!("cargo:warning=Windows resource compiler not found; executable icon was not embedded");
        return;
    };
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let icon = Path::new("assets/TM-Notes.ico").canonicalize().unwrap();
    let script = out.join("tm-notes.rc");
    let res = out.join("tm-notes.res");
    let icon = icon.to_string_lossy().trim_start_matches(r"\\?\").replace('\\', "\\\\");
    fs::write(&script, format!("1 ICON \"{icon}\"\n")).unwrap();
    let status = Command::new(rc).arg(format!("/fo{}", res.display())).arg(&script).status().expect("Could not run rc.exe");
    assert!(status.success(), "Could not compile application icon");
    println!("cargo:rustc-link-arg-bin=tm-notes={}", res.display());
}
