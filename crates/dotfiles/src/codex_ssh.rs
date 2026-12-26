//! Warn about stale SSH sockets in the current user's Codex app servers.

mod probe;

use anyhow::{Result, ensure};
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

const PS: &str = "/bin/ps";
const HEALTH_LIMIT: Duration = Duration::from_secs(2);

fn read(command: Command, deadline: Instant) -> Result<String> {
    let remaining = deadline.saturating_duration_since(Instant::now());
    ensure!(!remaining.is_zero(), "SSH health check timed out");
    let (status, bytes) = probe::capture(command, remaining)?;
    ensure!(status.success(), "SSH diagnostic command failed");
    Ok(String::from_utf8(bytes)?)
}

fn app_server(line: &str) -> Option<u32> {
    let mut words = line.split_whitespace();
    let pid = words.next()?.parse().ok()?;
    let name = Path::new(words.next()?).file_name()?;
    (name == "codex" && words.next()? == "app-server").then_some(pid)
}

fn environment<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let marker = format!(" {name}=");
    let value = text
        .strip_prefix(&format!("{name}="))
        .or_else(|| text.split_once(&marker).map(|(_, value)| value))?;
    let end = value
        .char_indices()
        .filter(|(_, c)| *c == ' ')
        .find_map(|(index, _)| {
            let rest = value.get(index + 1..)?;
            let (candidate, _) = rest.split_once('=')?;
            (!candidate.is_empty()
                && candidate
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_'))
            .then_some(index)
        })
        .unwrap_or(value.len());
    value.get(..end).map(str::trim)
}

fn stale(home: &Path, text: &str, deadline: Instant) -> bool {
    let agent = environment(text, "SSH_AUTH_SOCK").filter(|value| !value.is_empty());
    let pinned = environment(text, "GIT_SSH_COMMAND")
        .and_then(|command| command.split_once("IdentityAgent="))
        .map(|(_, path)| path.trim());
    agent.into_iter().chain(pinned).any(|socket| {
        socket != "none"
            && !probe::socket_alive(
                home,
                socket,
                deadline.saturating_duration_since(Instant::now()),
            )
    })
}

fn report(home: &Path) -> Result<()> {
    let deadline = Instant::now() + HEALTH_LIMIT;
    let mut id = crate::tool::Tool::Id.command();
    id.arg("-u");
    let uid = read(id, deadline)?;
    let mut ps = platform::process::command(PS);
    ps.args(["-ww", "-U", uid.trim(), "-o", "pid=,command="]);
    for pid in read(ps, deadline)?.lines().filter_map(app_server) {
        let mut ps = platform::process::command(PS);
        ps.args(["eww", "-p", &pid.to_string(), "-o", "command="]);
        if stale(home, &read(ps, deadline)?, deadline) {
            println!(
                "Save your work and restart Codex daemon PID {pid} because its SSH socket is stale."
            );
        }
    }
    Ok(())
}

/// Warn once per affected daemon without stopping the session.
pub fn session_start(home: &Path) {
    if home.join(".config/dotfiles/ssh-agent.conf").is_file()
        && let Err(error) = report(home)
    {
        println!("Codex SSH check unavailable: {error:#}");
    }
}
