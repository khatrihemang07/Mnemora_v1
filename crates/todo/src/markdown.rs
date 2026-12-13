//! The Markdown render model the Todo widget's Task sheet draws: a Rust port of the app's
//! `parseMarkdown` and `parseInlineMarkdown` (`src/lib/ui/markdown/ast.ts`, `inline.ts`), with the
//! same shape as data. `src/lib/ipc/fixtures/markdown-model.json` runs the same cases here and in
//! Vitest. Text must never reach a log line.

use std::ops::Range;

use pulldown_cmark::{Event, LinkType, Options, Parser, Tag};
use serde::Serialize;

/// A stretch of text with its inline formatting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "t", rename_all = "lowercase")]
pub enum Inline {
    /// Plain text; line breaks are `\n`.
    Text {
        /// The text.
        s: String,
        /// For a word capture understood in a title: `Understood as Fri 23 Oct`.
        #[serde(skip_serializing_if = "Option::is_none")]
        note: Option<String>,
    },
    /// Inline code.
    Code {
        /// The code.
        s: String,
    },
    /// Bold.
    Strong {
        /// What is bold.
        c: Vec<Inline>,
    },
    /// Italic.
    Em {
        /// What is italic.
        c: Vec<Inline>,
    },
    /// Struck through.
    Del {
        /// What is struck.
        c: Vec<Inline>,
    },
    /// `==Highlighted==`.
    Mark {
        /// What is highlighted.
        c: Vec<Inline>,
    },
    /// A link to a web page, mail address or phone number.
    Link {
        /// Where it goes.
        href: String,
        /// Its label.
        c: Vec<Inline>,
    },
}

/// The checkbox of a Checklist item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct TaskMark {
    /// Ticked.
    pub checked: bool,
    /// The item's 0-based line in the source: what ticking it names.
    pub line: usize,
}

/// One item of a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ListItem {
    /// Set for `- [ ]` and `- [x]` items.
    pub task: Option<TaskMark>,
    /// What the item holds.
    pub c: Vec<Block>,
}

/// One block of Markdown.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "t", rename_all = "lowercase")]
pub enum Block {
    /// A paragraph; also anything the app shows as typed (tables, HTML, `####`).
    P {
        /// Its text.
        c: Vec<Inline>,
    },
    /// A heading.
    H {
        /// 1 to 3.
        level: u8,
        /// Its text.
        c: Vec<Inline>,
    },
    /// A quote.
    Quote {
        /// What is quoted.
        c: Vec<Block>,
    },
    /// A divider.
    Hr,
    /// A fenced code block.
    Code {
        /// The code.
        s: String,
    },
    /// A bulleted or numbered list.
    List {
        /// Numbered.
        ordered: bool,
        /// The first number.
        start: u64,
        /// The items.
        items: Vec<ListItem>,
    },
}

fn text(s: impl Into<String>) -> Inline {
    Inline::Text {
        s: s.into(),
        note: None,
    }
}

/// One event of the parser, with what it holds.
struct Node<'a> {
    event: Event<'a>,
    range: Range<usize>,
    children: Vec<Node<'a>>,
}

impl Node<'_> {
    fn is_inline(&self) -> bool {
        matches!(
            self.event,
            Event::Text(_)
                | Event::Code(_)
                | Event::InlineHtml(_)
                | Event::SoftBreak
                | Event::HardBreak
                | Event::TaskListMarker(_)
                | Event::Start(
                    Tag::Emphasis
                        | Tag::Strong
                        | Tag::Strikethrough
                        | Tag::Link { .. }
                        | Tag::Image { .. }
                )
        )
    }
}

/// The parser's events as a tree, with the link reference definitions it swallowed.
fn tree(src: &str) -> (Vec<Node<'_>>, Vec<Range<usize>>) {
    let parser = Parser::new_ext(
        src,
        Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS,
    );
    let mut definitions: Vec<Range<usize>> = parser
        .reference_definitions()
        .iter()
        .map(|(_, def)| def.span.clone())
        .collect();
    definitions.sort_by_key(|r| r.start);
    let mut stack: Vec<Node<'_>> = Vec::new();
    let mut top = Vec::new();
    for (event, range) in parser.into_offset_iter() {
        match event {
            Event::Start(_) => stack.push(Node {
                event,
                range,
                children: Vec::new(),
            }),
            Event::End(_) => {
                if let Some(node) = stack.pop() {
                    stack
                        .last_mut()
                        .map_or(&mut top, |p| &mut p.children)
                        .push(node);
                }
            }
            event => stack
                .last_mut()
                .map_or(&mut top, |p| &mut p.children)
                .push(Node {
                    event,
                    range,
                    children: Vec::new(),
                }),
        }
    }
    (top, definitions)
}

