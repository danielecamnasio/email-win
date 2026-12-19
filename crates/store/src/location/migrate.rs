//! One-time upgrade of a Windows profile. Resume after an interruption before opening mail.
use super::*;
use std::collections::BTreeMap;
use std::io::{self, ErrorKind};
use std::path::Component;

const PENDING_UPGRADE: &str = "profile-upgrade.json";
const INDEX: &str = "datafiles.json";

fn invalid(message: &str) -> io::Error {
    io::Error::new(ErrorKind::InvalidData, message)
}

fn index(root: &Path) -> io::Result<BTreeMap<String, String>> {
    let path = root.join(INDEX);
    if !path.try_exists()? {
        if root.join("accounts.json").try_exists()? {
            return Err(invalid("Missing archive index"));
        }
        return Ok(BTreeMap::new());
    }
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

/// Called with the single-instance lock before any settings, mail or logs are opened.
pub fn prepare_profile(old: &Path, root: &Path) -> io::Result<()> {
    let docs = dirs::document_dir().map(|d| d.join("SamMail Files"));
    upgrade(old, root, docs.as_deref())
}

fn upgrade(old: &Path, root: &Path, docs: Option<&Path>) -> io::Result<()> {
    if root.try_exists()? && old.try_exists()? && old.join("accounts.json").try_exists()? && !root.join("accounts.json").try_exists()? {
        return Err(invalid("Two different profile folders exist. No data has been merged."));
    }
    if !root.try_exists()? && old.try_exists()? {
        if !fs::symlink_metadata(old)?.file_type().is_dir() {
            return Err(invalid("Invalid profile folder"));
        }
        let source = if old.join(LOCATION).try_exists()? {
            read_pointer(&old.join(LOCATION)).ok_or_else(|| invalid("Invalid archive location"))?
        } else if old.join("SamMail Files").is_dir() && !docs.is_some_and(Path::is_dir) {
            root.join("SamMail Files")
        } else {
            docs.ok_or_else(|| invalid("Cannot locate the previous Documents folder"))?.to_path_buf()
        };
        // Preserve an explicit custom location. Only the default location is migrated.
        if Some(source.as_path()) == docs || source == root.join("SamMail Files") {
            let _ = index(old)?;
            if old.join(FILES_FOLDER).try_exists()? {
                return Err(invalid("Archive folder already exists"));
            }
            write_pointer(&old.join(PENDING_UPGRADE), &source).map_err(io::Error::other)?;
        }
        // Never merge or replace profiles. If volumes differ, stop with the source intact.
        fs::rename(old, root)?;
    }
    for (before, after) in [("sammail.log", "E-mail.log"), ("sammail.old.log", "E-mail.old.log")] {
        let src = root.join(before);
        if src.try_exists()? && !root.join(after).try_exists()? {
            fs::rename(src, root.join(after))?;
        }
    }
    let marker = root.join(PENDING_UPGRADE);
    if !marker.try_exists()? {
        return Ok(());
    }
    let from = read_pointer(&marker).ok_or_else(|| invalid("Invalid migration marker"))?;
    if Some(from.as_path()) != docs && from != root.join("SamMail Files") {
        return Err(invalid("Archive source has changed"));
    }
    let to = default_files_dir(root);
    fs::create_dir_all(&to)?;
    if !fs::symlink_metadata(&to)?.file_type().is_dir() {
        return Err(invalid("Invalid archive destination"));
    }
    let mut names = index(root)?;
    let mut unique = std::collections::BTreeSet::new();
    if names.values().any(|name| !unique.insert(name.to_lowercase())) {
        return Err(invalid("Duplicate archive name"));
    }
    let mut moved = Vec::new();
    for name in names.values_mut() {
        let path = Path::new(&*name);
        // Absolute paths identify explicitly opened external archives.
        if path.is_absolute() {
            continue;
        }
        if !matches!(path.components().next(), Some(Component::Normal(_))) || path.components().count() != 1 || name.contains(['/', '\\', ':']) {
            return Err(invalid("Invalid archive name"));
        }
        let src = from.join(path);
        let target = path.with_extension("emaildb");
        let dst = to.join(&target);
        if path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("emaildb")) && dst.is_file() {
            continue;
        }
        if !path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("sammail")) {
            return Err(invalid("Unexpected archive extension"));
        }
        if !fs::symlink_metadata(&src)?.file_type().is_file() {
            return Err(invalid("Missing or linked archive"));
        }
        if !dst.try_exists()? {
            let temp = dst.with_extension(format!("emaildb.{}.partial", std::process::id()));
            let mut input = fs::File::open(&src)?;
            let mut output = fs::File::create_new(&temp)?;
            let result = (|| -> io::Result<()> {
                io::copy(&mut input, &mut output)?;
                output.sync_all()?;
                drop(output);
                if !same(&src, &temp) {
                    return Err(invalid("Incomplete archive copy"));
                }
                fs::rename(&temp, &dst)
            })();
            if result.is_err() {
                let _ = fs::remove_file(&temp);
            }
            result?;
        }
        if !fs::symlink_metadata(&dst)?.file_type().is_file() || !same(&src, &dst) {
            return Err(invalid("Archive destination conflict"));
        }
        *name = target.to_string_lossy().into_owned();
        moved.push((src, dst));
    }
    if !names.is_empty() {
        crate::write_atomic(&root.join(INDEX), &serde_json::to_vec_pretty(&names)?).map_err(io::Error::other)?;
    }
    if root.join(LOCATION).try_exists()? {
        fs::remove_file(root.join(LOCATION))?;
    }
    fs::remove_file(marker)?;
    // Remove only verified registered originals, never unrelated Documents files.
    for (src, dst) in moved {
        if same(&src, &dst) {
            let _ = fs::remove_file(src);
        }
    }
    let _ = fs::remove_dir(from);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_only_registered_archives_and_resume_after_a_conflict() {
        let dir = crate::tests::scratch("local-profile-upgrade");
        let old = dir.join("old");
        let root = dir.join("E-mail");
        let docs = dir.join("Documents");
        fs::create_dir_all(&old).unwrap();
        fs::create_dir_all(&docs).unwrap();
        fs::write(old.join(INDEX), br#"{"one":"inbox.sammail","two":"work.sammail"}"#).unwrap();
        fs::write(old.join("ui.json"), b"settings").unwrap();
        fs::write(docs.join("inbox.sammail"), b"saved mail").unwrap();
        fs::write(docs.join("other.txt"), b"untouched").unwrap();
        assert!(upgrade(&old, &root, Some(&docs)).is_err());
        assert!(docs.join("inbox.sammail").is_file());
        fs::write(docs.join("work.sammail"), b"second").unwrap();
        let data = root.join("Dati");
        fs::write(data.join("work.emaildb"), b"conflict").unwrap();
        assert!(upgrade(&old, &root, Some(&docs)).is_err());
        assert_eq!(fs::read(data.join("work.emaildb")).unwrap(), b"conflict");
        fs::remove_file(data.join("work.emaildb")).unwrap();
        upgrade(&old, &root, Some(&docs)).unwrap();
        upgrade(&old, &root, Some(&docs)).unwrap();
        assert_eq!(fs::read(data.join("inbox.emaildb")).unwrap(), b"saved mail");
        assert_eq!(fs::read(root.join("ui.json")).unwrap(), b"settings");
        assert_eq!(index(&root).unwrap().get("two").unwrap(), "work.emaildb");
        assert!(!docs.join("inbox.sammail").exists());
        assert!(docs.join("other.txt").exists());
        assert_eq!(files_dir(&root), data);
    }
}
