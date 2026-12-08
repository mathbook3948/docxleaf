use std::collections::HashSet;
use std::mem;

use crate::model::Block;
use crate::model::Document;
use crate::model::Inline;

pub(crate) fn is_anchor_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '_' | '-'))
}

pub(crate) fn resolve(document: &mut Document) {
    let mut targets = HashSet::new();
    for_each_inlines(document, &mut |inlines, _| {
        collect_targets(inlines, &mut targets)
    });
    let mut placed = HashSet::new();
    for_each_inlines(document, &mut |inlines, running| {
        place_anchors(inlines, running, &targets, &mut placed);
    });
    for_each_inlines(document, &mut |inlines, _| {
        unwrap_dangling(inlines, &placed)
    });
}

fn for_each_inlines(document: &mut Document, visit: &mut impl FnMut(&mut Vec<Inline>, bool)) {
    walk(&mut document.blocks, false, visit);
    for note in &mut document.notes {
        walk(&mut note.blocks, false, visit);
    }
    for comment in &mut document.comments {
        walk(&mut comment.blocks, false, visit);
        for reply in &mut comment.replies {
            walk(&mut reply.blocks, false, visit);
        }
    }
    for blocks in &mut document.running {
        walk(blocks, true, visit);
    }
}

fn walk(blocks: &mut [Block], running: bool, visit: &mut impl FnMut(&mut Vec<Inline>, bool)) {
    for block in blocks {
        match block {
            Block::Paragraph(paragraph) => visit(&mut paragraph.inlines, running),
            Block::Table(table) => {
                for cell in table.rows.iter_mut().flat_map(|row| &mut row.cells) {
                    walk(&mut cell.blocks, running, visit);
                }
            }
            Block::PageBreak | Block::SectionEnd | Block::Math(_) => {}
        }
    }
}

fn collect_targets(inlines: &[Inline], targets: &mut HashSet<String>) {
    for inline in inlines {
        if let Inline::Link { target, inlines } = inline {
            if let Some(name) = target.strip_prefix('#') {
                targets.insert(name.to_string());
            }
            collect_targets(inlines, targets);
        }
    }
}

fn place_anchors(
    inlines: &mut Vec<Inline>,
    running: bool,
    targets: &HashSet<String>,
    placed: &mut HashSet<String>,
) {
    inlines.retain_mut(|inline| match inline {
        Inline::Anchor(name) => {
            !running && targets.contains(name.as_str()) && placed.insert(name.clone())
        }
        Inline::Link { inlines, .. } => {
            place_anchors(inlines, running, targets, placed);
            true
        }
        _ => true,
    });
}

fn unwrap_dangling(inlines: &mut Vec<Inline>, placed: &HashSet<String>) {
    let needs_unwrap = inlines
        .iter()
        .any(|inline| matches!(inline, Inline::Link { target, .. } if is_dangling(target, placed)));
    if !needs_unwrap {
        return;
    }
    let old = mem::take(inlines);
    for inline in old {
        match inline {
            Inline::Link {
                target,
                inlines: inner,
            } if is_dangling(&target, placed) => {
                inlines.extend(inner);
            }
            other => inlines.push(other),
        }
    }
}

fn is_dangling(target: &str, placed: &HashSet<String>) -> bool {
    target
        .strip_prefix('#')
        .is_some_and(|name| !placed.contains(name))
}

#[cfg(test)]
#[path = "anchors.test.rs"]
mod tests;
