//! Shared terminology and Japanese reference policy for prose and answer evidence.

use crate::copyedit::{Annotation, Diagnostic, Language, Segment, Severity};
use anyhow::{Result, ensure};
use html5ever::tendril::TendrilSink;
use markup5ever_rcdom::{Handle, NodeData, RcDom};
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use rules::directive_rules::is_directive;
use rules::editorial_rules::{Context, Layout, layout_review};
use serde::Deserialize;
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::ops::Range;

const POLICY: &str = include_str!("../../../home/dot_config/prose/house.toml");
const SCHEMA: u32 = 1;
const MAX_POLICY_BYTES: usize = 65_536;
const MAX_TERMS: usize = 128;
const MAX_FORM_CHARACTERS: usize = 128;
pub const DEMONSTRATIVE: &str = "House.JapaneseDemonstrative";
pub const TERMINOLOGY: &str = "House.TechnicalTerm";
pub const LIST: &str = "House.List";
pub const TABLE: &str = "House.Table";
pub const HIDDEN_COMMENT: &str = "House.HiddenComment";
const MAX_LAYOUT_BYTES: usize = 1_048_576;

/// Checks authored Markdown and HTML layout and hidden comments while preserving code, metadata, quotations, and one-line directives.
///
/// # Errors
///
/// Refuses a source beyond the document size limit.
pub fn layout_findings(path: &str, source: &str) -> Result<Vec<Diagnostic>> {
    ensure!(
        source.len() <= MAX_LAYOUT_BYTES,
        "prose layout exceeds its size limit"
    );
    let options = Options::ENABLE_TABLES | Options::ENABLE_YAML_STYLE_METADATA_BLOCKS;
    let mut events = Vec::new();
    let mut metadata = false;
    let mut quotes = 0_usize;
    let mut locations = Vec::new();
    let mut html = Vec::new();
    let mut html_start = None;
    for (event, range) in Parser::new_ext(source, options).into_offset_iter() {
        match &event {
            Event::Start(Tag::MetadataBlock(_)) => metadata = true,
            Event::End(TagEnd::MetadataBlock(_)) => metadata = false,
            _ if metadata => continue,
            Event::Start(Tag::BlockQuote(_)) => quotes += 1,
            Event::End(TagEnd::BlockQuote(_)) => quotes = quotes.saturating_sub(1),
            Event::Start(Tag::List(_)) if quotes == 0 => {
                locations.push((Layout::List, range.start));
            }
            Event::Start(Tag::Table(_)) if quotes == 0 => {
                locations.push((Layout::Table, range.start));
            }
            Event::Html(_) | Event::InlineHtml(_) => {
                html_start = html_start.or((quotes == 0).then_some(range.start));
                html.push(range.clone());
            }
            _ => {}
        }
        if !matches!(
            event,
            Event::Start(Tag::MetadataBlock(_)) | Event::End(TagEnd::MetadataBlock(_))
        ) {
            events.push(event);
        }
    }
    let mut rendered = String::new();
    pulldown_cmark::html::push_html(&mut rendered, events.into_iter());
    let document =
        html5ever::parse_document(RcDom::default(), html5ever::ParseOpts::default()).one(rendered);
    let mut layouts = Vec::new();
    let mut hidden = Vec::new();
    let mut pending = vec![(document.document.clone(), Context::Authored)];
    while let Some((node, inherited)) = pending.pop() {
        let name = match &node.data {
            NodeData::Element { name, .. } => name.local.as_ref(),
            _ => "",
        };
        let context = if inherited == Context::Quotation
            || matches!(name, "blockquote" | "pre" | "code" | "script" | "style")
        {
            Context::Quotation
        } else {
            Context::Authored
        };
        let layout = match name {
            "ul" | "ol" | "dl" => Layout::List,
            "table" => Layout::Table,
            _ => Layout::Flow,
        };
        if layout_review(context, layout) && !layouts.contains(&layout) {
            layouts.push(layout);
        }
        if let NodeData::Comment { contents } = &node.data {
            let note = context == Context::Authored && !machine_comment(contents);
            hidden.push((String::from(&**contents), note));
        }
        pending.extend(child_nodes(&node).into_iter().map(|child| (child, context)));
    }
    let first = |start: usize| {
        start
            ..start
                + source
                    .get(start..)
                    .and_then(|text| text.chars().next())
                    .map_or(0, char::len_utf8)
    };
    let fallback = first(html_start.unwrap_or_default());
    let hidden = comment_spans(source, &html, &hidden, fallback);
    let findings = layouts.into_iter().filter_map(|layout| {
        let start = locations.iter().find(|(candidate, _)| *candidate == layout)
            .map_or_else(|| html_start.unwrap_or_default(), |(_, start)| *start);
        let (rule, message) = match layout {
            Layout::List => (LIST, "Use connected paragraphs or a diagram of the actual relationships instead of a bulleted or numbered list."),
            Layout::Table => (TABLE, "Express the comparison in connected prose or a suitable diagram instead of a table."),
            Layout::Flow => return None,
        };
        Some((first(start), rule, message))
    }).chain(hidden.into_iter().map(|span| (span, HIDDEN_COMMENT, "Write the note as visible prose or delete it instead of hiding it in an HTML comment.")));
    Ok(Diagnostic::sources(
        path,
        source,
        Severity::Error,
        "pulldown-cmark+html5ever",
        findings,
    ))
}

