//! The reply check for commands that the user pastes into Nushell.

use crate::lint_hook::shell_syntax_tree;
use anyhow::Result;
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

fn walk(node: &Value, forms: &mut BTreeSet<(u64, Form)>) {
    let text = |name| node.get(name).and_then(Value::as_str).unwrap_or_default();
    let line = node.pointer("/Pos/Line").and_then(Value::as_u64);
    let syntax = Node::Syntax {
        kind: text("Type"),
        operator: text("Op"),
    };
    forms.extend(line.zip(misread(syntax)));
    match node {
        Value::Object(fields) => fields.values().for_each(|value| walk(value, forms)),
        Value::Array(nodes) => nodes.iter().for_each(|node| walk(node, forms)),
        _ => {}
    }
}

fn forms(text: &str) -> Result<BTreeSet<(u64, Form)>> {
    let mut forms = BTreeSet::new();
    walk(
        &serde_json::from_str(&shell_syntax_tree(text)?)?,
        &mut forms,
    );
    Ok(forms)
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
            let line = block.line as u64 + line;
            reasons.push(format!(
                "Reply line {line}: Nushell.{form:?}: {}",
                advice(form)
            ));
        }
    }
    reasons
}
