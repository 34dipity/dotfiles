//! Time limits for the SSH diagnostics at session start.

use crate::ssh_rules::{AgentCheck, agent_check, agent_unreachable};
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

pub(super) fn socket_stale(home: &Path, value: &str, remaining: Duration) -> bool {
    let value = value.trim_matches(['\'', '"']);
    let socket = value
        .strip_prefix("~/")
        .map_or_else(|| PathBuf::from(value), |path| home.join(path));
    if !socket.is_absolute() {
        return false;
    }
    let is_socket = match std::fs::metadata(&socket) {
        Ok(metadata) => Some(metadata.file_type().is_socket()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Some(false),
        Err(_) => None,
    };
    match agent_check(is_socket, !remaining.is_zero()) {
        AgentCheck::Skip => false,
        AgentCheck::Report => true,
        AgentCheck::Probe => {
            let mut command = dotguard::locate::child("ssh-add");
            command.arg("-l").env("SSH_AUTH_SOCK", &socket);
            let code = capture(command, remaining.min(PROBE_LIMIT))
                .ok()
                .and_then(|(status, _)| status.code());
            agent_unreachable(code)
        }
    }
}
