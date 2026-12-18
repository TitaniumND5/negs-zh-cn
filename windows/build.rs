//! Embeds the manifest (common controls 6, per-monitor DPI v2), the icon and
//! the version resource. Without the Windows SDK's rc.exe the manifest is
//! embedded by the linker and the icon is left out.

use std::path::{Path, PathBuf};

mod i18n_build;
mod i18n_pattern;

/// The newest SDK's rc.exe for the build machine (arm64 on Windows on Arm),
/// else its x64 one, which Windows on Arm runs emulated. Its .res output is
/// the same for either target.
fn rc_exe() -> Option<PathBuf> {
    let host = if cfg!(target_arch = "aarch64") { "arm64" } else { "x64" };
    let in_sdk_bin = |version: &Path| {
        [host, "x64"].into_iter().map(|arch| version.join(arch).join("rc.exe")).find(|rc| rc.is_file())
    };
    if let Some(rc) = std::env::var_os("NEGS_RC").map(PathBuf::from) {
        assert!(rc.is_absolute() && rc.is_file(), "NEGS_RC must point to an existing rc.exe by absolute path");
        return Some(rc);
    }
    if let Some(rc) = std::env::var_os("WindowsSdkVerBinPath").and_then(|dir| in_sdk_bin(Path::new(&dir))) {
        return Some(rc);
    }
    if let Some(rc) = std::env::var_os("PATH").and_then(|path| {
        std::env::split_paths(&path).filter(|dir| dir.is_absolute()).map(|dir| dir.join("rc.exe")).find(|rc| rc.is_file())
    }) {
        return Some(rc);
    }
    let find_latest = |kits: &Path| {
        let mut versions: Vec<PathBuf> = std::fs::read_dir(kits).ok()?.flatten().map(|e| e.path()).collect();
        versions.sort_by_key(|path| path.file_name().and_then(|name| name.to_str()).map(|name| {
            name.split('.').map(|part| part.parse::<u32>()).collect::<Result<Vec<_>, _>>().ok()
        }).flatten());
        versions.iter().rev().find_map(|version| in_sdk_bin(version))
    };
    std::env::var_os("WindowsSdkDir")
        .and_then(|dir| find_latest(&Path::new(&dir).join("bin")))
        .or_else(|| find_latest(Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin")))
}

fn main() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let manifest = dir.join("negs.manifest");
    let png = dir.join("../assets/negs-icon.png");
    println!("cargo:rerun-if-changed={}", manifest.display());
    println!("cargo:rerun-if-changed={}", png.display());
    println!("cargo:rerun-if-changed=build.rs");
    for var in ["NEGS_APPCAST_URL", "NEGS_ED_PUBLIC_KEY", "NEGS_ALLOW_IN_PLACE_UPDATES", "NEGS_ZH_CN_EDITION", "NEGS_RC", "WindowsSdkVerBinPath", "WindowsSdkDir", "PATH"] {
        println!("cargo:rerun-if-env-changed={var}");
    }
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    i18n_build::compile(&dir, &out);
    let Some(rc) = rc_exe() else {
        println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg-bins=/MANIFESTINPUT:{}", manifest.display());
        return;
    };
    // A multi-size icon from the app's PNG.
    let icon = out.join("negs.ico");
    let source = image::open(&png).expect("assets/negs-icon.png");
    let mut frames = vec![];
    for size in [16, 20, 24, 32, 40, 48, 64, 256] {
        let resized = source.resize_exact(size, size, image::imageops::FilterType::Lanczos3).to_rgba8();
        frames.push(image::codecs::ico::IcoFrame::as_png(resized.as_raw(), size, size, image::ExtendedColorType::Rgba8).unwrap());
    }
    image::codecs::ico::IcoEncoder::new(std::fs::File::create(&icon).unwrap()).encode_images(&frames).unwrap();
    let version = env!("CARGO_PKG_VERSION");
    let numbers = version.replace('.', ",") + ",0";
    std::fs::copy(manifest, out.join("negs.manifest")).expect("copy manifest to resource build directory");
    let script = out.join("negs.rc");
    std::fs::write(
        &script,
        format!(
            r#"1 ICON "negs.ico"
1 24 "negs.manifest"
1 VERSIONINFO
FILEVERSION {numbers}
PRODUCTVERSION {numbers}
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904b0"
    BEGIN
      VALUE "CompanyName", "Negs"
      VALUE "FileDescription", "Negs"
      VALUE "FileVersion", "{version}"
      VALUE "InternalName", "Negs"
      VALUE "LegalCopyright", "GPL-3.0"
      VALUE "OriginalFilename", "Negs.exe"
      VALUE "ProductName", "Negs"
      VALUE "ProductVersion", "{version}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#,
        ),
    )
    .unwrap();
    let res = out.join("negs.res");
    let status = std::process::Command::new(rc)
        .current_dir(&out)
        .args(["/nologo", "/fo", "negs.res", "negs.rc"])
        .status()
        .expect("rc.exe");
    assert!(status.success(), "rc.exe failed");
    println!("cargo:rustc-link-arg-bins={}", res.display());
    println!("cargo:rustc-link-arg-bins=/MANIFEST:NO");
}
