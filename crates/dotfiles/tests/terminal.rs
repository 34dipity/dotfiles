use anyhow::Result;

const DOTFILES: &str = env!("CARGO_BIN_EXE_dotfiles");

#[test]
fn the_runtime_has_no_herdr_subcommand() -> Result<()> {
    let output = platform::process::command(DOTFILES)
        .arg("--help")
        .output()?;
    assert!(output.status.success());
    let help = String::from_utf8(output.stdout)?;
    assert!(help.contains("terminal"));
    assert!(!help.contains("herdr"));
    Ok(())
}

#[cfg(unix)]
#[test]
fn session_reminders_ignore_retired_terminal_markers() -> Result<()> {
    let home = tempfile::tempdir()?;
    let managed = home.path().join(".config/dotfiles");
    std::fs::create_dir_all(&managed)?;
    std::fs::write(managed.join("ssh-agent.conf"), "")?;
    let output = platform::process::command(DOTFILES)
        .args(["assure", "remind"])
        .env("HOME", home.path())
        .env("HERDR_ENV", "1")
        .current_dir(home.path())
        .output()?;
    assert!(output.status.success());
    assert!(!String::from_utf8(output.stdout)?.contains("Herdr"));
    Ok(())
}

#[cfg(unix)]
#[test]
fn child_launch_consumes_only_the_launcher_marker() -> Result<()> {
    let home = tempfile::tempdir()?;
    let bin = home.path().join(".local/bin");
    std::fs::create_dir_all(&bin)?;
    std::os::unix::fs::symlink("/bin/echo", bin.join("nu"))?;
    for prefix in [["--child", "--"], ["--", "--child"]] {
        let output = platform::process::command(DOTFILES)
            .args(["terminal", "kitty", "nu"])
            .args(prefix)
            .args(["--child", "arg"])
            .env("HOME", home.path())
            .output()?;
        assert!(output.status.success());
        assert_eq!(String::from_utf8(output.stdout)?.trim(), "--child arg");
    }
    Ok(())
}
