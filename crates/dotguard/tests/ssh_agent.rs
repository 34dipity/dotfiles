#![cfg(unix)]

use anyhow::{Context, Result, ensure};
use std::fs;
use std::os::unix::net::UnixListener;
use std::path::Path;

const SSH: &str = "/usr/bin/ssh";

#[test]
fn the_guard_builds_no_dedicated_ssh_agent() {
    assert!(option_env!("CARGO_BIN_EXE_herdr-agent").is_none());
}

#[test]
fn openssh_selects_explicit_forwarded_and_local_agents_without_a_helper() -> Result<()> {
    let scope = tempfile::tempdir()?;
    let home = scope.path();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let config = home.join("chezmoi.toml");
    fs::write(&config, "")?;
    let output = platform::tool::Tool::Chezmoi
        .command()
        .args(["--config"])
        .arg(&config)
        .arg("--source")
        .arg(root.join("home"))
        .arg("--override-data")
        .arg(serde_json::to_string(&serde_json::json!({
            "profile": "linux", "chezmoi": {"homeDir": home},
            "ssh_signing": {"socket": "/fixture/onepassword.sock"}
        }))?)
        .args(["execute-template", "--file"])
        .arg(root.join("home/dot_config/dotfiles/ssh-agent.conf.tmpl"))
        .output()?;
    ensure!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let ssh_config = home.join("ssh_config");
    fs::write(&ssh_config, output.stdout)?;
    let effective = |explicit: Option<&Path>, remote: bool| -> Result<String> {
        let mut command = platform::process::command(SSH);
        command
            .args(["-G", "-F"])
            .arg(&ssh_config)
            .arg("fixture.invalid")
            .env("HOME", home)
            .env("SSH_AUTH_SOCK", "/dead/agent.sock")
            .env("GIT_SSH_COMMAND", "ssh -o IdentityAgent=/dead/agent.sock")
            .env_remove("SSH_CONNECTION")
            .env_remove("DOTFILES_SSH_AUTH_SOCK");
        if remote {
            command.env("SSH_CONNECTION", "192.0.2.1 1234 192.0.2.2 22");
        }
        if let Some(path) = explicit {
            command.env("DOTFILES_SSH_AUTH_SOCK", path);
        }
        let output = command.output()?;
        ensure!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout)?
            .lines()
            .find_map(|line| line.strip_prefix("identityagent ").map(str::to_owned))
            .context("OpenSSH reported no agent")
    };
    assert_eq!(effective(None, false)?, "/fixture/onepassword.sock");
    assert_eq!(effective(None, true)?, "SSH_AUTH_SOCK");
    let socket = home.join("explicit agent.sock");
    assert_eq!(effective(Some(&socket), true)?, "SSH_AUTH_SOCK");
    let listener = UnixListener::bind(&socket)?;
    for remote in [true, false] {
        assert_eq!(effective(Some(&socket), remote)?, "$DOTFILES_SSH_AUTH_SOCK");
    }
    drop(listener);
    fs::remove_file(&socket)?;
    fs::write(&socket, "not a socket")?;
    assert_eq!(
        effective(Some(&socket), false)?,
        "/fixture/onepassword.sock"
    );
    Ok(())
}
