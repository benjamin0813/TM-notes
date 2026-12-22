use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=assets/TM-Notes.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows")
        || env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc")
    {
        return Ok(());
    }
    let kits = PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap_or_default())
        .join("Windows Kits/10/bin");
    let mut candidates: Vec<_> = fs::read_dir(&kits)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path().join("x64/rc.exe"))
        .filter(|path| path.is_file())
        .collect();
    candidates.sort();
    let Some(rc) = candidates.last() else {
        println!("cargo:warning=No se encontró el compilador de recursos de Windows");
        return Ok(());
    };
    let out = PathBuf::from(env::var("OUT_DIR")?);
    let icon = Path::new("assets/TM-Notes.ico").canonicalize()?;
    let icon = icon
        .to_string_lossy()
        .trim_start_matches(r"\\?\")
        .replace('\\', "\\\\");
    let version = env::var("CARGO_PKG_VERSION")?;
    let major = env::var("CARGO_PKG_VERSION_MAJOR")?;
    let minor = env::var("CARGO_PKG_VERSION_MINOR")?;
    let patch = env::var("CARGO_PKG_VERSION_PATCH")?;
    let resource = format!(
        r#"
1 ICON "{icon}"
1 VERSIONINFO
FILEVERSION {major},{minor},{patch},0
PRODUCTVERSION {major},{minor},{patch},0
FILEOS 0x40004
FILETYPE 0x1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "CompanyName", "T&M\0"
      VALUE "FileDescription", "T&M Notes\0"
      VALUE "FileVersion", "{version}\0"
      VALUE "InternalName", "tm-notes\0"
      VALUE "OriginalFilename", "tm-notes.exe\0"
      VALUE "ProductName", "T&M Notes\0"
      VALUE "ProductVersion", "{version}\0"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#
    );
    let script = out.join("tm-notes.rc");
    let res = out.join("tm-notes.res");
    fs::write(&script, resource)?;
    let status = Command::new(rc)
        .arg(format!("/fo{}", res.display()))
        .arg(&script)
        .status()?;
    if !status.success() {
        return Err("No se pudieron compilar los recursos de Windows".into());
    }
    println!("cargo:rustc-link-arg-bin=tm-notes={}", res.display());
    Ok(())
}
