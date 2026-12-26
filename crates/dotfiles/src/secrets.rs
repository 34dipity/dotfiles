use anyhow::{Context, Result, ensure};
use std::ffi::OsString;
use std::path::Path;
use std::process::ExitStatus;

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum Agent {
    Codex,
    Claude,
}
impl Agent {
    fn name(self) -> &'static str {
        match self {
            Self::Codex => "codex",
            Self::Claude => "claude",
        }
    }
}

/// Launches `agent` with the Doppler secrets that the machine-local `config` selects for it.
///
/// # Errors
///
/// Returns an error when `config` names a relative path or lies inside `root`, or when loading the home or configuration fails.
/// Returns an error when the secret selection holds something other than a list of names.
/// Returns an error when the Doppler project or config goes missing, or when the command can't start.
pub fn agent(
    root: &Path,
    config: &Path,
    agent: Agent,
    arguments: &[OsString],
) -> Result<ExitStatus> {
    ensure!(
        config.is_absolute() && !crate::canonical(config)?.starts_with(root),
        "agent configuration must be machine-local"
    );
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .context("native home unavailable")?;
    let context = crate::setup::load(root, config, Path::new(&home))?;
    let selected = context
        .data
        .pointer(&format!("/doppler/secrets/{}", agent.name()));
    let selected = if let Some(value) = selected {
        value
            .as_array()
            .context("secret selection must be an array")?
            .iter()
            .map(|name| name.as_str().context("secret selection must contain names"))
            .collect::<Result<Vec<_>>>()?
    } else {
        Vec::new()
    };
    let command: Vec<_> = std::iter::once(agent.name().into())
        .chain(arguments.iter().cloned())
        .collect();
    if selected.is_empty() {
        return crate::tool::external(&command[0])
            .args(&command[1..])
            .status()
            .context("start agent without API secrets");
    }
    run(
        context
            .data
            .pointer("/doppler/project")
            .and_then(serde_json::Value::as_str)
            .context("Doppler project missing")?,
        context
            .data
            .pointer("/doppler/config")
            .and_then(serde_json::Value::as_str)
            .context("Doppler config missing")?,
        &selected.join(","),
        &command,
    )
}

pub(crate) fn names(input: &str) -> Result<Vec<&str>> {
    let result: Vec<_> = input.split(',').collect();
    ensure!(!result.is_empty(), "at least one secret name is required");
    for (index, name) in result.iter().enumerate() {
        ensure!(
            !name.is_empty()
                && !name.starts_with(|character: char| character.is_ascii_digit())
                && name
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_'),
            "invalid secret name"
        );
        ensure!(!result[..index].contains(name), "duplicate secret name");
    }
    Ok(result)
}

pub(crate) fn validate(input: &str, environment: impl Fn(&str) -> Option<OsString>) -> Result<()> {
    for name in names(input)? {
        let value = environment(name);
        let text = value.as_ref().and_then(|value| value.to_str());
        ensure!(
            crate::profile_rules::secret_ready(
                value.is_some(),
                text.is_some_and(|value| !value.trim().is_empty()),
                text.is_some_and(|value| value.starts_with("${") && value.ends_with('}'))
            ),
            "required secret is missing, empty, invalid, or unresolved: {name}"
        );
    }
    Ok(())
}

/// Runs `command` once the environment sets every secret that `input` names, removing `DOPPLER_TOKEN` unless `input` names it.
///
/// # Errors
///
/// Returns an error when a name fails validation or repeats, when a named secret stays missing, empty, or unresolved, or when `command` holds nothing or can't start.
pub fn consume(input: &str, command: &[OsString]) -> Result<ExitStatus> {
    validate(input, |name| std::env::var_os(name))?;
    let executable = command.first().context("consuming command is required")?;
    let mut child = crate::tool::external(executable);
    child.args(&command[1..]);
    if !names(input)?.contains(&"DOPPLER_TOKEN") {
        child.env_remove("DOPPLER_TOKEN");
    }
    child.status().context("start secret consumer")
}

/// Runs `command` under `doppler run` with only the secrets named in `input`, checked again by `require-secrets`.
///
/// # Errors
///
/// Returns an error when a name fails validation or repeats, when `project`, `config`, or `command` holds nothing, or when Doppler can't start.
pub fn run(project: &str, config: &str, input: &str, command: &[OsString]) -> Result<ExitStatus> {
    names(input)?;
    ensure!(
        !project.trim().is_empty() && !config.trim().is_empty(),
        "Doppler project and config must be selected explicitly"
    );
    ensure!(!command.is_empty(), "consuming command is required");
    let executable = std::env::current_exe()?;
    platform::process::doppler_for_user()
        .context("Doppler requires an absolute home directory")?
        .args([
            "run",
            "--project",
            project,
            "--config",
            config,
            "--only-secrets",
            input,
            "--no-fallback",
            "--",
        ])
        .arg(executable)
        .args(["require-secrets", "--names", input, "--"])
        .args(command)
        .status()
        .context("start scoped Doppler consumer")
}

pub fn exit(status: ExitStatus) -> ! {
    #[cfg(unix)]
    let code = {
        use std::os::unix::process::ExitStatusExt;
        // A shell reports a process a signal ended as this base plus the signal's number.
        const SIGNALED: i32 = 128;
        status
            .code()
            .unwrap_or_else(|| SIGNALED + status.signal().unwrap_or(1))
    };
    #[cfg(not(unix))]
    let code = status.code().unwrap_or(1);
    std::process::exit(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_launcher_accepts_only_the_supported_clients() {
        use clap::ValueEnum;
        let clients: Vec<_> = Agent::value_variants()
            .iter()
            .map(|agent| agent.name())
            .collect();
        assert_eq!(clients, ["codex", "claude"]);
    }

    #[test]
    fn only_selected_resolved_nonempty_values_are_admitted() {
        assert!(validate("API_KEY", |_| Some("fixture".into())).is_ok());
        for value in [
            None,
            Some(OsString::from("")),
            Some(OsString::from("${fixture.config.API_KEY}")),
        ] {
            assert!(validate("API_KEY", |_| value.clone()).is_err());
        }
        for invalid in [
            "",
            "API_KEY,API_KEY",
            "API-KEY",
            "lowercase",
            "1KEY",
            "API_KEY,",
        ] {
            assert!(names(invalid).is_err());
        }
    }
}
