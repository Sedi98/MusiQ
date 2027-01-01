//! Fetching the official `yt-dlp` release binary with the system `curl`, checked
//! against the SHA-256 list of the same release.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use sha2::{Digest, Sha256};

use super::process::{self, Failure};
use crate::api::DownloadError;

const RELEASES: &str = "https://github.com/yt-dlp/yt-dlp/releases";
const SUMS: &str = "SHA2-256SUMS";

/// Name of the installed program.
pub(crate) const PROGRAM: &str = if cfg!(windows) {
    "yt-dlp.exe"
} else {
    "yt-dlp"
};

/// The release file for this OS and processor; `None` = there is none.
fn asset() -> Option<&'static str> {
    Some(match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => "yt-dlp.exe",
        ("windows", "aarch64") => "yt-dlp_arm64.exe",
        ("windows", "x86") => "yt-dlp_x86.exe",
        ("macos", _) => "yt-dlp_macos",
        ("linux", "x86_64") => "yt-dlp_linux",
        ("linux", "aarch64") => "yt-dlp_linux_aarch64",
        _ => return None,
    })
}

/// A `curl` command restricted to HTTPS that gives up on a stalled connection.
pub(crate) fn curl() -> std::process::Command {
    let mut curl = process::command("curl");
    curl.args(["-sSfL", "--proto", "=https", "--proto-redir", "=https"]);
    curl.args(["--connect-timeout", "30", "--speed-limit", "1"]);
    curl.args(["--speed-time", "60"]);
    curl
}

/// Installs or updates the program in `dir`; on failure the old one stays.
pub(crate) fn install(dir: &Path, cancel: &AtomicBool) -> Result<PathBuf, DownloadError> {
    let asset = asset().ok_or(DownloadError::Tool)?;
    fs::create_dir_all(dir).map_err(disk)?;

    // Both files must come from the same release.
    let tag = latest_tag(RELEASES, cancel)?;
    let base = format!("{RELEASES}/download/{tag}");

    let program = dir.join(format!("{PROGRAM}.new"));
    let sums = dir.join(SUMS);
    let result = fetch(&format!("{base}/{SUMS}"), &sums, cancel)
        .and_then(|()| fetch(&format!("{base}/{asset}"), &program, cancel))
        .and_then(|()| {
            let list = fs::read_to_string(&sums).map_err(disk)?;
            if expected(&list, asset) != Some(sha256(&program).map_err(disk)?) {
                eprintln!("yt-dlp: the checksum of the downloaded file does not match");
                return Err(DownloadError::Tool);
            }
            executable(&program).map_err(disk)?;
            let target = dir.join(PROGRAM);
            fs::rename(&program, &target).map_err(disk)?;
            Ok(target)
        });
    let _ = fs::remove_file(&sums);
    let _ = fs::remove_file(&program);
    result
}

/// The tag of the newest release, from where `releases/latest` redirects to.
pub(super) fn latest_tag(releases: &str, cancel: &AtomicBool) -> Result<String, DownloadError> {
    let mut latest = curl();
    let null = if cfg!(windows) { "NUL" } else { "/dev/null" };
    latest.args(["-I", "-o", null, "-w", "%{url_effective}"]);
    latest.arg(format!("{releases}/latest"));
    let mut url = String::new();
    process::run(latest, cancel, |line| url = line.to_owned()).map_err(network)?;
    let (_, tag) = url.split_once("/tag/").ok_or(DownloadError::Network)?;
    Ok(tag.to_owned())
}

pub(super) fn fetch(url: &str, to: &Path, cancel: &AtomicBool) -> Result<(), DownloadError> {
    let mut command = curl();
    command.arg("-o").arg(to).arg(url);
    process::run(command, cancel, |_| {}).map_err(network)
}

fn network(failure: Failure) -> DownloadError {
    match failure {
        Failure::Spawn(error) => {
            eprintln!("curl did not start: {error}");
            DownloadError::Tool
        }
        Failure::Exit(text) => {
            eprintln!("curl: {text}");
            DownloadError::Network
        }
        Failure::Cancelled => DownloadError::Other,
    }
}

fn disk(error: io::Error) -> DownloadError {
    eprintln!("yt-dlp could not be installed: {error}");
    DownloadError::Disk
}

/// The hex digest of `name` in a `sha256sum` list.
pub(super) fn expected(list: &str, name: &str) -> Option<String> {
    list.lines().find_map(|line| {
        let (digest, file) = line.split_once(' ')?;
        (file.trim_start_matches([' ', '*']) == name).then(|| digest.to_ascii_lowercase())
    })
}

pub(super) fn sha256(path: &Path) -> io::Result<String> {
    let mut hash = Sha256::new();
    io::copy(&mut File::open(path)?, &mut hash)?;
    Ok(hash.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

#[cfg(unix)]
pub(super) fn executable(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))
}

#[cfg(not(unix))]
pub(super) fn executable(_: &Path) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checksum_is_taken_from_the_exact_file_name() {
        let list = "AA11  yt-dlp.exe\nbb22  yt-dlp\ncc33 *yt-dlp_macos\n";
        assert_eq!(expected(list, "yt-dlp"), Some("bb22".into()));
        assert_eq!(expected(list, "yt-dlp.exe"), Some("aa11".into()));
        assert_eq!(expected(list, "yt-dlp_macos"), Some("cc33".into()));
        assert_eq!(expected(list, "yt-dlp_linux"), None);
    }

    #[test]
    fn sha256_of_a_file() {
        let path = std::env::temp_dir().join(format!("musiq-sha-{}", std::process::id()));
        fs::write(&path, "abc").unwrap();
        let digest = sha256(&path).unwrap();
        fs::remove_file(path).unwrap();
        assert_eq!(
            digest,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
