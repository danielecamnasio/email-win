# E-mail — Inno Setup

Functional installer integrated into main and beta. The old Rust UI prototype is retained for reference but is no longer built by the installer workflow.

- Windows 10/11 x64, per-user installation in LocalAppData/Programs/E-mail.
- Forced white modern wizard, no bevels, complete original E-mail icon centered on light gray image panels, coral branding. Windows installed-app display name is E-mail, with no SamMail publisher label.
- The installer uses setup.ico (16–256 px). Installed shortcuts retain the E-mail application icon.
- Italian and English, native accessible controls, Start menu and optional desktop shortcut.
- No explicit deletion of mail caches, accounts or preferences on uninstall. No registry credential changes.
- App payload built from beta (or selected ref). Version taken from source Cargo.toml, not promoted automatically.
- Automated install, update and removal smoke test on Windows, checking the entire install directory. Uninstall asks the user to exit any running installed copy rather than forcibly terminating it. User data in AppData and Documents is retained.
- The signed CI build produces one offline setup executable containing the application, licenses, attribution, README, commit identifier and public signing certificate. No separate runtime installation or private signing material is packaged. The public certificate is provided for inspection only; the setup never imports it into a trust store. The checksum and verification logs are separate optional verification artifacts because the setup cannot embed its own final checksum. A self-signed certificate is not a trusted publisher certificate; manual high-DPI and functional review are still required. Native Inno buttons are not yet fully custom One UI pills.

Build locally using Inno Setup 6.7.4+ and a compiled Windows app:
`./Build-Installer.ps1 -SourceRoot <app-source> -PayloadDir <portable-folder>`

Generated stage and output directories are not source files.
