//! Running `yt-dlp` and `curl`: no console window, both pipes drained, and the whole
//! process tree killed on cancel (`yt-dlp` runs itself as a child process).

use std::io::{BufRead, BufReader, Read};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::thread;
use std::time::Duration;

/// How often the cancel flag is checked while the process is quiet.
const POLL: Duration = Duration::from_millis(100);
/// Only the end of `stderr` is kept.
const STDERR_LIMIT: usize = 16 * 1024;

#[derive(Debug)]
pub(crate) enum Failure {
    Cancelled,
    /// The program could not be started.
    Spawn(std::io::Error),
    /// Non-zero exit; the end of `stderr`.
    Exit(String),
}

/// A command without a console window, in its own process group.
pub(crate) fn command(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut command = Command::new(program);
    command.stdin(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    command
}

/// Runs to the end, giving every `stdout` line to `line`.
pub(crate) fn run(
    mut command: Command,
    cancel: &AtomicBool,
    mut line: impl FnMut(&str),
) -> Result<(), Failure> {
    if cancel.load(Ordering::Relaxed) {
        return Err(Failure::Cancelled);
    }
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command.spawn().map_err(Failure::Spawn)?;
    let stdout = child.stdout.take().expect("stdout is piped");
    let mut stderr = child.stderr.take().expect("stderr is piped");

    let (lines, received) = channel();
    thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        let mut bytes = Vec::new();
        while reader.read_until(b'\n', &mut bytes).is_ok_and(|n| n > 0) {
            let text = String::from_utf8_lossy(&bytes).trim_end().to_owned();
            if lines.send(text).is_err() {
                return;
            }
            bytes.clear();
        }
    });
    let errors = thread::spawn(move || {
        let mut tail = Vec::new();
        let mut buffer = [0; 4096];
        while let Ok(read @ 1..) = stderr.read(&mut buffer) {
            tail.extend_from_slice(&buffer[..read]);
            let extra = tail.len().saturating_sub(STDERR_LIMIT);
            tail.drain(..extra);
        }
        String::from_utf8_lossy(&tail).into_owned()
    });

    loop {
        if cancel.load(Ordering::Relaxed) {
            kill(&mut child);
            return Err(Failure::Cancelled);
        }
        match received.recv_timeout(POLL) {
            Ok(text) => line(&text),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    let status = wait(&mut child, cancel)?;
    let errors = errors.join().unwrap_or_default();
    if status {
        Ok(())
    } else {
        Err(Failure::Exit(errors))
    }
}

/// `stdout` is closed but the process may still run.
fn wait(child: &mut Child, cancel: &AtomicBool) -> Result<bool, Failure> {
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status.success()),
            Ok(None) => {}
            Err(error) => return Err(Failure::Spawn(error)),
        }
        if cancel.load(Ordering::Relaxed) {
            kill(child);
            return Err(Failure::Cancelled);
        }
        thread::sleep(POLL);
    }
}

fn kill(child: &mut Child) {
    let id = child.id().to_string();
    #[cfg(windows)]
    let mut tree = {
        let mut tree = command("taskkill");
        tree.args(["/T", "/F", "/PID", &id]);
        tree
    };
    #[cfg(unix)]
    let mut tree = {
        let mut tree = command("kill");
        tree.args(["-KILL", "--", &format!("-{id}")]);
        tree
    };
    let _ = tree.stdout(Stdio::null()).stderr(Stdio::null()).status();
    let _ = child.kill();
    let _ = child.wait();
}