/// The child nodes of a node, including the contents of a `template` element, which the parser keeps apart from its children.
fn child_nodes(node: &Handle) -> Vec<Handle> {
    let mut children = node.children.borrow().clone();
    if let NodeData::Element {
        template_contents, ..
    } = &node.data
        && let Some(contents) = template_contents.borrow().clone()
    {
        children.push(contents);
    }
    children
}

/// Whether a comment holds one line with a machine directive or an SPDX license or copyright tag rather than a note for readers.
fn machine_comment(contents: &str) -> bool {
    let line = contents.trim();
    let tagged = ["SPDX-License-Identifier:", "SPDX-FileCopyrightText:"]
        .iter()
        .any(|tag| {
            line.strip_prefix(tag)
                .is_some_and(|value| !value.trim().is_empty())
        });
    !contents.contains(['\n', '\r']) && (is_directive(line.as_bytes()) || tagged)
}

/// The source span of each hidden note, which pairs every parsed comment with the next comment of the same contents in the HTML events.
/// The parse visits comments in reverse document order, and each span covers the whole comment so an edit baseline can match it by its text.
fn comment_spans(
    source: &str,
    html: &[Range<usize>],
    comments: &[(String, bool)],
    fallback: Range<usize>,
) -> Vec<Range<usize>> {
    let mut occurrences = comment_tokens(source, html);
    let mut spans: Vec<_> = (comments.iter().rev())
        .filter_map(|(contents, note)| {
            let span = occurrences.get_mut(contents).and_then(VecDeque::pop_front);
            note.then(|| span.unwrap_or_else(|| fallback.clone()))
        })
        .collect();
    spans.sort_unstable_by_key(|span| span.start);
    spans
}

const OPEN: &str = "<!--";
const DASHES: &str = "--";
const DOCTYPE: &str = "doctype";
const RAW_ELEMENTS: &[&str] = &[
    "script", "style", "textarea", "title", "xmp", "iframe", "noembed", "noframes", "noscript",
];

