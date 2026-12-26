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
