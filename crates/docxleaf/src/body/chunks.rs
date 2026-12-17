use std::collections::HashMap;

use crate::error::Error;
use crate::error::ErrorKind;
use crate::flat;
use crate::html;
use crate::model::Block;
use crate::model::Document;
use crate::model::ImageTarget;
use crate::model::Inline;
use crate::model::Note;
use crate::model::for_each_inlines_in;
use crate::package::Package;
use crate::package::Part;
use crate::rtf;
use crate::xml::Element;
use crate::xml::Ns;

use super::Mode;
use super::Reader;
use super::read_as;

#[derive(Default)]
pub(super) struct Chunk {
    blocks: Vec<Block>,
    notes: Vec<Note>,
}

pub(super) struct Chunks<'e> {
    part: &'e Part,
    names: HashMap<String, String>,
    loaded: HashMap<String, Chunk>,
}

impl<'e> Chunks<'e> {
    pub(super) fn none(part: &'e Part) -> Self {
        Self {
            part,
            names: HashMap::new(),
            loaded: HashMap::new(),
        }
    }

    fn take(&mut self, part: &Part, id: &str) -> Chunk {
        if !std::ptr::eq(self.part, part) {
            return Chunk::default();
        }
        self.names
            .get(id)
            .and_then(|name| self.loaded.remove(name))
            .unwrap_or_default()
    }
}

pub(super) fn load_chunks<'e>(
    package: &mut Package<'_>,
    document: &'e Part,
) -> Result<Chunks<'e>, Error> {
    let mut chunks = Chunks::none(document);
    for (id, name) in document.alt_chunks() {
        if !chunks.loaded.contains_key(&name)
            && let Ok(Some(bytes)) = package.part_bytes(&name)
        {
            let content_type = package
                .content_type(&name)
                .ok()
                .flatten()
                .unwrap_or_default();
            let chunk = match nested_document(package, &bytes)? {
                Some(document) => Chunk {
                    blocks: document.blocks,
                    notes: document.notes,
                },
                None if rtf::is_rtf(&bytes) => {
                    let read = rtf::read(&bytes, package.limits());
                    Chunk {
                        blocks: read.blocks,
                        notes: read.notes,
                    }
                }
                None => Chunk {
                    blocks: html::read_chunk(&bytes, &content_type, package.limits()),
                    notes: Vec::new(),
                },
            };
            chunks.loaded.insert(name.clone(), chunk);
        }
        chunks.names.insert(id, name);
    }
    Ok(chunks)
}

fn nested_document(package: &mut Package<'_>, bytes: &[u8]) -> Result<Option<Document>, Error> {
    let limits = package.nested_limits();
    let mut nested = if bytes.starts_with(b"PK") {
        Package::open(bytes, &limits)
    } else if flat::is_package(bytes) {
        match flat::parts(bytes, &limits) {
            Some(parts) => Package::from_parts(parts, &limits),
            None => return Ok(None),
        }
    } else {
        return Ok(None);
    };
    let read = match &mut nested {
        Ok(nested) => read_as(nested, Mode::Chunk),
        Err(error) => Err(error.clone()),
    };
    if let Ok(nested) = &nested {
        package.absorb(nested)?;
    }
    match read {
        Ok(mut document) => {
            rebase(&mut document.blocks, 0);
            for note in &mut document.notes {
                rebase(&mut note.blocks, 0);
            }
            Ok(Some(document))
        }
        Err(error) if error.kind() == ErrorKind::LimitExceeded => Err(error),
        Err(_) => Ok(None),
    }
}

fn rebase(blocks: &mut [Block], notes: usize) {
    for_each_inlines_in(blocks, &mut |inlines| rebase_inlines(inlines, notes));
}

fn rebase_inlines(inlines: &mut Vec<Inline>, notes: usize) {
    inlines.retain_mut(|inline| match inline {
        Inline::CommentRef(_) => false,
        Inline::NoteRef(index) => {
            *index = index.saturating_add(notes);
            true
        }
        Inline::Image { target, .. } => {
            if matches!(target, Some(ImageTarget::Part(_))) {
                *target = None;
            }
            true
        }
        Inline::Link { inlines, .. } => {
            rebase_inlines(inlines, notes);
            true
        }
        _ => true,
    });
}

impl<'e> Reader<'_, 'e> {
    pub(super) fn alt_chunk(&mut self, element: Element<'e>, blocks: &mut Vec<Block>) {
        if let Some(id) = element.attribute(Ns::R, "id") {
            let Chunk {
                blocks: mut chunk,
                notes,
            } = self.chunks.take(self.part, id.trim());
            if !chunk.is_empty() {
                self.flush_drop_cap(blocks);
                self.lists.close();
                if !notes.is_empty() {
                    let offset = self.notes.len();
                    rebase(&mut chunk, offset);
                    for mut note in notes {
                        rebase(&mut note.blocks, offset);
                        self.notes.push(note);
                    }
                }
                blocks.extend(chunk);
            }
        }
    }
}
