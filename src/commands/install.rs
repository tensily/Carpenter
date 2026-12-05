//! `install` — place the running carpenter binary into a bin dir (default from
//! config, else `~/.local/bin`) so it is callable globally.

use crate::core::error::CarpenterError;
use crate::core::store::{self, Paths};
use crate::models::Data;

/// `install [--bin-dir <p>]`. `name` is the install tag (adr/027), resolved by
/// the caller via [`store::install_name`] — the binary lands at
/// `<bin_dir>/<binary_file_name(name)>`, so a branch install
/// (`carpenter_ivan_topic`) installs under its own command name instead of
/// over the stock `carpenter`.
pub fn install(paths: &Paths, bin_dir: Option<&str>, name: &str) -> Result<Data, CarpenterError> {
    let target_dir = paths.resolve_bin_dir(bin_dir);
    let src = std::env::current_exe()
        .map_err(|e| CarpenterError::StoreError(format!("current_exe failed: {e}")))?;
    std::fs::create_dir_all(&target_dir).map_err(store::io_to_store)?;
    let dest = target_dir.join(store::binary_file_name(name));
    let already_present = dest.exists();
    // Same file, not the same path string. macOS `current_exe` is realpath'd
    // (`/private/var/...`) while `--bin-dir` may still be the `/var` symlink;
    // `copy` then returns ETXTBSY ("Text file busy"). A different inode at
    // `dest` is a real re-install and must still be copied.
    if !same_file(&src, &dest) {
        std::fs::copy(&src, &dest).map_err(store::io_to_store)?;
    }
    Ok(Data::Install {
        installed: true,
        already_present,
        bin: dest.display().to_string(),
        on_path: store::is_on_path(&target_dir),
    })
}

/// Whether `dest` exists and is the same file as `src` (`dev` + `ino`).
/// `metadata` follows symlinks, so a `/var` path and its `/private/var` target
/// match. A missing dest, or any metadata failure, is not the same file — the
/// caller copies. A different inode at that path is not the same file either.
fn same_file(src: &std::path::Path, dest: &std::path::Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    let (Ok(src), Ok(dest)) = (src.metadata(), dest.metadata()) else {
        return false;
    };
    src.dev() == dest.dev() && src.ino() == dest.ino()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::testutil;

    #[test]
    fn install_copies_binary_into_bin_dir() {
        let paths = testutil::meta_setup();
        let bin_dir = paths.root.join("bin");
        let Data::Install {
            installed,
            already_present,
            bin,
            on_path: _,
        } = install(&paths, Some(bin_dir.to_str().unwrap()), "carpenter").expect("install")
        else {
            panic!("Install");
        };
        assert!(installed);
        assert!(!already_present, "fresh target did not exist");
        assert!(bin.ends_with("bin/carpenter"), "{bin}");
        assert!(
            std::path::Path::new(&bin).exists(),
            "binary should exist at {bin}"
        );
        let _ = std::fs::remove_dir_all(&paths.root);
    }

    #[test]
    fn install_reports_already_present_on_reinstall() {
        let paths = testutil::meta_setup();
        let bin_dir = paths.root.join("bin");
        let Data::Install {
            already_present, ..
        } = install(&paths, Some(bin_dir.to_str().unwrap()), "carpenter").expect("first install")
        else {
            panic!("Install");
        };
        assert!(!already_present);
        let Data::Install {
            already_present, ..
        } = install(&paths, Some(bin_dir.to_str().unwrap()), "carpenter").expect("reinstall")
        else {
            panic!("Install");
        };
        assert!(already_present, "re-install over an existing binary");
        let _ = std::fs::remove_dir_all(&paths.root);
    }

    #[test]
    fn install_copies_a_different_inode_at_the_dest_path() {
        let paths = testutil::meta_setup();
        let bin_dir = paths.root.join("bin");
        std::fs::create_dir_all(&bin_dir).unwrap();
        let dest = bin_dir.join("carpenter");
        std::fs::write(&dest, b"not-the-binary").unwrap();
        let Data::Install {
            already_present,
            bin,
            ..
        } = install(&paths, Some(bin_dir.to_str().unwrap()), "carpenter").expect("install")
        else {
            panic!("Install");
        };
        assert!(already_present, "placeholder already occupied dest");
        let copied = std::fs::read(&bin).expect("read dest");
        let src = std::fs::read(std::env::current_exe().expect("current_exe")).expect("read src");
        assert_eq!(
            copied, src,
            "a different inode at the dest path must still be copied"
        );
        let _ = std::fs::remove_dir_all(&paths.root);
    }

    #[test]
    fn install_targets_the_invoking_binary_stem() {
        let paths = testutil::meta_setup();
        let bin_dir = paths.root.join("bin");
        let Data::Install { bin, .. } = install(
            &paths,
            Some(bin_dir.to_str().unwrap()),
            "carpenter-validate",
        )
        .expect("install") else {
            panic!("Install");
        };
        assert!(bin.ends_with("bin/carpenter_validate"), "{bin}");
        assert!(
            std::path::Path::new(&bin).exists(),
            "binary should exist at {bin}"
        );
        assert!(
            !bin_dir.join("carpenter").exists(),
            "the stock command is never touched by a tagged install"
        );
        let _ = std::fs::remove_dir_all(&paths.root);
    }

    #[test]
    fn same_file_matches_inode_across_var_symlink_and_rejects_others() {
        let path = std::env::temp_dir().join(format!(
            "carpenter-inode-{}-{}.bin",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        std::fs::write(&path, b"x").expect("write");
        #[cfg(target_os = "macos")]
        {
            use std::os::unix::fs::MetadataExt;
            let canon = path.canonicalize().expect("canonicalize");
            let rest = canon
                .to_string_lossy()
                .strip_prefix("/private/var")
                .expect("temp dir canonicalizes under /private/var")
                .to_string();
            let via_var = std::path::PathBuf::from(format!("/var{rest}"));
            assert!(
                same_file(&via_var, &canon),
                "/var and /private/var are the same inode"
            );
            let via_meta = std::fs::metadata(&via_var).expect("var metadata");
            let canon_meta = std::fs::metadata(&canon).expect("private metadata");
            assert_eq!(via_meta.dev(), canon_meta.dev());
            assert_eq!(via_meta.ino(), canon_meta.ino());
        }
        assert!(!same_file(&path, &path.with_extension("missing")));
        let other = path.with_extension("other");
        std::fs::write(&other, b"y").expect("write other");
        assert!(
            !same_file(&path, &other),
            "a different inode is not the same file"
        );
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(&other);
    }
}