/// The tokenizer state that HTML events share.
/// A tag holds the raw text element it opens, its open quote, and whether an attribute value comes next.
#[derive(Clone, Copy)]
enum Scan {
    Data,
    Tag(Option<&'static str>, Option<u8>, bool),
    Raw(&'static str),
}

/// The comments that the HTML tokenizer reads in the HTML events, keyed by their parsed contents with their source spans in order.
/// The scan follows tags, quoted attribute values, and raw text elements, so a marker inside them opens no comment.
fn comment_tokens(source: &str, html: &[Range<usize>]) -> HashMap<String, VecDeque<Range<usize>>> {
    let mut tokens = HashMap::<String, VecDeque<Range<usize>>>::new();
    let (mut scan, mut cursor) = (Scan::Data, 0);
    let named = |byte: &u8| !byte.is_ascii_whitespace() && !matches!(byte, b'/' | b'>');
    for range in html {
        let mut at = range.start.max(cursor);
        while at < range.end {
            (scan, at) = match scan {
                Scan::Data => {
                    let Some(offset) = source[at..range.end].find('<') else {
                        break;
                    };
                    let start = at + offset;
                    let rest = &source[start + 1..];
                    let letter = |text: &str| text.starts_with(|c: char| c.is_ascii_alphabetic());
                    if let Some((contents, end)) = comment_at(source, start) {
                        let entry = tokens.entry(parsed_newlines(contents));
                        entry.or_default().push_back(start..end);
                        (Scan::Data, end)
                    } else if letter(rest) {
                        let name = rest.bytes().take_while(named).count();
                        let tag = rest[..name].to_ascii_lowercase();
                        let raw = RAW_ELEMENTS.iter().copied().find(|raw| *raw == tag);
                        (Scan::Tag(raw, None, false), start + 1 + name)
                    } else if rest.strip_prefix('/').is_some_and(letter) {
                        (Scan::Tag(None, None, false), start + 2)
                    } else {
                        (Scan::Data, start + 1)
                    }
                }
                Scan::Tag(raw, quote, value) => {
                    let byte = source.as_bytes()[at];
                    let equals = byte == b'=' || (value && byte.is_ascii_whitespace());
                    let next = match (quote, byte) {
                        (Some(open), _) => Scan::Tag(raw, (byte != open).then_some(open), false),
                        (None, b'>') => raw.map_or(Scan::Data, Scan::Raw),
                        (None, b'"' | b'\'') if value => Scan::Tag(raw, Some(byte), false),
                        (None, _) => Scan::Tag(raw, None, equals),
                    };
                    (next, at + 1)
                }
                Scan::Raw(name) => {
                    let end = source[at..range.end]
                        .match_indices("</")
                        .find_map(|(offset, _)| {
                            let from = at + offset + 2;
                            let after = from + name.len();
                            let word = source.get(from..after)?;
                            let closed = !source.as_bytes().get(after).is_some_and(named);
                            (word.eq_ignore_ascii_case(name) && closed).then_some(after)
                        });
                    end.map_or((scan, range.end), |end| (Scan::Tag(None, None, false), end))
                }
            };
        }
        cursor = cursor.max(at);
    }
    tokens
}

/// The contents and end offset of the comment that opens at `start`, including the bogus comments that `<!`, `<?`, and `</` open.
fn comment_at(source: &str, start: usize) -> Option<(&str, usize)> {
    let rest = &source[start + 1..];
    let doctype = rest
        .get(1..=DOCTYPE.len())
        .is_some_and(|word| word.eq_ignore_ascii_case(DOCTYPE));
    let from = match rest.as_bytes() {
        [b'!', b'-', b'-', ..] => return Some(comment_end(source, start + OPEN.len())),
        [b'!', ..] if !doctype => start + 2,
        [b'?', ..] => start + 1,
        [b'/', next, ..] if !next.is_ascii_alphabetic() && *next != b'>' => start + 2,
        _ => return None,
    };
    let rest = &source[from..];
    let end = rest.find('>');
    Some(end.map_or((rest, source.len()), |length| {
        (&rest[..length], from + length + 1)
    }))
}

/// The contents and end offset of the comment whose contents begin at `from`, with the abrupt, bang, and end-of-file endings that the HTML tokenizer accepts.
/// One forward scan stops at the first accepted ending, so a document of many comments costs one pass.
fn comment_end(source: &str, from: usize) -> (&str, usize) {
    let rest = &source[from..];
    if let Some(abrupt) = ["->", ">"].iter().find(|close| rest.starts_with(**close)) {
        return ("", from + abrupt.len());
    }
    let mut at = 0;
    while let Some(offset) = rest[at..].find(DASHES) {
        let dashes = at + offset;
        let after = dashes + DASHES.len();
        if let Some(close) = [">", "!>"]
            .iter()
            .find(|close| rest[after..].starts_with(**close))
        {
            return (&rest[..dashes], from + after + close.len());
        }
        at = dashes + 1;
    }
    (rest, source.len())
}

/// The text as the HTML parser reads it, after its input stream turns each carriage return into a line feed.
fn parsed_newlines(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    schema_version: u32,
    standard: String,
    edition: String,
    japanese: Japanese,
    term: Vec<Term>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Japanese {
    demonstratives: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Term {
    preferred: String,
    aliases: Vec<String>,
    source: String,
}

impl Policy {
    /// Reads the bounded terminology schema and refuses ambiguous or unsourced forms.
    ///
    /// # Errors
    ///
    /// Refuses unknown fields, unsupported versions, empty data, duplicate aliases, and invalid source identities.
    pub fn parse(source: &str) -> Result<Self> {
        ensure!(
            source.len() <= MAX_POLICY_BYTES,
            "house policy exceeds its size limit"
        );
        let policy: Self = toml::from_str(source)?;
        ensure!(
            policy.schema_version == SCHEMA
                && policy.standard.starts_with("https://")
                && !policy.edition.trim().is_empty(),
            "house policy needs its supported schema and identified standard"
        );
        ensure!(
            !policy.term.is_empty()
                && policy.term.len() <= MAX_TERMS
                && !policy.japanese.demonstratives.is_empty(),
            "house policy has empty or excessive coverage"
        );
        let mut forms = BTreeSet::new();
        for form in &policy.japanese.demonstratives {
            ensure!(
                valid_form(form) && forms.insert(form.as_str()),
                "invalid or duplicate Japanese demonstrative"
            );
        }
        let preferred: BTreeSet<_> = policy
            .term
            .iter()
            .map(|term| term.preferred.as_str())
            .collect();
        ensure!(
            preferred.len() == policy.term.len(),
            "duplicate preferred technical term"
        );
        let mut aliases = BTreeSet::new();
        for term in &policy.term {
            ensure!(
                valid_form(&term.preferred)
                    && term.source.starts_with("https://")
                    && !term.aliases.is_empty(),
                "technical term needs a preferred form, source, and aliases"
            );
            for alias in &term.aliases {
                ensure!(
                    valid_form(alias)
                        && !preferred.contains(alias.as_str())
                        && aliases.insert(alias.as_str()),
                    "technical aliases must be unique and cannot reject a preferred form"
                );
            }
        }
        Ok(policy)
    }

    pub(crate) fn embedded() -> Result<Self> {
        Self::parse(POLICY)
    }

    pub(crate) fn configured(bundle: &crate::Bundle) -> Result<Self> {
        let configured = std::fs::read_to_string(bundle.config.join("house.toml"))?;
        ensure!(
            configured.replace("\r\n", "\n") == POLICY.replace("\r\n", "\n"),
            "shared house policy differs from the checker build; install matching prose and dotfiles tools"
        );
        Self::embedded()
    }

    fn candidate(&self, segment: &Segment) -> bool {
        !segment.quoted
            && japanese(&segment.text)
            && (self
                .japanese
                .demonstratives
                .iter()
                .any(|word| segment.text.contains(word))
                || self
                    .term
                    .iter()
                    .flat_map(|term| &term.aliases)
                    .any(|alias| segment.text.contains(alias)))
    }

    /// Checks validated word boundaries and grammatical roles without editing literal source material.
    ///
    /// # Errors
    ///
    /// Refuses invalid annotations and projected spans before producing a source diagnostic.
    pub fn findings(
        &self,
        language: Language,
        segment: &Segment,
        annotation: &Annotation,
        source: &str,
    ) -> Result<Vec<Diagnostic>> {
        annotation.validate(segment)?;
        let applies = language == Language::Japanese && japanese(&segment.text);
        let mut findings = Vec::new();
        let mut covered = 0;
        for token in &annotation.tokens {
            if token.start < covered {
                continue;
            }
            let demonstrative = self.japanese.demonstratives.contains(&token.text)
                && (matches!(token.pos.as_str(), "DET" | "PRON" | "ADV" | "INTJ")
                    || matches!(token.tag.as_str(), "連体詞" | "代名詞")
                    || matches!(token.text.as_str(), "そのまま" | "それぞれ"));
            let term = self
                .term
                .iter()
                .flat_map(|term| term.aliases.iter().map(move |alias| (alias, term)))
                .filter(|(alias, _)| {
                    let length = alias.chars().count();
                    segment
                        .text
                        .chars()
                        .skip(token.start)
                        .take(length)
                        .eq(alias.chars())
                        && annotation
                            .tokens
                            .iter()
                            .any(|end| end.end == token.start + length)
                })
                .max_by_key(|(alias, _)| alias.chars().count());
            let violation = rules::copyedit_rules::house_style_violation(
                applies,
                segment.quoted,
                demonstrative || term.is_some(),
            );
            if !violation {
                continue;
            }
            let (end, rule, message) = if let Some((alias, term)) = term {
                (
                    token.start + alias.chars().count(),
                    TERMINOLOGY,
                    format!(
                        "Use the shared technical term {:?} instead of {:?}; preserve a literal API, UI label, or source quotation explicitly.",
                        term.preferred, alias
                    ),
                )
            } else {
                (token.end, DEMONSTRATIVE, "Name the concrete object, operation, or condition instead of using a Japanese demonstrative.".to_owned())
            };
            covered = end;
            let span = segment.source_span(token.start, end)?;
            ensure!(
                source.get(span.clone()).is_some(),
                "house diagnostic span is outside its source"
            );
            findings.push(Diagnostic::source(
                &segment.path,
                source,
                span,
                rule,
                Severity::Error,
                "shared-house-policy+spacy",
                &message,
            ));
        }
        Ok(findings)
    }
}

fn valid_form(value: &str) -> bool {
    !value.trim().is_empty()
        && value.trim() == value
        && value.chars().count() <= MAX_FORM_CHARACTERS
        && !value.chars().any(char::is_control)
}

fn japanese(text: &str) -> bool {
    text.chars().any(|character| matches!(character, '\u{3040}'..='\u{30ff}' | '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}'))
}

/// Checks the shared policy before a prose or answer gate can accept authored text.
///
/// # Errors
///
/// Refuses invalid policy, source projection, unavailable native analysis, and incomplete annotations.
pub fn check(
    path: &str,
    source: &str,
    bundle: impl FnOnce() -> Result<crate::Bundle>,
) -> Result<Vec<Diagnostic>> {
    let mut layout = layout_findings(path, source)?;
    let policy = Policy::embedded()?;
    let projected = crate::copyedit::project_visible(path, source)?;
    let applicable = projected.iter().any(|segment| {
        !segment.quoted
            && (segment
                .text
                .chars()
                .any(|character| matches!(character, '\u{3040}'..='\u{30ff}'))
                || policy.candidate(segment))
    });
    if !applicable {
        return Ok(layout);
    }
    let bundle = bundle()?;
    let policy = Policy::configured(&bundle)?;
    let (_, findings) = crate::copyedit::check_house_style(
        &bundle,
        Language::Japanese,
        &[crate::copyedit::Document {
            path: path.to_owned(),
            text: source.to_owned(),
        }],
    )?;
    layout.extend(findings);
    let mut findings = layout;
    let segments: Vec<_> = projected
        .into_iter()
        .filter(|segment| policy.candidate(segment))
        .collect();
    if segments.is_empty() {
        return Ok(findings);
    }
    let nlp = crate::copyedit::analyze_house(&bundle, Language::Japanese, &segments)?;
    for (segment, annotation) in segments.iter().zip(&nlp.annotations) {
        findings.extend(policy.findings(Language::Japanese, segment, annotation, source)?);
    }
    Ok(findings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_parsing_rejects_authored_lists_and_tables_and_preserves_literal_forms() -> Result<()>
    {
        for (source, expected) in [
            ("A paragraph.\n\n- An item.\n", LIST),
            ("A paragraph.\n\n1. An item.\n", LIST),
            ("| Name | Value |\n| --- | --- |\n| A | B |\n", TABLE),
            ("<UL><LI>An item.</LI></UL>", LIST),
            ("<dl><dt>Name</dt><dd>Value</dd></dl>", LIST),
            ("<table><tr><td>A</td></tr></table>", TABLE),
        ] {
            let findings = layout_findings("fixture.md", source)?;
            assert!(
                findings.iter().any(|finding| finding.rule == expected),
                "{source}: {findings:?}"
            );
        }
        for source in [
            "A paragraph with `- a marker` and `| a separator |`.\n",
            "```md\n- A literal item.\n\n| A | B |\n| - | - |\n```\n",
            "> - A quoted item.\n>\n> | A | B |\n> | - | - |\n",
            "<blockquote><ul><li>A quoted item.</li></ul></blockquote>",
            "<pre><code><ul><li>A literal item.</li></ul></code></pre>",
            "<script>const literal = '<ul><li>Literal</li></ul>';</script>",
            "&lt;ul&gt;A literal tag.&lt;/ul&gt;",
            "---\ntitle: Literal metadata\nitems:\n  - A metadata item\n---\n\nA paragraph.\n",
        ] {
            assert!(
                layout_findings("fixture.md", source)?.is_empty(),
                "{source}"
            );
        }
        assert!(layout_findings("large.md", &"x".repeat(MAX_LAYOUT_BYTES + 1)).is_err());
        Ok(())
    }

    #[test]
    fn layout_parsing_refuses_hidden_comments_and_keeps_directives_and_literals() -> Result<()> {
        for source in [
            "A paragraph.\n\n<!-- 再検証 2026-12-18: checked the card. -->\n",
            "Visible text <!-- an inline note --> continues.\n",
            "<!--\nA note\nacross lines.\n-->\n",
            "<details>\n<!-- A note inside HTML. -->\n</details>\n",
            "<!-- vale off -->\n",
            "<!-- <ul><li>A comment.</li></ul> -->",
            "<template><!-- A note inside a template. --></template>",
            "<!-- SPDX-Note: check the card later. -->\n",
            "<!-- SPDX-License-Identifier: MIT\nCheck the card later. -->\n",
            "<!--\nSPDX-License-Identifier: MIT\n-->\n",
            "<!--\r\nprettier-ignore\r\n-->\r\n",
        ] {
            let rules: Vec<_> = layout_findings("fixture.md", source)?
                .into_iter()
                .map(|finding| finding.rule)
                .collect();
            assert_eq!(rules, ["House.HiddenComment"], "{source}");
        }
        let lines: Vec<_> = layout_findings(
            "fixture.md",
            "<!-- A note. -->\n\n```html\n<!-- A note. -->\n```\n\n<!-- A note. -->\n",
        )?
        .into_iter()
        .map(|finding| (finding.rule, finding.line))
        .collect();
        assert_eq!(
            lines,
            [
                ("House.HiddenComment".into(), 1),
                ("House.HiddenComment".into(), 7)
            ]
        );
        for source in [
            "<blockquote><!-- A note. --></blockquote>\n\n<!-- A note. -->\n",
            "> <!-- A note. -->\n\n<!-- A note. -->\n",
            "<p>Visible.</p>\r\n\r\n<!--\r\nA note\r\n-->\r\n",
            "<p>Visible.</p>\n\n<!-- A note. --!>\n",
            "<p title=\"<!-- A note. -->\">Visible.</p>\n\n<!-- A note. -->\n",
            "<script>let a = '<!-- A note. -->';</script>\n\n<!-- A note. -->\n",
            "<script>let a = '</scripture><!-- A note. -->';</script>\n\n<!-- A note. -->\n",
            "<p>Visible.</p>\n\n<title-card><!-- A note. --></title-card>\n",
            "<p>Visible.</p>\n\n<!-- A note.\n",
            "<p>Visible.</p>\n\n<?note?>\n",
            "<p>Visible.</p>\n\n<!note>\n",
        ] {
            let lines: Vec<_> = layout_findings("fixture.md", source)?
                .into_iter()
                .map(|finding| finding.line)
                .collect();
            assert_eq!(lines, [3], "{source}");
        }
        let repeated = "<!-- A note. -->\n\n".repeat(2000);
        assert_eq!(layout_findings("fixture.md", &repeated)?.len(), 2000);
        let scripts = "<script></script>".repeat(20_000) + "\n\n<!-- A note. -->\n";
        assert_eq!(layout_findings("fixture.md", &scripts)?[0].line, 3);
        for source in [
            "<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->\n",
            "<!-- SPDX-FileCopyrightText: 2026 Example contributors -->\n",
            "<!-- prettier-ignore -->\n\nA paragraph.\n",
            "<!-- x-release-please-start-version -->\nVersion 1.0.0\n<!-- x-release-please-end -->\n",
            "<!-- chezmoi:modify-template -->\n",
            "`<!-- inline code -->`\n",
            "```html\n<!-- A literal comment. -->\n```\n",
            "> <!-- A quoted comment. -->\n",
            "<blockquote><!-- A quoted comment. --></blockquote>",
            "<pre><!-- A literal comment. --></pre>",
            "\\<!-- An escaped marker. --\\>\n",
        ] {
            assert!(
                layout_findings("fixture.md", source)?.is_empty(),
                "{source}"
            );
        }
        Ok(())
    }

    #[test]
    fn policy_refuses_unknown_versions_fields_and_conflicting_term_forms() {
        assert!(Policy::parse(POLICY).is_ok());
        for invalid in [
            POLICY.replace("schema_version = 1", "schema_version = 2"),
            format!("unknown = true\n{POLICY}"),
            POLICY.replace("aliases = [\"メソッド\"]", "aliases = [\"method\"]"),
            POLICY.replace("preferred = \"method\"", "preferred = \"interface\""),
            POLICY.replace("aliases = [\"メソッド\"]", "aliases = []"),
        ] {
            assert!(Policy::parse(&invalid).is_err());
        }
    }
}