/// The source from the start of the line `range` begins on, without the closing line breaks: what
/// is shown exactly as typed.
fn raw<'a>(src: &'a str, range: &Range<usize>) -> &'a str {
    let line = src
        .get(..range.start)
        .and_then(|before| before.rfind('\n'))
        .map_or(0, |at| at + 1);
    src.get(line..range.end)
        .unwrap_or_default()
        .trim_end_matches(['\n', '\r'])
}

fn slice<'a>(src: &'a str, range: &Range<usize>) -> &'a str {
    src.get(range.clone()).unwrap_or_default()
}

/// Whether the app makes a link of `href` clickable; anything else stays plain text.
fn safe(href: &str) -> bool {
    let low = href.to_ascii_lowercase();
    ["http:", "https:", "mailto:", "tel:"]
        .iter()
        .any(|scheme| low.starts_with(scheme))
}

fn code_span(source: &str) -> &str {
    let ticks = source.len() - source.trim_start_matches('`').len();
    source
        .get(ticks..source.len().saturating_sub(ticks))
        .unwrap_or_default()
}

/// The inline nodes of `nodes`, before highlights are found. Bare addresses in typed text become
/// links unless `linking` is off (inside a link); text shown as typed is never read for them.
fn inlines(src: &str, nodes: &[Node<'_>], linking: bool) -> Vec<Inline> {
    let mut out = Vec::new();
    // Typed text the parser may have cut in several events.
    let mut typed = String::new();
    let flush = |typed: &mut String, out: &mut Vec<Inline>| {
        let all = std::mem::take(typed);
        if linking {
            out.extend(autolink(&all));
        } else if !all.is_empty() {
            out.push(text(all));
        }
    };
    for node in nodes {
        let source = slice(src, &node.range);
        // The source, not the decoded text: the app shows `&amp;` as typed.
        if matches!(node.event, Event::Text(_)) {
            typed.push_str(source);
            continue;
        }
        flush(&mut typed, &mut out);
        match &node.event {
            Event::Code(_) => out.push(Inline::Code {
                s: code_span(source).to_owned(),
            }),
            Event::SoftBreak | Event::HardBreak => out.push(text("\n")),
            Event::Start(Tag::Emphasis) => out.push(Inline::Em {
                c: inlines(src, &node.children, linking),
            }),
            Event::Start(Tag::Strong) => out.push(Inline::Strong {
                c: inlines(src, &node.children, linking),
            }),
            Event::Start(Tag::Strikethrough) => {
                let c = inlines(src, &node.children, linking);
                if source.starts_with("~~") {
                    out.push(Inline::Del { c });
                } else {
                    out.push(text("~"));
                    out.extend(c);
                    out.push(text("~"));
                }
            }
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                ..
            }) => {
                let written = matches!(link_type, LinkType::Inline | LinkType::Autolink);
                if written && safe(dest_url) && !node.children.is_empty() {
                    out.push(Inline::Link {
                        href: dest_url.to_string(),
                        c: inlines(src, &node.children, false),
                    });
                } else {
                    out.push(text(source));
                }
            }
            // Shown as typed: HTML, images, and a `[ ]` the app does not read as a checkbox.
            Event::InlineHtml(_) | Event::TaskListMarker(_) | Event::Start(Tag::Image { .. }) => {
                out.push(text(source));
            }
            _ => {}
        }
    }
    flush(&mut typed, &mut out);
    out
}

/// Joins neighbouring text nodes, at every depth.
fn merge(nodes: Vec<Inline>) -> Vec<Inline> {
    let mut out: Vec<Inline> = Vec::new();
    for node in nodes {
        let node = match node {
            Inline::Strong { c } => Inline::Strong { c: merge(c) },
            Inline::Em { c } => Inline::Em { c: merge(c) },
            Inline::Del { c } => Inline::Del { c: merge(c) },
            Inline::Mark { c } => Inline::Mark { c: merge(c) },
            Inline::Link { href, c } => Inline::Link { href, c: merge(c) },
            other => other,
        };
        match (out.last_mut(), node) {
            (
                Some(Inline::Text { s, note: None }),
                Inline::Text {
                    s: more,
                    note: None,
                },
            ) => {
                s.push_str(&more);
            }
            (_, Inline::Text { s, .. }) if s.is_empty() => {}
            (_, node) => out.push(node),
        }
    }
    out
}

