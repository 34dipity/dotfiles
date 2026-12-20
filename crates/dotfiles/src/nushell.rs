//! The reply check for commands that the user pastes into Nushell.

use crate::lint_hook::shell_syntax_tree;
use anyhow::{Context, Result};
use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag, TagEnd};
use rules::nushell_rules::{Form, Node, advice, misread};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;

const CONFIGURATION: &str = ".config/nushell/config.nu";

struct Block {
    line: usize,
    text: String,
}

fn blocks(reply: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut open: Option<Block> = None;
    for (event, range) in Parser::new(reply).into_offset_iter() {
        match event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(information)))
                if matches!(&*information, "sh" | "bash" | "zsh" | "shell") =>
            {
                let before = reply.get(..range.start).unwrap_or_default();
                open = Some(Block {
                    line: before.matches('\n').count() + 1,
                    text: String::new(),
                });
            }
            Event::Text(text) => {
                if let Some(block) = &mut open {
                    block.text.push_str(&text);
                }
            }
            Event::End(TagEnd::CodeBlock) => blocks.extend(open.take()),
            _ => {}
        }
    }
    blocks
}

fn number(node: &Value, position: &str, field: &str) -> Result<usize> {
    let value = node
        .get(position)
        .and_then(|position| position.get(field))
        .and_then(Value::as_u64)
        .with_context(|| format!("shell syntax node has no {position} {field}"))?;
    Ok(usize::try_from(value)?)
}

fn literal(word: &Value) -> &str {
    match word
        .get("Parts")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
    {
        Some([part]) => part.get("Value").and_then(Value::as_str),
        _ => None,
    }
    .unwrap_or_default()
}

#[derive(Default)]
struct Reading {
    forms: BTreeSet<(usize, Form)>,
}

impl Reading {
    fn record(&mut self, line: usize, node: Node<'_>) {
        self.forms.extend(misread(node).map(|form| (line, form)));
    }

    fn typed(&mut self, node: &Value, kind: &str, quoted: bool) -> Result<()> {
        let line = number(node, "Pos", "Line")?;
        let text = |name| node.get(name).and_then(Value::as_str).unwrap_or_default();
        self.record(
            line,
            Node::Syntax {
                kind,
                operator: text("Op"),
            },
        );
        match kind {
            "Lit" if !quoted => self.record(line, Node::Unquoted(text("Value"))),
            "CallExpr" => {
                let words: Vec<&str> = node
                    .get("Args")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .map(literal)
                    .collect();
                self.record(
                    line,
                    match words.split_first() {
                        Some((name, arguments)) => Node::Call { name, arguments },
                        None => Node::Assignment,
                    },
                );
            }
            _ => {}
        }
        Ok(())
    }

    fn walk(&mut self, node: &Value, quoted: bool) -> Result<()> {
        match node {
            Value::Object(fields) => {
                let kind = fields.get("Type").and_then(Value::as_str);
                if let Some(kind) = kind {
                    self.typed(node, kind, quoted)?;
                }
                if fields.contains_key("OpPos") && fields.contains_key("Word") {
                    self.record(number(node, "Pos", "Line")?, Node::Redirection);
                }
                if fields.get("Background") == Some(&Value::Bool(true)) {
                    self.record(number(node, "Pos", "Line")?, Node::Background);
                }
                for value in fields.values() {
                    self.walk(value, kind == Some("DblQuoted"))?;
                }
            }
            Value::Array(nodes) => {
                for node in nodes {
                    self.walk(node, quoted)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
}

fn forms(text: &str) -> Result<BTreeSet<(usize, Form)>> {
    let mut reading = Reading::default();
    reading.walk(&serde_json::from_str(&shell_syntax_tree(text)?)?, false)?;
    Ok(reading.forms)
}

/// The corrections for the shell blocks of a reply on a host whose user works in Nushell.
#[must_use]
pub fn reasons(home: &Path, reply: &str) -> Vec<String> {
    if !home.join(CONFIGURATION).is_file() {
        return Vec::new();
    }
    let mut reasons = Vec::new();
    for block in blocks(reply) {
        for (line, form) in forms(&block.text).unwrap_or_default() {
            let line = block.line + line;
            reasons.push(format!(
                "Reply line {line}: Nushell.{form:?}: {}",
                advice(form)
            ));
        }
    }
    reasons
}
