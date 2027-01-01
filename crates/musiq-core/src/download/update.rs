//! Updating MusiQ itself from its GitHub releases: the latest version, what changed
//! since the running one, and the installer, checked against `SHA256SUMS.txt`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use super::install::{executable, expected, fetch, latest_tag, sha256};
use crate::api::{DownloadError, Release, Restart, UpdateError};

const REPOSITORY: &str = "https://github.com/Sedi98/MusiQ";
const RAW: &str = "https://raw.githubusercontent.com/Sedi98/MusiQ";
const SUMS: &str = "SHA256SUMS.txt";
const CURRENT: &str = env!("CARGO_PKG_VERSION");

/// How this copy was installed, which decides whether it can replace itself.
#[derive(Debug, PartialEq, Eq)]
enum Install {
    /// The Windows installer was used: `dir` holds its uninstaller.
    Setup {
        dir: PathBuf,
        asset: &'static str,
    },
    AppImage {
        file: PathBuf,
        asset: &'static str,
    },
    /// Updated by hand or by a package manager.
    Manual,
}

fn installed() -> Install {
    let exe = std::env::current_exe().ok();
    let path = |name| std::env::var_os(name).map(PathBuf::from);
    // Resolved like `current_exe`, which has no symlinks in it.
    let appdir = path("APPDIR").and_then(|dir| dir.canonicalize().ok());
    detect(
        std::env::consts::OS,
        std::env::consts::ARCH,
        exe.as_deref(),
        appdir.as_deref(),
        path("APPIMAGE"),
    )
}

/// `APPIMAGE` is inherited by child processes, so it names this program only if
/// the running file is inside the mounted `APPDIR`.
fn detect(
    os: &str,
    arch: &str,
    exe: Option<&Path>,
    appdir: Option<&Path>,
    appimage: Option<PathBuf>,
) -> Install {
    match (os, arch) {
        ("windows", "x86_64") => match exe.and_then(Path::parent) {
            Some(dir) if dir.join("uninstall.exe").is_file() => Install::Setup {
                dir: dir.to_path_buf(),
                asset: "MusiQ-windows-x64-setup.exe",
            },
            _ => Install::Manual,
        },
        ("linux", "x86_64" | "aarch64") => match appimage {
            Some(file)
                if file.is_file()
                    && exe
                        .zip(appdir)
                        .is_some_and(|(exe, dir)| exe.starts_with(dir)) =>
            {
                Install::AppImage {
                    file,
                    asset: if arch == "x86_64" {
                        "MusiQ-linux-x64.AppImage"
                    } else {
                        "MusiQ-linux-arm64.AppImage"
                    },
                }
            }
            _ => Install::Manual,
        },
        _ => Install::Manual,
    }
}

/// `1.2.3` or `v1.2.3`.
fn version(text: &str) -> Option<[u32; 3]> {
    let text = text.strip_prefix('v').unwrap_or(text);
    let mut parts = text.split('.').map(|part| part.parse().ok());
    let version = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(version)
}

/// The sections of the changelog newer than `from`, up to `to`.
fn notes(changelog: &str, from: [u32; 3], to: [u32; 3]) -> String {
    let mut kept = String::new();
    let mut keep = false;
    for line in changelog.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            let found = heading
                .strip_prefix('[')
                .and_then(|rest| rest.split_once(']'))
                .and_then(|(name, _)| version(name));
            keep = found.is_some_and(|found| found > from && found <= to);
        }
        if keep {
            kept.push_str(line);
            kept.push('\n');
        }
    }
    kept.trim_end().to_owned()
}

/// `None` = the running version is the newest. `dir` is for temporary files.
pub(crate) fn check(dir: &Path, cancel: &AtomicBool) -> Result<Option<Release>, UpdateError> {
    let tag = latest_tag(&format!("{REPOSITORY}/releases"), cancel).map_err(error)?;
    let (Some(latest), Some(current)) = (version(&tag), version(CURRENT)) else {
        eprintln!("update: unexpected release tag {tag}");
        return Err(UpdateError::Other);
    };
    if latest <= current {
        return Ok(None);
    }
    fs::create_dir_all(dir).map_err(disk)?;
    let file = dir.join("CHANGELOG.md");
    // Without the changelog the update is still offered.
    let text = fetch(&format!("{RAW}/{tag}/CHANGELOG.md"), &file, cancel)
        .ok()
        .and_then(|()| fs::read_to_string(&file).ok())
        .unwrap_or_default();
    Ok(Some(Release {
        version: latest.map(|part| part.to_string()).join("."),
        notes: notes(&text, current, latest),
        automatic: installed() != Install::Manual,
    }))
}

