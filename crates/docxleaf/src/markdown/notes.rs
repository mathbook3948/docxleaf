use crate::model::Block;
use crate::model::Comment;
use crate::model::Document;
use crate::model::Note;

use super::Blocks;
use super::Kind;
use super::Layout;
use super::inline::escape;
use super::render_block;

const NOTE_INDENT: &str = "    ";

pub(super) fn render_definitions(document: &Document, heading_shift: u8) -> String {
    let notes = document
        .notes
        .iter()
        .enumerate()
        .map(|(index, note)| render_note(index, note, heading_shift));
    let comments = document
        .comments
        .iter()
        .enumerate()
        .map(|(index, comment)| render_comment(index, comment, heading_shift));
    let mut out = String::new();
    let mut previous_spanned_blocks = None;
    for (text, spanned_blocks) in notes.chain(comments) {
        if let Some(previous) = previous_spanned_blocks {
            out.push_str(if previous { "\n\n" } else { "\n" });
        }
        out.push_str(&text);
        previous_spanned_blocks = Some(spanned_blocks);
    }
    out
}

fn render_note(index: usize, note: &Note, heading_shift: u8) -> (String, bool) {
    let label = format!("[^{}]:", index.saturating_add(1));
    let rendered = render_blocks(&note.blocks, heading_shift);
    definition(&label, rendered, Vec::new())
}

fn render_comment(index: usize, comment: &Comment, heading_shift: u8) -> (String, bool) {
    let label = format!("[^c{}]:", index.saturating_add(1));
    let author = if comment.resolved && !comment.author.is_empty() {
        format!("{} (resolved)", escape(&comment.author, false, false))
    } else {
        escape(&comment.author, false, false)
    };
    let rendered = with_author(&author, render_blocks(&comment.blocks, heading_shift));
    let replies = comment
        .replies
        .iter()
        .filter_map(|reply| {
            let author = escape(&reply.author, false, false);
            let mut parts = Blocks::default();
            for (text, kind) in with_author(&author, render_blocks(&reply.blocks, heading_shift)) {
                parts.push(&text, kind);
            }
            (!parts.is_empty()).then(|| parts.take())
        })
        .collect();
    definition(&label, rendered, replies)
}

fn render_blocks(blocks: &[Block], heading_shift: u8) -> Vec<(String, Kind)> {
    let mut lists = Layout {
        open: Vec::new(),
        heading_shift,
    };
    blocks
        .iter()
        .filter_map(|block| render_block(block, &mut lists))
        .collect()
}

fn with_author(author: &str, mut rendered: Vec<(String, Kind)>) -> Vec<(String, Kind)> {
    if author.is_empty() {
        return rendered;
    }
    let prefix = format!("**{author}**:");
    match rendered.first_mut() {
        Some((text, Kind::Body)) => *text = format!("{prefix} {text}"),
        _ => rendered.insert(0, (prefix, Kind::Body)),
    }
    rendered
}

fn definition(
    label: &str,
    mut rendered: Vec<(String, Kind)>,
    extra: Vec<String>,
) -> (String, bool) {
    let spanned_blocks = rendered.len() > 1 || !extra.is_empty();
    let first = match rendered.first() {
        Some((_, Kind::Body)) => Some(rendered.remove(0).0),
        _ => None,
    };
    let mut rest = Blocks::default();
    for (text, kind) in &rendered {
        rest.push(text, *kind);
    }
    for text in &extra {
        rest.push(text, Kind::Other);
    }
    let rest_empty = rest.is_empty();
    let rest = rest.take();
    let text = match (first, rest_empty) {
        (Some(first), true) => format!("{label} {}", indent_lines(&first, true)),
        (Some(first), false) => format!(
            "{label} {}\n\n{}",
            indent_lines(&first, true),
            indent_lines(&rest, false)
        ),
        (None, true) => label.to_string(),
        (None, false) => format!("{label}\n{}", indent_lines(&rest, false)),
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

#[cfg(test)]
#[path = "notes.test.rs"]
mod tests;
