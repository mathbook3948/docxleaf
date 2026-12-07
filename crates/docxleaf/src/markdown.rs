use crate::model::Block;
use crate::model::Cell;
use crate::model::Document;
use crate::model::Inline;
use crate::model::Marker;
use crate::model::Note;
use crate::model::Paragraph;
use crate::model::Role;
use crate::model::Table;
use crate::model::TextStyle;

const MAX_GRID_COLUMNS: usize = 1024;
const MAX_COLUMNS: usize = 64;
const MAX_LABEL_CHARS: usize = 64;
const NOTE_INDENT: &str = "    ";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Block,
    Heading,
    Cell,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Body,
    List,
    Other,
}

#[derive(Clone, Copy, Debug)]
struct Context {
    mode: Mode,
    indent: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Piece {
    Text { text: String, style: TextStyle },
    Break,
    Atom(String),
}

#[derive(Debug, Default)]
struct Layout {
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
    last_was_list: bool,
}

impl Blocks {
    fn push(&mut self, block: &str, kind: Kind) {
        let is_list = kind == Kind::List;
        if !self.text.is_empty() {
            let separator = if self.last_was_list && is_list {
                "\n"
            } else {
                "\n\n"
            };
            self.text.push_str(separator);
        }
        self.text.push_str(block);
        self.last_was_list = is_list;
    }