/// Downloads the release. The Windows installer is left in `dir`; an AppImage is
/// replaced in place.
pub(crate) fn download(
    release: &Arc<Release>,
    dir: &Path,
    cancel: &AtomicBool,
) -> Result<Restart, UpdateError> {
    let install = installed();
    let (asset, part) = match &install {
        Install::Setup { asset, .. } => (*asset, dir.join(asset)),
        // Next to the file, so that the rename stays on one drive.
        Install::AppImage { file, asset } => {
            let mut part = file.clone().into_os_string();
            part.push(".new");
            (*asset, PathBuf::from(part))
        }
        Install::Manual => return Err(UpdateError::Other),
    };
    fs::create_dir_all(dir).map_err(disk)?;
    let base = format!("{REPOSITORY}/releases/download/v{}", release.version);
    let sums = dir.join(SUMS);
    let result = fetch(&format!("{base}/{SUMS}"), &sums, cancel)
        .and_then(|()| fetch(&format!("{base}/{asset}"), &part, cancel))
        .map_err(error)
        .and_then(|()| {
            let list = fs::read_to_string(&sums).map_err(disk)?;
            if expected(&list, asset) != Some(sha256(&part).map_err(disk)?) {
                eprintln!("update: the checksum of the downloaded file does not match");
                return Err(UpdateError::Checksum);
            }
            match install {
                Install::Setup { dir, .. } => Ok(Restart::Setup {
                    installer: part.clone(),
                    dir,
                }),
                Install::AppImage { file, .. } => {
                    executable(&part).map_err(disk)?;
                    fs::rename(&part, &file).map_err(disk)?;
                    Ok(Restart::AppImage(file))
                }
                Install::Manual => Err(UpdateError::Other),
            }
        });
    if result.is_err() {
        let _ = fs::remove_file(&part);
    }
    result
}

fn error(error: DownloadError) -> UpdateError {
    match error {
        DownloadError::Network => UpdateError::Network,
        DownloadError::Disk => UpdateError::Disk,
        _ => UpdateError::Other,
    }
}

fn disk(error: std::io::Error) -> UpdateError {
    eprintln!("update: {error}");
    UpdateError::Disk
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_compared_as_numbers() {
        assert!(version("v0.10.0") > version("0.9.9"));
        assert_eq!(version("1.2.3"), Some([1, 2, 3]));
        for bad in ["", "v1.2", "1.2.3.4", "1.2.x", "nightly"] {
            assert_eq!(version(bad), None, "{bad}");
        }
    }

    #[test]
    fn notes_cover_every_skipped_version() {
        let log = "# Changelog\n\n## [Unreleased]\n- no\n\n## [0.5.0]\n- later\n\n\
                   ## [0.4.0]\n- four\n\n## [0.3.1]\n- patch\n\n## [0.3.0]\n- old\n";
        assert_eq!(
            notes(log, [0, 3, 0], [0, 4, 0]),
            "## [0.4.0]\n- four\n\n## [0.3.1]\n- patch"
        );
        assert_eq!(notes(log, [0, 5, 0], [0, 5, 0]), "");
    }

    #[test]
    fn only_installer_and_appimage_copies_update_themselves() {
        let dir = std::env::temp_dir().join(format!("musiq-install-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("musiq.exe");
        fs::write(&exe, "").unwrap();
        let windows = || detect("windows", "x86_64", Some(&exe), None, None);
        // A portable copy has no uninstaller.
        assert_eq!(windows(), Install::Manual);
        fs::write(dir.join("uninstall.exe"), "").unwrap();
        assert!(matches!(windows(), Install::Setup { .. }));

        let image = || Some(exe.clone());
        let linux = |arch, appdir| detect("linux", arch, Some(&exe), appdir, image());
        assert!(matches!(
            linux("aarch64", Some(&dir)),
            Install::AppImage { asset, .. } if asset.contains("arm64")
        ));
        // Started by another AppImage, whose variables it inherited.
        let other = dir.join("other");
        assert_eq!(linux("x86_64", Some(&other)), Install::Manual);
        assert_eq!(linux("x86_64", None), Install::Manual);
        assert_eq!(
            detect("linux", "x86_64", Some(&exe), Some(&dir), None),
            Install::Manual
        );
        assert_eq!(
            detect("macos", "aarch64", Some(&exe), Some(&dir), image()),
            Install::Manual
        );
        fs::remove_dir_all(dir).unwrap();
    }
}
