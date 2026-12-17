use std::collections::HashMap;
use std::mem;

use crate::model::Block;
use crate::model::Document;
use crate::model::Marker;
use crate::model::Paragraph;
use crate::model::Role;

use self::inline::escape;
use self::inline::inline_text;
use self::inline::raw_text;
use self::pages::render_text;
use self::table::render_table;

mod bare_url;
mod cell_list;
mod emphasis;
mod inline;
mod notes;
mod pages;
mod table;

const MAX_LABEL_CHARS: usize = 64;
const PICTURE_OPEN: char = '\u{1}';
const PICTURE_CLOSE: char = '\u{2}';

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Block,
    Heading,
    Cell,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Body,
    List,
    NestedList,
    Continuation,
    Quote,
    Code,
    Other,
}

#[derive(Clone, Copy, Debug)]
struct Context {
    mode: Mode,
    indent: usize,
    in_link: bool,
}

#[derive(Debug, Default)]
pub(super) struct Layout {
    open: Vec<(u8, usize)>,
    heading_shift: u8,
}

impl Layout {
    fn for_document(document: &Document) -> Self {
        let has_title = document.blocks.iter().any(|block| {
            matches!(
                block,
                Block::Paragraph(Paragraph {
                    role: Role::Title,
                    ..
                })
            )
        });
        Self {
            open: Vec::new(),
            heading_shift: u8::from(has_title),
        }
    }

    fn column_of(&mut self, depth: u8) -> Option<usize> {
        while self.open.last().is_some_and(|(open, _)| *open > depth) {
            self.open.pop();
        }
        self.open
            .last()
            .filter(|(open, _)| *open == depth)
            .map(|(_, column)| *column)
    }

    fn indent_for(&mut self, depth: u8) -> usize {
        while self.open.last().is_some_and(|(open, _)| *open >= depth) {
            self.open.pop();
        }
        self.open.last().map_or(0, |(_, column)| *column)
    }
}

#[derive(Debug, Default)]
struct Blocks {
    text: String,
    last: Option<Kind>,
    code: Option<CodeRun>,
}

#[derive(Debug)]
struct CodeRun {
    rollback: usize,
    raw: String,
}

impl Blocks {
    fn push(&mut self, block: &str, kind: Kind) {
        if kind == Kind::Code
            && let Some(run) = self.code.as_mut()
        {
            run.raw.push('\n');
            run.raw.push_str(block);
            return;
        }
        self.flush_code();
        let rollback = self.text.len();
        if !self.text.is_empty() {
            let separator = match (self.last, kind) {
                (Some(Kind::List | Kind::NestedList), Kind::List) => "\n",
                (Some(Kind::Quote), Kind::Quote) => "\n>\n",
                _ => "\n\n",
            };
            self.text.push_str(separator);
        }
        if kind == Kind::Code {
            self.code = Some(CodeRun {
                rollback,
                raw: block.to_string(),
            });
        } else {
            self.text.push_str(block);
        }
        self.last = Some(kind);
    }

    fn flush_code(&mut self) {
        let Some(run) = self.code.take() else {
            return;
        };
        let lines = run.raw.trim_matches('\n');
        if lines.is_empty() {
            self.text.truncate(run.rollback);
            return;
        }
        let fence = "`".repeat(longest_backtick_run(lines).saturating_add(1).max(3));
        self.text.push_str(&fence);
        self.text.push('\n');
        self.text.push_str(lines);
        self.text.push('\n');
        self.text.push_str(&fence);
    }

    fn take(&mut self) -> String {
        self.flush_code();
        self.last = None;
        mem::take(&mut self.text)
    }

    fn is_empty(&self) -> bool {
        self.text.is_empty()
            && self
                .code
                .as_ref()
                .is_none_or(|run| run.raw.trim_matches('\n').is_empty())
    }
}

fn longest_backtick_run(text: &str) -> usize {
    let mut longest = 0usize;
    let mut current = 0usize;
    for character in text.chars() {
        if character == '`' {
            current = current.saturating_add(1);
            longest = longest.max(current);
        } else {
            current = 0;
        }
    }
    longest
}

pub(crate) struct Rendered {
    pub(crate) text: String,
    pub(crate) pictures: Vec<usize>,
}

pub(crate) fn render(document: &Document) -> Rendered {
    number_pictures(render_text(document))
}

fn render_block(block: &Block, lists: &mut Layout) -> Option<(String, Kind)> {
    let rendered = match block {
        Block::Paragraph(paragraph) => render_paragraph(paragraph, lists),
        Block::Table(table) => {
            let text = render_table(table);
            (!text.is_empty()).then_some((text, Kind::Other))
        }
        Block::Math(latex) => Some((format!("$$\n{latex}\n$$"), Kind::Other)),
        Block::PageBreak
        | Block::ManualPageBreak
        | Block::ParityBreak(_)
        | Block::SectionEnd
        | Block::Chapter { .. } => None,
    };
    if rendered.as_ref().is_some_and(|(_, kind)| {
        !matches!(kind, Kind::List | Kind::NestedList | Kind::Continuation)
    }) {
        lists.open.clear();
    }
    rendered
}

