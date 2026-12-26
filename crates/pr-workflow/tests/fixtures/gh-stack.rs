use std::ffi::OsStr;
use std::io::Write;
use std::process::{Command, Output};

type Failure = Box<dyn std::error::Error>;

/// Records each gh-stack invocation with the repository it targets and whether it ran under the stack lease.
fn main() -> Result<(), Failure> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args == ["--version"] {
        println!(
            "gh stack version {}",
            std::env::var("GH_STACK_FIXTURE_VERSION").unwrap_or_else(|_| "0.3.0".into())
        );
        return Ok(());
    }
    let token = std::env::var("DOTGUARD_STACK").ok();
    let lease = std::env::var_os("GH_STACK_FIXTURE_LEASE")
        .and_then(|path| std::fs::read_to_string(path).ok());
    let leased = token.is_some() && token == lease;
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::var_os("GH_STACK_FIXTURE_LOG").ok_or("log missing")?)?;
    writeln!(
        log,
        "gh-stack {} repo={} leased={leased} notifier={}",
        args.join(" "),
        std::env::var("GH_REPO").unwrap_or_default(),
        std::env::var("GH_STACK_NO_UPDATE_NOTIFIER").unwrap_or_default()
    )?;
    if let Ok(code) = std::env::var("GH_STACK_FIXTURE_EXIT") {
        std::process::exit(code.parse()?);
    }
    match args.first().map(String::as_str) {
        Some("rebase" | "sync") => restack().map(drop),
        _ => Ok(()),
    }
}

fn run<S: AsRef<OsStr>>(arguments: &[S]) -> Result<Output, Failure> {
    let git = std::env::var_os("PWF_FIXTURE_REAL_GIT").ok_or("real Git missing")?;
    Ok(Command::new(git).args(arguments).output()?)
}

fn git<S: AsRef<OsStr>>(arguments: &[S]) -> Result<String, Failure> {
    let output = run(arguments)?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().into());
    }
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}

/// Moves each branch to its rebased commit, as `branch=commit` lines name them, and returns whether any moved.
fn restack() -> Result<bool, Failure> {
    let rewrites = std::env::var("GH_STACK_FIXTURE_REWRITE").unwrap_or_default();
    let mut rebased = false;
    for line in rewrites.lines() {
        let (branch, commit) = line.split_once('=').ok_or("malformed rewrite")?;
        let reference = format!("refs/heads/{branch}");
        if git(&["rev-parse", &reference])? != commit {
            git(&["update-ref", &reference, commit])?;
            rebased = true;
        }
    }
    if rebased {
        git(&["reset", "--quiet", "--hard", "HEAD"])?;
    }
    Ok(rebased)
}
