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
            && probe::socket_stale(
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_codex_app_servers_are_candidates() {
        assert_eq!(
            app_server("22 /opt/bin/codex app-server --listen stdio://"),
            Some(22)
        );
        assert_eq!(app_server("23 codex app-server"), Some(23));
        for line in [
            "24 codex exec",
            "25 other app-server",
            "26 sh codex app-server",
            "bad codex app-server",
        ] {
            assert_eq!(app_server(line), None);
        }
    }

    #[test]
    fn socket_values_can_start_the_environment_or_contain_spaces() {
        let text = "SSH_AUTH_SOCK=/dead/agent.sock GIT_SSH_COMMAND=ssh -o IdentityAgent=/home/fixture with spaces/agent.sock NEXT=value";
        assert_eq!(environment(text, "SSH_AUTH_SOCK"), Some("/dead/agent.sock"));
        assert_eq!(
            environment(text, "GIT_SSH_COMMAND"),
            Some("ssh -o IdentityAgent=/home/fixture with spaces/agent.sock")
        );
        assert_eq!(
            environment("MY_SSH_AUTH_SOCK=/other", "SSH_AUTH_SOCK"),
            None
        );
    }

    #[test]
    fn absent_and_disabled_agents_differ_from_missing_socket_files() -> Result<()> {
        let home = tempfile::tempdir()?;
        let expired = Instant::now();
        for text in [
            "",
            "SSH_AUTH_SOCK=",
            "GIT_SSH_COMMAND=ssh -o IdentityAgent=none",
        ] {
            assert!(!stale(home.path(), text, expired));
        }
        for text in [
            "SSH_AUTH_SOCK=~/missing.sock",
            "GIT_SSH_COMMAND=ssh -o IdentityAgent=~/missing.sock",
        ] {
            assert!(stale(home.path(), text, expired));
        }
        let path = home.path().join("unresponsive.sock");
        let listener = std::os::unix::net::UnixListener::bind(path)?;
        listener.set_nonblocking(true)?;
        assert!(!stale(
            home.path(),
            "SSH_AUTH_SOCK=~/unresponsive.sock",
            expired
        ));
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        Ok(())
    }
}