/// `==` pairs become highlights, at every depth outside links.
fn extend(nodes: Vec<Inline>) -> Vec<Inline> {
    let deeper: Vec<Inline> = merge(nodes)
        .into_iter()
        .map(|node| match node {
            Inline::Strong { c } => Inline::Strong { c: extend(c) },
            Inline::Em { c } => Inline::Em { c: extend(c) },
            Inline::Del { c } => Inline::Del { c: extend(c) },
            other => other,
        })
        .collect();
    highlight(deeper)
}

/// What `@lezer/markdown`'s Autolink reads as word characters.
fn word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// The length of the longest run of characters `keep` accepts at the start of `chars`.
fn run(chars: &[char], keep: impl Fn(char) -> bool) -> usize {
    chars.iter().take_while(|&&c| keep(c)).count()
}

fn host(c: char) -> bool {
    word(c) || c == '-'
}

/// Where the address after `http://` or `https://` ends: a domain of two labels or more (no `_` in
/// the last two), an optional port and path, less the punctuation that ends a sentence.
fn url_end(chars: &[char], from: usize) -> Option<usize> {
    let rest = chars.get(from..)?;
    let mut len = run(rest, host);
    if len == 0 {
        return None;
    }
    let mut labels = vec![(0, len)];
    while rest.get(len) == Some(&'.') {
        let next = run(rest.get(len + 1..)?, host);
        if next == 0 {
            break;
        }
        labels.push((len + 1, next));
        len += 1 + next;
    }
    let last_two = labels.get(labels.len().checked_sub(2)?..)?;
    let underscored = last_two
        .iter()
        .any(|&(at, n)| rest.get(at..at + n).is_some_and(|l| l.contains(&'_')));
    if underscored {
        return None;
    }
    if rest.get(len) == Some(&':') {
        let digits = run(rest.get(len + 1..)?, |c| c.is_ascii_digit());
        if digits > 0 {
            len += 1 + digits;
        }
    }
    if rest.get(len) == Some(&'/') {
        len += run(rest.get(len..)?, |c| !c.is_whitespace() && c != '<');
    }
    let mut end = from + len;
    loop {
        let span = chars.get(from..end)?;
        let count = |wanted| span.iter().filter(|&&c| c == wanted).count();
        match span.last() {
            Some('?' | '!' | '.' | ',' | ':' | '*' | '_' | '~') => end -= 1,
            Some(')') if count(')') > count('(') => end -= 1,
            _ => return Some(end),
        }
    }
}

/// Where the mail address at `from` ends.
fn email_end(chars: &[char], from: usize) -> Option<usize> {
    let local = |c: char| word(c) || matches!(c, '.' | '+' | '-');
    let rest = chars.get(from..)?;
    let name = run(rest, local);
    if name == 0 || rest.get(name) != Some(&'@') {
        return None;
    }
    let domain = rest.get(name + 1..)?;
    let first = run(domain, host);
    if first == 0 || domain.get(first) != Some(&'.') {
        return None;
    }
    let tail = run(domain.get(first + 1..)?, |c| host(c) || c == '.');
    if tail == 0 {
        return None;
    }
    let end = from + name + 1 + first + 1 + tail;
    match chars.get(end - 1) {
        Some('_' | '-') => None,
        Some('.') => Some(end - 1),
        _ => Some(end),
    }
}

/// `text` cut into plain stretches and links.
fn autolink(source: &str) -> Vec<Inline> {
    let chars: Vec<char> = source.chars().collect();
    let string = |from: usize, to: usize| -> String {
        chars.get(from..to).unwrap_or_default().iter().collect()
    };
    let starts = |at: usize, prefix: &str| {
        prefix
            .chars()
            .enumerate()
            .all(|(i, c)| chars.get(at + i) == Some(&c))
    };
    let mut out = Vec::new();
    let (mut plain, mut at) = (0, 0);
    while at < chars.len() {
        let inside = at
            .checked_sub(1)
            .and_then(|p| chars.get(p))
            .is_some_and(|&c| word(c));
        let end = if inside {
            None
        } else if starts(at, "https://") {
            url_end(&chars, at + 8)
        } else if starts(at, "http://") {
            url_end(&chars, at + 7)
        } else if starts(at, "mailto:") {
            email_end(&chars, at + 7)
        } else {
            None
        };
        match end {
            Some(end) => {
                out.push(text(string(plain, at)));
                let href = string(at, end);
                out.push(Inline::Link {
                    href: href.clone(),
                    c: vec![text(href)],
                });
                plain = end;
                at = end;
            }
            None => at += 1,
        }
    }
    out.push(text(string(plain, chars.len())));
    out.retain(|n| !matches!(n, Inline::Text { s, .. } if s.is_empty()));
    out
}