    fn is_empty(&self) -> bool {
        self.text.is_empty()
    }
}

pub(crate) fn render(document: &Document) -> String {
    let mut out = Blocks::default();
    let mut lists = Layout::for_document(document);
    let mut page = 1usize;
    let mut break_pending = false;
    let mut has_content = false;
    for block in &document.blocks {
        if matches!(block, Block::PageBreak) {
            if has_content {
                break_pending = true;
                has_content = false;
            }
            continue;
        }
        let Some((text, kind)) = render_block(block, &mut lists) else {
            continue;
        };
        if break_pending {
            lists.open.clear();
            page = page.saturating_add(1);
            out.push(&format!("<!-- page {page} -->"), Kind::Other);
            break_pending = false;
        }
        out.push(&text, kind);
        has_content = true;
    }
    let mut result = if page > 1 {
        format!("<!-- page 1 -->\n\n{}", out.text)
    } else {
        out.text
    };
    if !document.notes.is_empty() {
        if !result.is_empty() {
            result.push_str("\n\n");
        }
        result.push_str(&render_notes(&document.notes, lists.heading_shift));
    }
    if !result.is_empty() {
        result.push('\n');
    }
    result
}

fn render_block(block: &Block, lists: &mut Layout) -> Option<(String, Kind)> {
    let rendered = match block {
        Block::Paragraph(paragraph) => render_paragraph(paragraph, lists),
        Block::Table(table) => {
            let text = render_table(table);
            (!text.is_empty()).then_some((text, Kind::Other))
        }
        Block::PageBreak => None,
    };
    if rendered
        .as_ref()
        .is_some_and(|(_, kind)| *kind != Kind::List)
    {
        lists.open.clear();
    }
    rendered
}

fn render_paragraph(paragraph: &Paragraph, lists: &mut Layout) -> Option<(String, Kind)> {
    match &paragraph.role {
        Role::Body => {
            let context = Context {
                mode: Mode::Block,
                indent: 0,
            };
            let text = inline_text(&paragraph.inlines, context, true);
            (!text.is_empty()).then_some((text, Kind::Body))
        }
        Role::Title | Role::Heading(_) => {
            let context = Context {
                mode: Mode::Heading,
                indent: 0,
            };
            let text = inline_text(&paragraph.inlines, context, false);
            if text.is_empty() {
                return None;
            }
            let level = match paragraph.role {
                Role::Heading(level) => level.saturating_add(lists.heading_shift),
                _ => 1,
            };
            let hashes = "#".repeat(usize::from(level.clamp(1, 6)));
            Some((
                format!("{hashes} {}", guard_closing_hashes(text)),
                Kind::Other,
            ))
        }
        Role::ListItem { depth, marker } => {
            let indent = " ".repeat(lists.indent_for(*depth));
            let prefix = marker_prefix(marker, false);
            let width = indent.chars().count() + prefix.chars().count();
            let context = Context {
                mode: Mode::Block,
                indent: width,
            };
            let line_start = !matches!(marker, Marker::Label(label) if !label.is_empty());
            let text = inline_text(&paragraph.inlines, context, line_start);
            if text.is_empty() {
                return None;
            }
            lists.open.push((*depth, width));
            Some((format!("{indent}{prefix}{text}"), Kind::List))
        }
    }
}

fn marker_prefix(marker: &Marker, in_table: bool) -> String {
    match marker {
        Marker::Bullet => "- ".to_string(),
        Marker::Number(number) => format!("{number}. "),
        Marker::Label(label) if label.is_empty() => "- ".to_string(),
        Marker::Label(label) => format!("- {} ", escape(label, in_table, !in_table)),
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

struct Placement {
    row: usize,
    column: usize,
    content: usize,
    origin: bool,
}

struct Content {
    text: String,
    label: bool,
}

fn placements(table: &Table) -> (Vec<Placement>, Vec<Content>) {
    let mut placements = Vec::new();
    let mut contents = Vec::new();
    let mut below: Vec<Option<(usize, usize)>> = Vec::new();
    for (row, cells) in table.rows.iter().enumerate() {
        let occupied: Vec<bool> = below.iter().map(Option::is_some).collect();
        let mut previous = None;
        for (column, slot) in below.iter_mut().enumerate() {
            let owner = slot.map(|(owner, _)| owner);
            if let Some(content) = owner.filter(|owner| previous != Some(*owner)) {
                placements.push(Placement {
                    row,
                    column,
                    content,
                    origin: false,
                });
            }
            previous = owner;
            *slot = slot.and_then(|(owner, left)| {
                left.checked_sub(1)
                    .filter(|left| *left > 0)
                    .map(|left| (owner, left))
            });
        }
        while below.last().is_some_and(Option::is_none) {
            below.pop();
        }
        let mut column = 0usize;
        for cell in &cells.cells {
            while occupied.get(column).copied().unwrap_or(false) {
                column = column.saturating_add(1);
            }
            if column >= MAX_GRID_COLUMNS {
                break;
            }
            let owner = contents.len();
            let text = cell_text(cell);
            contents.push(Content {
                label: is_label(cell, &text),
                text,
            });
            placements.push(Placement {
                row,
                column,
                content: owner,
                origin: true,
            });
            let end = column.saturating_add(span(cell)).min(MAX_GRID_COLUMNS);
            let left = row_span(cell).saturating_sub(1);
            if left > 0 {
                if below.len() < end {
                    below.resize(end, None);
                }
                for slot in below.iter_mut().take(end).skip(column) {
                    if slot.is_none() {
                        *slot = Some((owner, left));
                    }
                }
            }
            column = end;
        }
    }
    placements.sort_by_key(|placement| (placement.row, placement.column));
    (placements, contents)
}

struct Grid {
    rows: Vec<Vec<String>>,
    columns: usize,
}

impl Grid {
    fn of(table: &Table) -> Self {
        let (placements, contents) = placements(table);
        let mut starts: Vec<usize> = placements
            .iter()
            .filter(|placement| placement.origin)
            .map(|placement| placement.column)
            .collect();
        starts.sort_unstable();
        starts.dedup();
        let compact = |column: usize| {
            starts
                .partition_point(|start| *start <= column)
                .saturating_sub(1)
                .min(MAX_COLUMNS - 1)
        };
        let mut rows: Vec<Vec<String>> = vec![Vec::new(); table.rows.len()];
        for placement in &placements {
            let Some(content) = contents.get(placement.content) else {
                continue;
            };
            if content.text.is_empty() || !(placement.origin || content.label) {
                continue;
            }
            let Some(slots) = rows.get_mut(placement.row) else {
                continue;
            };
            let index = compact(placement.column);
            if slots.len() <= index {
                slots.resize(index + 1, String::new());
            }
            if let Some(slot) = slots.get_mut(index) {
                if !slot.is_empty() {
                    slot.push_str("<br>");
                }
                slot.push_str(&content.text);
            }
        }
        Self {
            rows,
            columns: starts.len().min(MAX_COLUMNS),
        }
    }
}

fn render_table(table: &Table) -> String {
    let grid = Grid::of(table);
    if grid.columns == 0 {
        return String::new();
    }
    let mut lines = Vec::new();
    for (index, row) in grid.rows.iter().enumerate() {
        let mut cells: Vec<&str> = row.iter().map(String::as_str).collect();
        if index == 0 {
            cells.resize(grid.columns, "");
        } else if cells.is_empty() {
            cells.push("");
        }
        lines.push(format!("| {} |", cells.join(" | ")));
        if index == 0 {
            lines.push(format!("| {} |", vec!["---"; grid.columns].join(" | ")));
        }
    }
    lines.join("\n")
}

fn span(cell: &Cell) -> usize {
    usize::try_from(cell.columns)
        .unwrap_or(MAX_GRID_COLUMNS)
        .clamp(1, MAX_GRID_COLUMNS)
}

fn is_label(cell: &Cell, text: &str) -> bool {
    !text.contains("<br>")
        && text.chars().count() <= MAX_LABEL_CHARS
        && !cell
            .blocks
            .iter()
            .any(|block| matches!(block, Block::Table(_)))
}

fn row_span(cell: &Cell) -> usize {
    usize::try_from(cell.rows).unwrap_or(usize::MAX).max(1)
}

fn cell_text(cell: &Cell) -> String {
    let context = Context {
        mode: Mode::Cell,
        indent: 0,
    };
    let mut parts = Vec::new();
    for block in &cell.blocks {
        let part = match block {
            Block::Paragraph(paragraph) => match &paragraph.role {
                Role::ListItem { marker, .. } => {
                    let text = inline_text(&paragraph.inlines, context, false);
                    if text.is_empty() {
                        continue;
                    }
                    format!("{}{text}", marker_prefix(marker, true))
                }
                Role::Body | Role::Title | Role::Heading(_) => {
                    inline_text(&paragraph.inlines, context, false)
                }
            },
            Block::Table(table) => nested_table_text(table),
            Block::PageBreak => continue,
        };
        if !part.is_empty() {
            parts.push(part);
        }
    }
    parts.join("<br>")
}

fn nested_table_text(table: &Table) -> String {
    Grid::of(table)
        .rows
        .iter()
        .filter(|row| !row.is_empty())
        .map(|row| row.join(" / "))
        .collect::<Vec<_>>()
        .join("<br>")
}

fn render_notes(notes: &[Note], heading_shift: u8) -> String {
    let mut out = String::new();
    let mut previous_spanned_blocks = false;
    for (index, note) in notes.iter().enumerate() {
        let (text, spanned_blocks) = render_note(index, note, heading_shift);
        if index > 0 {
            out.push_str(if previous_spanned_blocks {
                "\n\n"
            } else {
                "\n"
            });
        }
        out.push_str(&text);
        previous_spanned_blocks = spanned_blocks;
    }
    out
}

fn render_note(index: usize, note: &Note, heading_shift: u8) -> (String, bool) {
    let label = format!("[^{}]:", index.saturating_add(1));
    let mut lists = Layout {
        open: Vec::new(),
        heading_shift,
    };
    let mut rendered: Vec<(String, Kind)> = note
        .blocks
        .iter()
        .filter_map(|block| render_block(block, &mut lists))
        .collect();
    let spanned_blocks = rendered.len() > 1;
    let first = match rendered.first() {
        Some((_, Kind::Body)) => Some(rendered.remove(0).0),
        _ => None,
    };
    let mut rest = Blocks::default();
    for (text, kind) in &rendered {
        rest.push(text, *kind);
    }
    let text = match (first, rest.is_empty()) {
        (Some(first), true) => format!("{label} {}", indent_lines(&first, true)),
        (Some(first), false) => format!(
            "{label} {}\n\n{}",
            indent_lines(&first, true),
            indent_lines(&rest.text, false)
        ),
        (None, true) => label,
        (None, false) => format!("{label}\n{}", indent_lines(&rest.text, false)),
    };
    (text, spanned_blocks)
}

fn indent_lines(text: &str, skip_first: bool) -> String {
    text.split('\n')
        .enumerate()
        .map(|(index, line)| {
            if (index == 0 && skip_first) || line.is_empty() {
                line.to_string()
            } else {
                format!("{NOTE_INDENT}{line}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn inline_text(inlines: &[Inline], context: Context, line_start: bool) -> String {
    let mut pieces = Vec::new();
    flatten(inlines, context, false, &mut pieces);
    let pieces = trim_edges(merge(pieces));
    render_pieces(&pieces, context, line_start)
}

fn flatten(inlines: &[Inline], context: Context, in_link: bool, pieces: &mut Vec<Piece>) {
    for inline in inlines {
        match inline {
            Inline::Text { text, style } => push_text(text, *style, pieces),
            Inline::LineBreak => pieces.push(Piece::Break),
            Inline::NoteRef(index) => {
                pieces.push(Piece::Atom(format!("[^{}]", index.saturating_add(1))));
            }
            Inline::Image { alt, target } => {
                pieces.push(Piece::Atom(image_atom(alt, target.as_deref(), context)));
            }
            Inline::Link { target, inlines } => {
                if in_link {
                    flatten(inlines, context, true, pieces);
                } else if let Some(atom) = link_atom(target, inlines, context) {
                    pieces.push(Piece::Atom(atom));
                }
            }
        }
    }
}

fn push_text(text: &str, style: TextStyle, pieces: &mut Vec<Piece>) {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    for (index, segment) in normalized.split('\n').enumerate() {
        if index > 0 {
            pieces.push(Piece::Break);
        }
        if !segment.is_empty() {
            pieces.push(Piece::Text {
                text: segment.to_string(),
                style,
            });
        }
    }
}

fn merge(pieces: Vec<Piece>) -> Vec<Piece> {
    let mut merged: Vec<Piece> = Vec::new();
    for piece in pieces {
        if let Piece::Text { text, style } = &piece
            && let Some(Piece::Text {
                text: previous,
                style: previous_style,
            }) = merged.last_mut()
            && previous_style == style
        {
            previous.push_str(text);
            continue;
        }
        merged.push(piece);
    }
    merged
}

fn is_blank(piece: &Piece) -> bool {
    match piece {
        Piece::Break => true,
        Piece::Text { text, .. } => text.trim().is_empty(),
        Piece::Atom(_) => false,
    }
}

fn trim_edges(mut pieces: Vec<Piece>) -> Vec<Piece> {
    while pieces.last().is_some_and(is_blank) {
        pieces.pop();
    }
    let leading = pieces.iter().take_while(|piece| is_blank(piece)).count();
    pieces.drain(..leading);
    if let Some(Piece::Text { text, .. }) = pieces.first_mut() {
        *text = text.trim_start().to_string();
    }
    if let Some(Piece::Text { text, .. }) = pieces.last_mut() {
        *text = text.trim_end().to_string();
    }
    pieces
}

fn render_pieces(pieces: &[Piece], context: Context, line_start: bool) -> String {
    let in_table = context.mode == Mode::Cell;
    let mut out = String::new();
    let mut at_line_start = line_start;
    let mut skip_space = false;
    for piece in pieces {
        match piece {
            Piece::Text { text, style } => {
                let text = if at_line_start || skip_space {
                    text.trim_start()
                } else {
                    text.as_str()
                };
                if text.is_empty() {
                    continue;
                }
                skip_space = false;
                let core = text.trim();
                if core.is_empty() {
                    out.push_str(text);
                    continue;
                }
                let lead_length = text.len().saturating_sub(text.trim_start().len());
                let trail_start = lead_length.saturating_add(core.len());
                out.push_str(text.get(..lead_length).unwrap_or_default());
                let (open, close) = delimiters(*style);
                out.push_str(&open);
                let escape_start = at_line_start && open.is_empty() && !in_table;
                out.push_str(&escape(core, in_table, escape_start));
                out.push_str(&close);
                out.push_str(text.get(trail_start..).unwrap_or_default());
                at_line_start = false;
            }
            Piece::Break => {
                if !at_line_start {
                    out.truncate(out.trim_end().len());
                }
                match context.mode {
                    Mode::Block => {
                        out.push_str("\\\n");
                        out.push_str(&" ".repeat(context.indent));
                        at_line_start = true;
                    }
                    Mode::Heading => {
                        out.push(' ');
                        skip_space = true;
                    }
                    Mode::Cell => {
                        out.push_str("<br>");
                        skip_space = true;
                    }
                }
            }
            Piece::Atom(atom) => {
                if atom.starts_with('[') && out.ends_with('!') {
                    out.pop();
                    out.push_str("\\!");
                }
                out.push_str(atom);
                at_line_start = false;
                skip_space = false;
            }
        }
    }
    out
}

fn delimiters(style: TextStyle) -> (String, String) {
    let stars = match (style.bold, style.italic) {
        (true, true) => "***",
        (true, false) => "**",
        (false, true) => "*",
        (false, false) => "",
    };
    let strike = if style.strike { "~~" } else { "" };
    (format!("{strike}{stars}"), format!("{stars}{strike}"))
}

fn link_atom(target: &str, inlines: &[Inline], context: Context) -> Option<String> {
    let mut pieces = Vec::new();
    flatten(inlines, context, true, &mut pieces);
    let pieces = trim_edges(merge(pieces));
    let mut label = render_pieces(&pieces, context, false);
    if label.is_empty() {
        if target.is_empty() {
            return None;
        }
        let flat = target.replace(['\r', '\n'], " ");
        label = escape(&flat, context.mode == Mode::Cell, false);
    }
    Some(format!(
        "[{label}]({})",
        destination(target, context.mode == Mode::Cell)
    ))
}

fn image_atom(alt: &str, target: Option<&str>, context: Context) -> String {
    let in_table = context.mode == Mode::Cell;
    let flat = alt.replace(['\r', '\n'], " ");
    let destination = target.map_or_else(String::new, |target| destination(target, in_table));
    format!("![{}]({destination})", escape(&flat, in_table, false))
}

fn destination(target: &str, in_table: bool) -> String {
    let wrap = target.contains([' ', '(', ')', '<', '>']);
    let mut out = String::new();
    for character in target.chars() {
        match character {
            '<' if wrap => out.push_str("%3C"),
            '>' if wrap => out.push_str("%3E"),
            '\\' => out.push_str("%5C"),
            '\n' => out.push_str("%0A"),
            '\r' => out.push_str("%0D"),
            '\t' => out.push_str("%09"),
            '|' if in_table => out.push_str("\\|"),
            other => out.push(other),
        }
    }
    if wrap { format!("<{out}>") } else { out }
}

fn escape(text: &str, in_table: bool, line_start: bool) -> String {
    let mut out = String::with_capacity(text.len());
    for (index, character) in text.char_indices() {
        let rest = text
            .get(index.saturating_add(character.len_utf8())..)
            .unwrap_or_default();
        let needs_escape = match character {
            '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '~' => true,
            '|' => in_table,
            '!' => rest.starts_with('['),
            '&' => starts_entity(rest),
            '#' | '+' | '-' | '=' => line_start && index == 0,
            '.' | ')' => {
                line_start
                    && follows_digits(text, index)
                    && rest.chars().next().is_none_or(char::is_whitespace)
            }
            _ => false,
        };
        if needs_escape {
            out.push('\\');
        }
        out.push(character);
    }
    out
}

fn follows_digits(text: &str, index: usize) -> bool {
    text.get(..index)
        .is_some_and(|before| !before.is_empty() && before.chars().all(|c| c.is_ascii_digit()))
}

fn starts_entity(rest: &str) -> bool {
    let body = match rest.strip_prefix('#') {
        Some(numeric) => numeric.strip_prefix(['x', 'X']).unwrap_or(numeric),
        None => {
            if !rest.starts_with(|c: char| c.is_ascii_alphabetic()) {
                return false;
            }
            rest
        }
    };
    let name_length = body
        .find(|c: char| !c.is_ascii_alphanumeric())
        .unwrap_or(body.len());
    name_length > 0
        && body
            .get(name_length..)
            .is_some_and(|tail| tail.starts_with(';'))
}

#[cfg(test)]
#[path = "markdown.test.rs"]
mod tests;
