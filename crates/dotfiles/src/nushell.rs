//! The reply check for commands that the user pastes into Nushell.

use crate::lint_hook::shell_syntax_tree;
use anyhow::Result;
use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag, TagEnd};
use serde_json::Value;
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

fn expansions(node: &Value, lines: &mut Vec<u64>) {
    if let Some("ParamExp" | "ArithmExp") = node.get("Type").and_then(Value::as_str) {
        lines.extend(node.pointer("/Pos/Line").and_then(Value::as_u64));
    }
    match node {
        Value::Object(fields) => fields.values().for_each(|value| expansions(value, lines)),
        Value::Array(nodes) => nodes.iter().for_each(|node| expansions(node, lines)),
        _ => {}
    }
}

fn lines(text: &str) -> Result<Vec<u64>> {
    let mut lines = Vec::new();
    expansions(
        &serde_json::from_str(&shell_syntax_tree(text)?)?,
        &mut lines,
    );
    Ok(lines)
}

/// The corrections for the shell blocks of a reply on a host whose user works in Nushell.
#[must_use]
pub fn reasons(home: &Path, reply: &str) -> Vec<String> {
    if !home.join(CONFIGURATION).is_file() {
        return Vec::new();
    }
    let mut reasons = Vec::new();
    for block in blocks(reply) {
        for line in lines(&block.text).unwrap_or_default() {
            let line = block.line as u64 + line;
            reasons.push(format!("Reply line {line}: Nushell.Expansion: Nushell refuses `$NAME` and leaves it as text inside double quotes, so write the value."));
        }
    }
    reasons
}
