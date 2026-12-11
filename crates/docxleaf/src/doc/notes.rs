use crate::model::NoteKind;

use super::u32_at;

const REFERENCE: usize = 4 + 2;

#[derive(Default)]
pub(super) struct Notes {
    references: Vec<(u32, NoteKind, usize)>,
    footnotes: Vec<u32>,
    endnotes: Vec<u32>,
}

impl Notes {
    pub(super) fn read(table: &[u8], footnotes: Plcs, endnotes: Plcs) -> Self {
        let mut notes = Self::default();
        for (kind, plcs) in [
            (NoteKind::Footnote, footnotes),
            (NoteKind::Endnote, endnotes),
        ] {
            let count = super::slice(table, plcs.references)
                .map_or(0, |plc| plc.len().saturating_sub(4) / REFERENCE);
            let plc = super::slice(table, plcs.references).unwrap_or_default();
            for index in 0..count {
                #[cfg(test)]
                super::worked(1);
                if let Some(cp) = u32_at(plc, index * 4) {
                    notes.references.push((cp, kind, index));
                }
            }
            let texts = super::slice(table, plcs.texts).unwrap_or_default();
            let starts: Vec<u32> = texts
                .as_chunks::<4>()
                .0
                .iter()
                .map_while(|cp| u32::from_le_bytes(*cp).checked_add(plcs.story))
                .collect();
            match kind {
                NoteKind::Footnote => notes.footnotes = starts,
                NoteKind::Endnote => notes.endnotes = starts,
            }
        }
        notes.references.sort_by_key(|(cp, _, _)| *cp);
        notes
    }

    pub(super) fn references(&self) -> &[(u32, NoteKind, usize)] {
        &self.references
    }

    pub(super) fn text(&self, kind: NoteKind, index: usize) -> Option<(u32, u32)> {
        let starts = match kind {
            NoteKind::Footnote => &self.footnotes,
            NoteKind::Endnote => &self.endnotes,
        };
        let start = *starts.get(index)?;
        let end = *starts.get(index + 1)?;
        (start < end).then_some((start, end))
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Plcs {
    pub(super) references: (u32, u32),
    pub(super) texts: (u32, u32),
    pub(super) story: u32,
}
