//! Persistent agent memory stays off in every managed client.
//! A profile that renders a client's instruction file must also render that client's settings with every memory switch off.

use crate::profile_rules::{MEMORY_SWITCHES_PROVED, Memory, memory_off};
use anyhow::{Context, Result};
use serde_json::Value;

const CODEX_SWITCHES: [&str; 5] = [
    "features.memories",
    "features.external_agent_memory_import",
    "features.chronicle",
    "memories.generate_memories",
    "memories.use_memories",
];

const _: () = assert!(CODEX_SWITCHES.len() <= MEMORY_SWITCHES_PROVED);

#[derive(Clone, Copy)]
enum Client {
    Claude,
    Codex,
}

impl Client {
    const ALL: [Self; 2] = [Self::Claude, Self::Codex];

    fn instructions(self) -> &'static str {
        match self {
            Self::Claude => ".claude/CLAUDE.md",
            Self::Codex => ".codex/AGENTS.md",
        }
    }

    fn settings(self) -> &'static str {
        match self {
            Self::Claude => ".claude/settings.json",
            Self::Codex => ".codex/config.toml",
        }
    }

    fn switches(self, contents: &str) -> Result<Vec<(String, Memory)>> {
        Ok(match self {
            Self::Claude => {
                let value: Value = serde_json::from_str(contents)?;
                vec![(
                    "autoMemoryEnabled".into(),
                    flag(value.get("autoMemoryEnabled")),
                )]
            }
            Self::Codex => {
                let value: toml::Table = toml::from_str(contents)?;
                CODEX_SWITCHES
                    .iter()
                    .map(|path| {
                        let (table, key) = path.split_once('.').unwrap_or_default();
                        let setting = value
                            .get(table)
                            .and_then(|table| table.get(key))
                            .and_then(toml::Value::as_bool);
                        ((*path).into(), flag(setting.map(Value::Bool).as_ref()))
                    })
                    .collect()
            }
        })
    }
}

fn flag(value: Option<&Value>) -> Memory {
    match value.and_then(Value::as_bool) {
        Some(false) => Memory::Disabled,
        Some(true) => Memory::Enabled,
        None => Memory::Unset,
    }
}

/// The memory switches a rendered profile leaves on or unset, from a `chezmoi dump` of its files.
///
/// # Errors
///
/// Returns an error when it can't parse a rendered client settings file.
pub fn violations(dump: &Value) -> Result<Vec<String>> {
    let mut found = Vec::new();
    for client in Client::ALL {
        if dump.get(client.instructions()).is_none() {
            continue;
        }
        let Some(contents) = dump
            .get(client.settings())
            .and_then(|entry| entry["contents"].as_str())
        else {
            found.push(format!(
                "{} is not rendered, so the client keeps its default memory",
                client.settings()
            ));
            continue;
        };
        let switches = client
            .switches(contents)
            .with_context(|| format!("parse rendered {}", client.settings()))?;
        let states: Vec<_> = switches.iter().map(|(_, state)| *state).collect();
        if !memory_off(&states) {
            found.extend(
                switches
                    .into_iter()
                    .filter(|(_, state)| *state != Memory::Disabled)
                    .map(|(name, state)| format!("{}: {name} is {state:?}", client.settings())),
            );
        }
    }
    Ok(found)
}

/// A host settings file in which the client turned every memory switch back on, for checking that a `modify_` rendering turns it off again.
/// Any other target comes back unchanged.
///
/// # Errors
///
/// Returns an error when the Claude settings hold something other than a JSON object.
/// It also fails when the Codex settings don't parse as TOML or hold a switch section other than a table.
pub fn reenabled(target: &str, contents: &str) -> Result<String> {
    if target == Client::Claude.settings() {
        let mut value: Value = serde_json::from_str(contents)?;
        value
            .as_object_mut()
            .with_context(|| format!("{target} is not a JSON object"))?
            .insert("autoMemoryEnabled".into(), Value::Bool(true));
        Ok(value.to_string())
    } else if target == Client::Codex.settings() {
        let mut value: toml::Table = toml::from_str(contents)?;
        for path in CODEX_SWITCHES {
            let (table, key) = path.split_once('.').unwrap_or_default();
            value
                .entry(table)
                .or_insert_with(|| toml::Value::Table(toml::Table::new()))
                .as_table_mut()
                .with_context(|| format!("{target}: {table} is not a table"))?
                .insert(key.into(), toml::Value::Boolean(true));
        }
        Ok(toml::to_string(&value)?)
    } else {
        Ok(contents.to_owned())
    }
}

/// The refusal for a profile whose rendering leaves the listed memory switches on or unset.
#[must_use]
pub fn refusal(profile: &str, found: &[String]) -> String {
    format!(
        "{profile} profile lets an agent client keep persistent memory: {found:?}\nDisable each listed switch in that client's profile template, set over the host file in a modify_ template, as docs/agent-memory-migration.md describes, then run `just profiles`"
    )
}
