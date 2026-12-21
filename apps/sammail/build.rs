//! Windows only: embed the app icon, version info (VERSIONINFO) and the application manifest
//! (per-monitor DPI awareness: `src/windows_manifest.rs`) into `sammail.exe`, so it
//! shows in Explorer, the taskbar, the Start menu and Alt-Tab.
//!
//! On every other target this does nothing. A missing resource compiler is a warning, so a
//! cross-compile from macOS or Linux still links, unless `SAMMAIL_REQUIRE_WINRES=1` turns it
//! into an error (release builds: packaging/windows/package.ps1).

#[path = "src/windows_manifest.rs"]
mod windows_manifest;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/windows_manifest.rs");
    println!("cargo:rerun-if-changed=../../assets/app-icon/sammail.ico");
    println!("cargo:rerun-if-env-changed=SAMMAIL_REQUIRE_WINRES");
    println!("cargo:rerun-if-env-changed=SAMMAIL_BUILD_SHA");
    println!("cargo:rerun-if-env-changed=SAMMAIL_BUILD_DATE");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    println!("cargo:rerun-if-env-changed=EMAIL_DPI_ICONS");
    let (ico, png) = if std::env::var_os("EMAIL_DPI_ICONS").is_some() {
        ("../../target/email-icons/email.ico", "../../target/email-icons/email.png")
    } else {
        ("../../assets/app-icon/sammail.ico", "../../assets/app-icon/email.png")
    };
    println!("cargo:rerun-if-changed={ico}");
    println!("cargo:rerun-if-changed={png}");
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo OUT_DIR"));
    std::fs::copy(png, out.join("window-icon.png")).expect("copy Windows icon");
    res.set_icon(ico)
        .set_manifest(windows_manifest::WINDOWS_MANIFEST)
        .set("ProductName", "E-mail")
        .set("FileDescription", "E-mail")
        .set("CompanyName", "Zinadin Zidan")
        .set("LegalCopyright", "Copyright (c) the MailCraft authors. MIT OR Apache-2.0.")
        .set("OriginalFilename", "E-mail.exe")
        .set("InternalName", "E-mail");
    if let Err(e) = res.compile() {
        if std::env::var_os("SAMMAIL_REQUIRE_WINRES").is_some() {
            eprintln!("embedding Windows resources failed: {e}");
            std::process::exit(1);
        }
        println!("cargo:warning=sammail.exe built without icon/version resources: {e}");
    }
}
