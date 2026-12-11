use std::collections::HashMap;

use crate::model::Section;
use crate::model::SectionStart;

use super::properties::Sprms;
use super::slice;
use super::u16_at;
use super::u32_at;

const SED: usize = 12;
const NO_SEPX: u32 = 0xFFFF_FFFF;
const BREAK_KIND: u16 = 0x3009;

#[derive(Default)]
pub(super) struct Sections {
    ends: Vec<(u32, SectionStart)>,
}

impl Sections {
    pub(super) fn read(word: &[u8], table: &[u8], plc: (u32, u32)) -> Self {
        let Some(plc) = slice(table, plc) else {
            return Self::default();
        };
        let count = plc.len().saturating_sub(4) / (4 + SED);
        let mut ends = Vec::with_capacity(count);
        let mut starts = HashMap::new();
        for index in 0..count {
            #[cfg(test)]
            super::worked(1);
            let (Some(end), Some(sepx)) = (
                u32_at(plc, (index + 1) * 4),
                u32_at(plc, (count + 1) * 4 + index * SED + 2),
            ) else {
                break;
            };
            let start = *starts.entry(sepx).or_insert_with(|| start_of(word, sepx));
            ends.push((end, start));
        }
        ends.sort_by_key(|(end, _)| *end);
        Self { ends }
    }

    pub(super) fn ending_at(&self, cp: u32) -> Option<Option<SectionStart>> {
        let index = self.ends.partition_point(|(end, _)| *end < cp);
        self.ends
            .get(index)
            .filter(|(end, _)| *end == cp)
            .map(|_| self.ends.get(index + 1).map(|(_, start)| *start))
    }

    pub(super) fn model(&self) -> Vec<Section> {
        let mut sections: Vec<Section> = self
            .ends
            .iter()
            .map(|(_, start)| Section {
                start: *start,
                ..Section::default()
            })
            .collect();
        if sections.is_empty() {
            sections.push(Section::default());
        }
        sections
    }
}

fn start_of(word: &[u8], sepx: u32) -> SectionStart {
    let grpprl = usize::try_from(sepx)
        .ok()
        .filter(|_| sepx != NO_SEPX)
        .and_then(|at| {
            let size = usize::from(u16_at(word, at)?);
            word.get(at + 2..(at + 2).checked_add(size)?)
        })
        .unwrap_or_default();
    let mut start = SectionStart::NextPage;
    for (code, operand) in Sprms::new(grpprl) {
        #[cfg(test)]
        super::worked(1);
        if code == BREAK_KIND {
            start = match operand.first() {
                Some(0 | 1) => SectionStart::Continuous,
                Some(3) => SectionStart::EvenPage,
                Some(4) => SectionStart::OddPage,
                _ => SectionStart::NextPage,
            };
        }
    }
    start
}