fn render_paragraph(paragraph: &Paragraph, lists: &mut Layout) -> Option<(String, Kind)> {
    match &paragraph.role {
        Role::Continuation { depth } if let Some(width) = lists.column_of(*depth) => {
            let context = Context {
                mode: Mode::Block,
                indent: width,
                in_link: false,
            };
            let text = inline_text(&paragraph.inlines, context, true);
            (!text.is_empty()).then(|| (format!("{}{text}", " ".repeat(width)), Kind::Continuation))
        }
        Role::Body | Role::Continuation { .. } => {
            let context = Context {
                mode: Mode::Block,
                indent: 0,
                in_link: false,
            };
            let text = inline_text(&paragraph.inlines, context, true);
            (!text.is_empty()).then_some((text, Kind::Body))
        }
        Role::Quote => {
            let context = Context {
                mode: Mode::Block,
                indent: 0,
                in_link: false,
            };
            let text = inline_text(&paragraph.inlines, context, true);
            if text.is_empty() {
                return None;
            }
            let quoted = text
                .split('\n')
                .map(|line| format!("> {line}"))
                .collect::<Vec<_>>()
                .join("\n");
            Some((quoted, Kind::Quote))
        }
        Role::Code => {
            let mut raw = String::new();
            raw_text(&paragraph.inlines, &mut raw);
            Some((raw, Kind::Code))
        }
        Role::Title | Role::Heading { .. } => {
            let context = Context {
                mode: Mode::Heading,
                indent: 0,
                in_link: false,
            };
            let text = labelled(
                &paragraph.role,
                inline_text(&paragraph.inlines, context, false),
                false,
            );
            if text.is_empty() {
                return None;
            }
            let level = match paragraph.role {
                Role::Heading { level, .. } => level.saturating_add(lists.heading_shift),
                _ => 1,
            };
            let hashes = "#".repeat(usize::from(level.clamp(1, 6)));
            Some((
                format!("{hashes} {}", guard_closing_hashes(text)),
                Kind::Other,
            ))
        }
        Role::ListItem { depth, marker } => {
            let below_parent = lists.open.last().is_some_and(|(open, _)| open < depth);
            let indent = " ".repeat(lists.indent_for(*depth));
            let prefix = marker_prefix(marker);
            let width = indent.chars().count() + content_column(marker);
            let context = Context {
                mode: Mode::Block,
                indent: width,
                in_link: false,
            };
            let line_start = !matches!(marker, Marker::Label(label) if !label.is_empty());
            let text = inline_text(&paragraph.inlines, context, line_start);
            if text.is_empty() {
                return None;
            }
            lists.open.push((*depth, width));
            let interrupts =
                below_parent && matches!(marker, Marker::Number(number) if *number != 1);
            let kind = if interrupts {
                Kind::NestedList
            } else {
                Kind::List
            };
            Some((format!("{indent}{prefix}{text}"), kind))
        }
    }
}

fn labelled(role: &Role, text: String, in_table: bool) -> String {
    match role {
        Role::Heading {
            label: Some(label), ..
        } if !text.is_empty() => format!("{} {text}", escape(label, in_table, false)),
        _ => text,
    }
}

fn content_column(marker: &Marker) -> usize {
    match marker {
        Marker::Number(number) => number.to_string().len() + 2,
        Marker::Bullet | Marker::Label(_) => 2,
    }
}

fn marker_prefix(marker: &Marker) -> String {
    match marker {
        Marker::Bullet => "- ".to_string(),
        Marker::Number(number) => format!("{number}. "),
        Marker::Label(label) if label.is_empty() => "- ".to_string(),
        Marker::Label(label) => format!("- {} ", escape(label, false, true)),
    }
}

fn guard_closing_hashes(text: String) -> String {
    let trimmed = text.trim_end_matches('#');
    if trimmed.len() == text.len() {
        return text;
    }
    if !trimmed.is_empty() && !trimmed.ends_with([' ', '\t']) {
        return text;
    }
    let run = text.get(trimmed.len()..).unwrap_or_default();
    format!("{trimmed}\\{run}")
}

fn number_pictures(text: String) -> Rendered {
    if !text.contains(PICTURE_OPEN) {
        return Rendered {
            text,
            pictures: Vec::new(),
        };
    }
    let mut out = String::with_capacity(text.len());
    let mut labels: HashMap<usize, usize> = HashMap::new();
    let mut pictures = Vec::new();
    let mut rest = text.as_str();
    while let Some(start) = rest.find(PICTURE_OPEN) {
        out.push_str(rest.get(..start).unwrap_or_default());
        let after = rest
            .get(start.saturating_add(PICTURE_OPEN.len_utf8())..)
            .unwrap_or_default();
        let (digits, tail) = after.split_once(PICTURE_CLOSE).unwrap_or((after, ""));
        rest = tail;
        let Ok(index) = digits.parse::<usize>() else {
            continue;
        };
        let label = *labels.entry(index).or_insert_with(|| {
            pictures.push(index);
            pictures.len()
        });
        out.push_str(&format!("image-{label}"));
    }
    out.push_str(rest);
    Rendered {
        text: out,
        pictures,
    }
}

#[cfg(test)]
#[path = "markdown.test.rs"]
mod tests;
