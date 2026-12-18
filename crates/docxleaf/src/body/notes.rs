use std::collections::HashMap;
use std::collections::HashSet;
use std::mem;

use crate::model::Block;
use crate::model::Comment;
use crate::model::Inline;
use crate::model::Note;
use crate::model::NoteKind;
use crate::model::Reply;
use crate::package::Part;
use crate::xml::Element;
use crate::xml::Ns;

use super::Content;
use super::Piece;
use super::Reader;

pub(super) struct NoteSource<'e> {
    kind: NoteKind,
    part: Option<&'e Part>,
    by_id: HashMap<&'e str, Element<'e>>,
}

impl<'e> NoteSource<'e> {
    pub(super) fn new(kind: NoteKind, part: Option<&'e Part>, name: &str) -> Self {
        let mut by_id = HashMap::new();
        for note in part
            .into_iter()
            .flat_map(|part| part.root().elements())
            .filter(|element| element.is(Ns::W, name))
        {
            if let Some(id) = note.attribute(Ns::W, "id") {
                by_id.entry(id.trim()).or_insert(note);
            }
        }
        Self { kind, part, by_id }
    }

    fn find(&self, id: &str) -> Option<(&'e Part, Element<'e>)> {
        Some((self.part?, self.by_id.get(id).copied()?))
    }
}

struct CommentEntry<'e> {
    element: Element<'e>,
    order: usize,
    author: String,
    parent: Option<String>,
    resolved: bool,
}

pub(super) struct CommentSource<'e> {
    part: Option<&'e Part>,
    entries: HashMap<String, CommentEntry<'e>>,
}

impl<'e> CommentSource<'e> {
    pub(super) fn new(part: Option<&'e Part>, extended: Option<&Part>) -> Self {
        let mut extra: HashMap<&str, (Option<&str>, bool)> = HashMap::new();
        for entry in extended
            .into_iter()
            .flat_map(|part| part.root().elements())
            .filter(|element| element.is(Ns::W15, "commentEx"))
        {
            if let Some(para_id) = entry.attribute(Ns::W15, "paraId") {
                let resolved = matches!(entry.attribute(Ns::W15, "done"), Some("1" | "true"));
                extra
                    .entry(para_id)
                    .or_insert((entry.attribute(Ns::W15, "paraIdParent"), resolved));
            }
        }
        let mut found: Vec<(&str, Element<'e>, Option<&str>)> = Vec::new();
        for comment in part
            .into_iter()
            .flat_map(|part| part.root().elements())
            .filter(|element| element.is(Ns::W, "comment"))
        {
            if let Some(id) = comment.attribute(Ns::W, "id") {
                let para_id = comment
                    .elements()
                    .filter(|element| element.is(Ns::W, "p"))
                    .last()
                    .and_then(|last| last.attribute(Ns::W14, "paraId"));
                found.push((id.trim(), comment, para_id));
            }
        }
        let mut id_of_para: HashMap<&str, &str> = HashMap::new();
        for (id, _, para_id) in &found {
            if let Some(para_id) = para_id {
                id_of_para.entry(para_id).or_insert(id);
            }
        }
        let mut entries = HashMap::new();
        for (order, (id, element, para_id)) in found.iter().enumerate() {
            let (parent, resolved) = para_id.and_then(|para_id| extra.get(para_id)).map_or(
                (None, false),
                |(parent, resolved)| {
                    (
                        parent
                            .and_then(|parent| id_of_para.get(parent))
                            .filter(|parent| *parent != id)
                            .map(|parent| (*parent).to_string()),
                        *resolved,
                    )
                },
            );
            entries
                .entry((*id).to_string())
                .or_insert_with(|| CommentEntry {
                    element: *element,
                    order,
                    author: element
                        .attribute(Ns::W, "author")
                        .unwrap_or_default()
                        .to_string(),
                    parent,
                    resolved,
                });
        }
        Self { part, entries }
    }
}

fn topmost_referenced<'a>(
    id: &'a str,
    entries: &'a HashMap<String, CommentEntry<'_>>,
    referenced: &HashMap<String, usize>,
    tops: &mut HashMap<&'a str, Option<usize>>,
) -> Option<usize> {
    let mut path: Vec<&'a str> = Vec::new();
    let mut on_path: HashSet<&'a str> = HashSet::new();
    let mut above = None;
    let mut current = Some(id);
    while let Some(id) = current {
        if let Some(known) = tops.get(id) {
            above = *known;
            break;
        }
        if !on_path.insert(id) {
            break;
        }
        path.push(id);
        current = entries.get(id).and_then(|entry| entry.parent.as_deref());
    }
    for id in path.into_iter().rev() {
        above = above.or_else(|| referenced.get(id).copied());
        tops.insert(id, above);
    }
    above
}

