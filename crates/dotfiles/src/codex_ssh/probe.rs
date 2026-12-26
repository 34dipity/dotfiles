//! Time limits for the SSH diagnostics at session start.

use std::io::{self, Read};
use std::os::unix::fs::FileTypeExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

const PROBE_LIMIT: Duration = Duration::from_millis(500);
const POLL_INTERVAL: Duration = Duration::from_millis(10);

/// Capture a diagnostic child with a bound, terminating only that child on timeout.
///
/// # Errors
/// Returns process, output, and timeout errors.
pub(super) fn capture(mut command: Command, limit: Duration) -> io::Result<(ExitStatus, Vec<u8>)> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| io::Error::other("diagnostic output is missing"))?;
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let result = stdout.read_to_end(&mut bytes).map(|_| bytes);
        platform::cleanup::report(sender.send(result), "return the SSH diagnostic output");
    });
    let started = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            let bytes = receiver
                .recv_timeout(limit.saturating_sub(started.elapsed()))
                .map_err(|_| {
                    io::Error::new(io::ErrorKind::TimedOut, "SSH diagnostic output timed out")
                })??;
            return Ok((status, bytes));
        }
        if started.elapsed() >= limit {
            platform::cleanup::report(child.kill(), "stop the timed out SSH diagnostic child");
            platform::cleanup::report(child.wait(), "reap the SSH diagnostic child");
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "SSH diagnostic timed out",
            ));
        }
        std::thread::sleep(POLL_INTERVAL);
    }
}

/// Probe a daemon's socket without loading a key or waiting for approval.
fn socket_responding(socket: &Path, limit: Duration) -> bool {
    let mut command = dotguard::locate::child("ssh-add");
    command.arg("-l").env("SSH_AUTH_SOCK", socket);
    !limit.is_zero()
        && capture(command, limit.min(PROBE_LIMIT))
            .is_ok_and(|(status, _)| matches!(status.code(), Some(0 | 1)))
}

pub(super) fn socket_alive(home: &Path, value: &str, remaining: Duration) -> bool {
    let value = value.trim_matches(['\'', '"']);
    let socket = value
        .strip_prefix("~/")
        .map_or_else(|| PathBuf::from(value), |path| home.join(path));
    socket.is_absolute()
        && std::fs::metadata(&socket).is_ok_and(|metadata| metadata.file_type().is_socket())
        && socket_responding(&socket, remaining)
}