/// A `==` that may open or close a highlight, or anything else.
enum Piece {
    Node(Inline),
    Delimiter { opens: bool, closes: bool },
}

/// The characters beside a node, as the source has them: a formatted neighbour starts and ends
/// with punctuation.
fn edge(node: Option<&Inline>, last: bool) -> Option<char> {
    match node? {
        Inline::Text { s, .. } if last => s.chars().next_back(),
        Inline::Text { s, .. } => s.chars().next(),
        _ => Some('*'),
    }
}

/// `==highlight==`, with the app's flanking rules (`syntax.ts`).
fn highlight(nodes: Vec<Inline>) -> Vec<Inline> {
    let space = |c: Option<char>| c.is_none_or(char::is_whitespace);
    let punct = |c: Option<char>| c.is_some_and(|c| !c.is_alphanumeric() && !c.is_whitespace());
    let mut pieces = Vec::new();
    for (index, node) in nodes.iter().enumerate() {
        let Inline::Text { s, .. } = node else {
            pieces.push(Piece::Node(node.clone()));
            continue;
        };
        let chars: Vec<char> = s.chars().collect();
        let before_node = index.checked_sub(1).and_then(|i| nodes.get(i));
        let (mut plain, mut at) = (String::new(), 0);
        while let Some(&c) = chars.get(at) {
            if c != '=' || chars.get(at + 1) != Some(&'=') || chars.get(at + 2) == Some(&'=') {
                plain.push(c);
                at += 1;
                continue;
            }
            let before = at
                .checked_sub(1)
                .and_then(|p| chars.get(p))
                .copied()
                .or_else(|| edge(before_node, true));
            let after = chars
                .get(at + 2)
                .copied()
                .or_else(|| edge(nodes.get(index + 1), false));
            pieces.push(Piece::Node(text(std::mem::take(&mut plain))));
            pieces.push(Piece::Delimiter {
                opens: !space(after) && (!punct(after) || space(before) || punct(before)),
                closes: !space(before) && (!punct(before) || space(after) || punct(after)),
            });
            at += 2;
        }
        pieces.push(Piece::Node(text(plain)));
    }
    let mut out: Vec<Inline> = Vec::new();
    let mut open: Vec<usize> = Vec::new();
    for piece in pieces {
        match piece {
            Piece::Node(node) => out.push(node),
            Piece::Delimiter { opens, closes } => match open.last() {
                Some(&start) if closes => {
                    open.pop();
                    let inside = out.split_off((start + 1).min(out.len()));
                    out.truncate(start);
                    out.push(Inline::Mark { c: merge(inside) });
                }
                _ => {
                    if opens {
                        open.push(out.len());
                    }
                    out.push(text("=="));
                }
            },
        }
    }
    merge(out)
}