pub(super) struct ReferencedComment {
    id: String,
    blocks: Vec<Block>,
}

pub(super) fn remap_inlines(inlines: &mut Vec<Inline>, map: &[Option<usize>]) {
    inlines.retain_mut(|inline| match inline {
        Inline::CommentRef(index) => match map.get(*index).copied().flatten() {
            Some(number) => {
                *index = number;
                true
            }
            None => false,
        },
        Inline::Link { inlines, .. } => {
            remap_inlines(inlines, map);
            true
        }
        _ => true,
    });
}

impl<'e> Reader<'_, 'e> {
    pub(super) fn note_reference(
        &mut self,
        kind: NoteKind,
        reference: Element<'_>,
        content: &mut Content,
    ) {
        let Some(id) = reference.attribute(Ns::W, "id").map(str::trim) else {
            return;
        };
        let key = (kind, id.to_string());
        let index = match self.note_index.get(&key) {
            Some(index) => *index,
            None => {
                let Some((part, note)) = self
                    .note_sources
                    .iter()
                    .find(|source| source.kind == kind)
                    .and_then(|source| source.find(id))
                else {
                    return;
                };
                let index = self.notes.len();
                self.note_index.insert(key, index);
                self.notes.push(Note {
                    kind,
                    blocks: Vec::new(),
                });
                let blocks = self.detached_blocks(part, note);
                if let Some(slot) = self.notes.get_mut(index) {
                    slot.blocks = blocks;
                }
                index
            }
        };
        content.push(&mut self.fields, Piece::Inline(Inline::NoteRef(index)));
    }

    pub(super) fn comment_reference(&mut self, reference: Element<'_>, content: &mut Content) {
        let Some(id) = reference.attribute(Ns::W, "id").map(str::trim) else {
            return;
        };
        let index = match self.comment_index.get(id) {
            Some(index) => *index,
            None => {
                let Some((part, element)) = self.comment_source.part.zip(
                    self.comment_source
                        .entries
                        .get(id)
                        .map(|entry| entry.element),
                ) else {
                    return;
                };
                let index = self.referenced_comments.len();
                self.comment_index.insert(id.to_string(), index);
                self.referenced_comments.push(ReferencedComment {
                    id: id.to_string(),
                    blocks: Vec::new(),
                });
                let blocks = self.detached_blocks(part, element);
                if let Some(slot) = self.referenced_comments.get_mut(index) {
                    slot.blocks = blocks;
                }
                index
            }
        };
        content.push(&mut self.fields, Piece::Inline(Inline::CommentRef(index)));
    }

    pub(super) fn finish_comments(&mut self) -> (Vec<Comment>, Vec<Option<usize>>) {
        let entries = &self.comment_source.entries;
        let referenced = mem::take(&mut self.referenced_comments);
        let mut tops: HashMap<&str, Option<usize>> = HashMap::new();
        let settled: Vec<usize> = referenced
            .iter()
            .enumerate()
            .map(|(index, comment)| {
                topmost_referenced(&comment.id, entries, &self.comment_index, &mut tops)
                    .unwrap_or(index)
            })
            .collect();
        let mut comments: Vec<Comment> = Vec::new();
        let mut map: Vec<Option<usize>> = vec![None; referenced.len()];
        let mut replies: HashMap<usize, Vec<(usize, Reply)>> = HashMap::new();
        for (index, (comment, owner)) in referenced.into_iter().zip(&settled).enumerate() {
            let Some(entry) = entries.get(&comment.id) else {
                continue;
            };
            if *owner == index {
                if let Some(slot) = map.get_mut(index) {
                    *slot = Some(comments.len());
                }
                comments.push(Comment {
                    author: entry.author.clone(),
                    blocks: comment.blocks,
                    resolved: entry.resolved,
                    replies: Vec::new(),
                });
            } else {
                replies.entry(*owner).or_default().push((
                    entry.order,
                    Reply {
                        author: entry.author.clone(),
                        blocks: comment.blocks,
                    },
                ));
            }
        }
        for (owner, mut found) in replies {
            found.sort_by_key(|(order, _)| *order);
            let slot = map
                .get(owner)
                .copied()
                .flatten()
                .and_then(|number| comments.get_mut(number));
            if let Some(comment) = slot {
                comment.replies = found.into_iter().map(|(_, reply)| reply).collect();
            }
        }
        (comments, map)
    }
}

#[cfg(test)]
#[path = "notes.test.rs"]
mod tests;
