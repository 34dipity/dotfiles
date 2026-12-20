//! The reply check for commands that the user pastes into Nushell.

use crate::lint_hook::{SyntaxRejected, shell_syntax_tree};
use crate::nushell_rules::{Form, Node, advice, handed_over, misread};
use anyhow::{Context, Result};
use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag, TagEnd};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;

const CONFIGURATION: &str = ".config/nushell/config.nu";
const SUMMARY: &str = "The user pastes a shell block into Nushell.\nRewrite the command, or wrap it in `bash -c '...'`.\nPut Nushell syntax in a `nu` block, and start a script listing with its shebang line.";

struct Block {
    line: usize,
    text: String,
}

fn blocks(reply: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut open: Option<(String, Block)> = None;
    let mut quotes = 0_usize;
    for (event, range) in Parser::new(reply).into_offset_iter() {
        match event {
            Event::Start(Tag::BlockQuote(_)) => quotes += 1,
            Event::End(TagEnd::BlockQuote(_)) => quotes = quotes.saturating_sub(1),
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(information))) if quotes == 0 => {
                let language = information.split_whitespace().next().unwrap_or_default();
                let before = reply.get(..range.start).unwrap_or_default();
                let block = Block {
                    line: before.matches('\n').count() + 1,
                    text: String::new(),
                };
                open = Some((language.to_ascii_lowercase(), block));
            }
            Event::Text(text) => {
                if let Some((_, block)) = &mut open {
                    block.text.push_str(&text);
                }
            }
            Event::End(TagEnd::CodeBlock) => {
                if let Some((language, block)) = open.take()
                    && handed_over(&language, &block.text)
                {
                    blocks.push(block);
                }
            }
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
    verbatim: Vec<std::ops::Range<usize>>,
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
            "SglQuoted" => self
                .verbatim
                .push(number(node, "Pos", "Offset")?..number(node, "End", "Offset")?),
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
                if fields.contains_key("Hash") {
                    self.verbatim
                        .push(number(node, "Pos", "Offset")?..number(node, "End", "Offset")?);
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

    fn joins(&mut self, text: &str) {
        let mut offset = 0;
        for (index, line) in text.split_inclusive('\n').enumerate() {
            let end = offset + line.trim_end_matches('\n').len();
            if text.get(..end).is_some_and(|before| before.ends_with('\\'))
                && !self.verbatim.iter().any(|range| range.contains(&(end - 1)))
            {
                self.record(index + 1, Node::LineJoin);
            }
            offset += line.len();
        }
    }
}

fn forms(text: &str) -> Result<BTreeSet<(usize, Form)>> {
    let mut reading = Reading::default();
    reading.walk(&serde_json::from_str(&shell_syntax_tree(text)?)?, false)?;
    reading.joins(text);
    Ok(reading.forms)
}

/// The corrections for the shell blocks of a reply on a host whose user works in Nushell.
/// A host that can't run the pinned parser reports that on standard error and refuses nothing for it.
#[must_use]
pub fn reasons(home: &Path, reply: &str) -> Vec<String> {
    if !home.join(CONFIGURATION).is_file() {
        return Vec::new();
    }
    let mut reasons = Vec::new();
    for block in blocks(reply) {
        match forms(&block.text) {
            Ok(forms) => reasons.extend(forms.into_iter().map(|(line, form)| {
                let line = block.line + line;
                format!("Reply line {line}: Nushell.{form:?}: {}", advice(form))
            })),
            Err(error) if error.is::<SyntaxRejected>() => {}
            Err(error) => eprintln!("dotfiles: the Nushell reply check is unavailable: {error:#}"),
        }
    }
    if !reasons.is_empty() {
        reasons.push(SUMMARY.to_owned());
    }
    reasons
}