/// The inline nodes of a block, finished.
fn line(src: &str, nodes: &[Node<'_>]) -> Vec<Inline> {
    extend(inlines(src, nodes, true))
}

/// `nodes` without the spaces at its two ends.
fn trimmed(mut nodes: Vec<Inline>) -> Vec<Inline> {
    let blank = [' ', '\t'];
    if let Some(Inline::Text { s, .. }) = nodes.first_mut() {
        *s = s.trim_start_matches(blank).to_owned();
    }
    if let Some(Inline::Text { s, .. }) = nodes.last_mut() {
        *s = s.trim_end_matches(blank).to_owned();
    }
    nodes.retain(|n| !matches!(n, Inline::Text { s, .. } if s.is_empty()));
    nodes
}

fn paragraph(src: &str, nodes: &[Node<'_>]) -> Block {
    Block::P {
        c: line(src, nodes),
    }
}

/// The blocks of a document, quote or item. In a tight list the inline nodes sit in the item
/// itself: each run of them is a paragraph.
fn blocks(src: &str, nodes: &[Node<'_>]) -> Vec<Block> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(node) = nodes.get(at) {
        if node.is_inline() {
            let end = nodes
                .iter()
                .skip(at)
                .position(|n| !n.is_inline())
                .map_or(nodes.len(), |n| at + n);
            out.push(paragraph(src, nodes.get(at..end).unwrap_or_default()));
            at = end;
            continue;
        }
        at += 1;
        match &node.event {
            Event::Start(Tag::Paragraph) => out.push(paragraph(src, &node.children)),
            Event::Start(Tag::Heading { level, .. }) => {
                let level = *level as u8;
                let marked = slice(src, &node.range).trim_start().starts_with('#');
                if marked && level <= 3 {
                    out.push(Block::H {
                        level,
                        c: trimmed(line(src, &node.children)),
                    });
                } else {
                    out.push(Block::P {
                        c: vec![text(raw(src, &node.range))],
                    });
                }
            }
            Event::Start(Tag::BlockQuote(_)) => out.push(Block::Quote {
                c: blocks(src, &node.children),
            }),
            Event::Start(Tag::CodeBlock(pulldown_cmark::CodeBlockKind::Fenced(_))) => {
                let mut code: String = node
                    .children
                    .iter()
                    .filter_map(|n| match &n.event {
                        Event::Text(t) => Some(t.as_ref()),
                        _ => None,
                    })
                    .collect();
                if code.ends_with('\n') {
                    code.pop();
                }
                out.push(Block::Code { s: code });
            }
            Event::Start(Tag::List(start)) => out.push(Block::List {
                ordered: start.is_some(),
                start: start.unwrap_or(1),
                items: node.children.iter().map(|li| item(src, li)).collect(),
            }),
            Event::Rule => out.push(Block::Hr),
            // Indented code, HTML and anything else: as typed.
            _ => out.push(Block::P {
                c: vec![text(raw(src, &node.range))],
            }),
        }
    }
    out
}

/// The checkbox that opens `nodes`, if the app reads one there: the marker, then a space or tab.
fn checkbox(src: &str, nodes: &[Node<'_>]) -> Option<TaskMark> {
    let node = nodes.first()?;
    let Event::TaskListMarker(checked) = node.event else {
        return None;
    };
    let after = src.get(node.range.end..)?.chars().next()?;
    matches!(after, ' ' | '\t').then(|| TaskMark {
        checked,
        line: src
            .get(..node.range.start)
            .map_or(0, |before| before.matches('\n').count()),
    })
}

fn item(src: &str, node: &Node<'_>) -> ListItem {
    let children = node.children.as_slice();
    if let Some(task) = checkbox(src, children) {
        // A tight item: the marker sits beside the text.
        let mut c = blocks(src, children.get(1..).unwrap_or_default());
        if let Some(Block::P { c: first }) = c.first_mut() {
            *first = trimmed(std::mem::take(first));
        }
        return ListItem {
            task: Some(task),
            c,
        };
    }
    if let Some(first) = children.first()
        && matches!(first.event, Event::Start(Tag::Paragraph))
        && let Some(task) = checkbox(src, &first.children)
    {
        let mut c = vec![Block::P {
            c: trimmed(line(src, first.children.get(1..).unwrap_or_default())),
        }];
        c.extend(blocks(src, children.get(1..).unwrap_or_default()));
        return ListItem {
            task: Some(task),
            c,
        };
    }
    ListItem {
        task: None,
        c: blocks(src, children),
    }
}

/// Notes as blocks, as the app's read view draws them.
pub fn parse_blocks(src: &str) -> Vec<Block> {
    let (nodes, definitions) = tree(src);
    let mut out = Vec::new();
    let mut from = 0;
    // Link reference definitions make no events; the app shows them as typed, where they are.
    for span in definitions {
        let split = nodes
            .iter()
            .skip(from)
            .position(|n| n.range.start >= span.start)
            .map_or(nodes.len(), |n| from + n);
        out.extend(blocks(src, nodes.get(from..split).unwrap_or_default()));
        out.push(Block::P {
            c: vec![text(raw(src, &span))],
        });
        from = split;
    }
    out.extend(blocks(src, nodes.get(from..).unwrap_or_default()));
    out
}

/// The length of the mark a backslash must go before, when `rest` starts a block.
fn block_start(rest: &str) -> Option<usize> {
    let space_or_end = |s: &str| s.chars().next().is_none_or(char::is_whitespace);
    let after = |n: usize| rest.get(n..).unwrap_or_default();
    let hashes = rest.len() - rest.trim_start_matches('#').len();
    let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let rule = || {
        let marks = |s: &str| {
            s.chars()
                .filter(|c| !c.is_whitespace())
                .try_fold(0, |n, c| matches!(c, '-' | '*' | '_').then_some(n + 1))
        };
        rest.starts_with(['-', '*', '_']) && marks(after(1)).is_some_and(|n| n >= 2)
    };
    let definition = || {
        rest.strip_prefix('[')
            .and_then(|r| r.split_once(']'))
            .and_then(|(_, r)| r.strip_prefix(':'))
            .is_some_and(|r| r.starts_with(char::is_whitespace))
    };
    let numbered = (1..=9).contains(&digits)
        && after(digits).starts_with(['.', ')'])
        && space_or_end(after(digits + 1));
    if numbered {
        return Some(digits);
    }
    ((1..=6).contains(&hashes) && space_or_end(after(hashes))
        || rest.starts_with('>')
        || rest.starts_with(['-', '*', '+']) && space_or_end(after(1))
        || rest.starts_with("```")
        || rest.starts_with("~~~")
        || rest.starts_with('<')
        || rule()
        || definition())
    .then_some(0)
}

/// One line with a backslash before whatever would make it a block, so only inline marks remain.
fn escape_line(line: &str) -> String {
    let rest = line.trim_start();
    match block_start(rest) {
        Some(mark) => {
            let at = line.len() - rest.len() + mark;
            let (before, after) = line.split_at_checked(at).unwrap_or((line, ""));
            format!("{before}\\{after}")
        }
        None => line.to_owned(),
    }
}

/// Strikethrough and highlight are off in one-line text: their marks come back as typed.
fn plain_deletions(nodes: Vec<Inline>) -> Vec<Inline> {
    nodes
        .into_iter()
        .flat_map(|node| {
            let kept = |mark: &str, c: Vec<Inline>| {
                let mut out = vec![text(mark)];
                out.extend(plain_deletions(c));
                out.push(text(mark));
                out
            };
            match node {
                Inline::Del { c } => kept("~~", c),
                Inline::Mark { c } => kept("==", c),
                Inline::Strong { c } => vec![Inline::Strong {
                    c: plain_deletions(c),
                }],
                Inline::Em { c } => vec![Inline::Em {
                    c: plain_deletions(c),
                }],
                Inline::Link { href, c } => vec![Inline::Link {
                    href,
                    c: plain_deletions(c),
                }],
                other => vec![other],
            }
        })
        .collect()
}

/// A title or a Comment: inline formatting only, so `#` or `- ` stay as the text they are.
pub fn parse_inline(src: &str) -> Vec<Inline> {
    if src.is_empty() {
        return Vec::new();
    }
    let escaped: Vec<String> = src.split('\n').map(escape_line).collect();
    let parsed = parse_blocks(&escaped.join("\n"));
    let mut out = Vec::new();
    for (i, block) in parsed.into_iter().enumerate() {
        let Block::P { c } = block else {
            return vec![text(src)];
        };
        if i > 0 {
            out.push(text("\n\n"));
        }
        out.extend(c);
    }
    if out.is_empty() {
        return vec![text(src)];
    }
    // Spaces at the very end are kept, as the app keeps them.
    out.push(text(&src[src.trim_end_matches([' ', '\t']).len()..]));
    merge(plain_deletions(out))
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;

    const FIXTURE: &str = include_str!("../../../src/lib/ipc/fixtures/markdown-model.json");

    fn check<T: serde::Serialize>(name: &str, parse: fn(&str) -> T) {
        let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
        let mut wrong = Vec::new();
        for case in fixture[name].as_array().unwrap() {
            let source = case["source"].as_str().unwrap();
            let got = serde_json::to_value(parse(source)).unwrap();
            if got != case["model"] {
                wrong.push(format!(
                    "{source:?}\n  got  {got}\n  want {}",
                    case["model"]
                ));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn notes_parse_as_the_app_draws_them() {
        check("blocks", parse_blocks);
    }

    #[test]
    fn titles_and_comments_parse_as_the_app_draws_them() {
        check("inline", parse_inline);
    }

    #[test]
    fn windows_line_ends_keep_the_lines_the_checklist_is_ticked_by() {
        let got =
            serde_json::to_value(parse_blocks("Buy:\r\n\r\n- [ ] milk\r\n- [x] eggs")).unwrap();
        assert_eq!(got[1]["items"][0]["task"]["line"], 2);
        assert_eq!(got[1]["items"][1]["task"]["line"], 3);
    }

    #[test]
    fn odd_text_never_panics() {
        for text in [
            "- [", "[", "![", "`", "``a", "==", "====", "> ", "```", "<", "é==é==", "http://",
            "mailto:",
        ] {
            parse_blocks(text);
            parse_inline(text);
        }
    }
}
