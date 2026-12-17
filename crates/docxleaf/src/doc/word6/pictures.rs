use std::collections::HashMap;

use super::u16_at;
use super::u32_at;

const OLD_HEADER_SIZE: usize = 4;
const OLD_MAPPING_MODE: usize = 6;
const FIRST_METAFILE_MODE: u16 = 1;
const LAST_METAFILE_MODE: u16 = 8;
const HEADER: usize = 0x44;
const HEADER_SIZE: usize = 4;
const MAPPING_MODE: usize = 6;
const SHAPE: u16 = 0x64;
const RECORD: usize = 8;
const ENTRY: u16 = 0xF007;
const ENTRY_VERSION: u16 = 2;
const ENTRY_HEADER: usize = 36;
const ENTRY_WINDOWS_KIND: usize = 0;
const ENTRY_MAC_KIND: usize = 1;
const ENTRY_SIZE: usize = 20;
const ENTRY_REFERENCES: usize = 24;
const WMF_KIND: u8 = 3;
const WMF: u16 = 0xF01B;
const WMF_INSTANCE: u16 = 0x216;
const UID: usize = 16;
const METAFILE_HEADER: usize = 34;
const METAFILE_SAVED: usize = 28;
const METAFILE_COMPRESSION: usize = 32;
const METAFILE_FILTER: usize = 33;
const NOT_COMPRESSED: u8 = 0xFE;
const NO_FILTER: u8 = 0xFE;

pub(super) struct Pictures<'w> {
    word: &'w [u8],
    pub(super) data: Vec<u8>,
    placed: HashMap<u32, Option<u32>>,
    budget: usize,
}

impl<'w> Pictures<'w> {
    pub(super) fn new(word: &'w [u8]) -> Self {
        Self {
            word,
            data: Vec::new(),
            placed: HashMap::new(),
            budget: word.len(),
        }
    }

    pub(super) fn place(&mut self, fc: u32) -> Option<u32> {
        if let Some(placed) = self.placed.get(&fc) {
            return *placed;
        }
        let placed = self.copy(fc);
        self.placed.insert(fc, placed);
        placed
    }

    fn copy(&mut self, fc: u32) -> Option<u32> {
        let word = self.word;
        let at = usize::try_from(fc).ok()?;
        let length = usize::try_from(u32_at(word, at)?).ok()?;
        let header = usize::from(u16_at(word, at + OLD_HEADER_SIZE)?);
        let mode = u16_at(word, at + OLD_MAPPING_MODE)?;
        if header < OLD_MAPPING_MODE + 2
            || !(FIRST_METAFILE_MODE..=LAST_METAFILE_MODE).contains(&mode)
        {
            return None;
        }
        let metafile = word.get(at.checked_add(header)?..at.checked_add(length)?)?;
        if metafile.is_empty() {
            return None;
        }
        let blip = UID + METAFILE_HEADER + metafile.len();
        let entry = ENTRY_HEADER + RECORD + blip;
        let total = HEADER + RECORD + entry;
        if total > self.budget {
            return None;
        }
        self.budget -= total;
        #[cfg(test)]
        crate::work::Work::Doc.add(total);
        let size = |value: usize| u32::try_from(value).ok();
        let start = size(self.data.len())?;
        let mut picture = vec![0u8; HEADER];
        picture[..HEADER_SIZE].copy_from_slice(&size(total)?.to_le_bytes());
        picture[HEADER_SIZE..HEADER_SIZE + 2]
            .copy_from_slice(&u16::try_from(HEADER).ok()?.to_le_bytes());
        picture[MAPPING_MODE..MAPPING_MODE + 2].copy_from_slice(&SHAPE.to_le_bytes());
        record(
            &mut picture,
            ENTRY_VERSION | (u16::from(WMF_KIND) << 4),
            ENTRY,
            entry,
        )?;
        let mut fields = [0u8; ENTRY_HEADER];
        fields[ENTRY_WINDOWS_KIND] = WMF_KIND;
        fields[ENTRY_MAC_KIND] = WMF_KIND;
        fields[ENTRY_SIZE..ENTRY_SIZE + 4].copy_from_slice(&size(RECORD + blip)?.to_le_bytes());
        fields[ENTRY_REFERENCES..ENTRY_REFERENCES + 4].copy_from_slice(&1u32.to_le_bytes());
        picture.extend_from_slice(&fields);
        record(&mut picture, WMF_INSTANCE << 4, WMF, blip)?;
        picture.extend_from_slice(&[0u8; UID]);
        let mut described = [0u8; METAFILE_HEADER];
        described[..4].copy_from_slice(&size(metafile.len())?.to_le_bytes());
        described[METAFILE_SAVED..METAFILE_SAVED + 4]
            .copy_from_slice(&size(metafile.len())?.to_le_bytes());
        described[METAFILE_COMPRESSION] = NOT_COMPRESSED;
        described[METAFILE_FILTER] = NO_FILTER;
        picture.extend_from_slice(&described);
        picture.extend_from_slice(metafile);
        self.data.extend(picture);
        Some(start)
    }
}

fn record(out: &mut Vec<u8>, header: u16, kind: u16, length: usize) -> Option<()> {
    out.extend_from_slice(&header.to_le_bytes());
    out.extend_from_slice(&kind.to_le_bytes());
    out.extend_from_slice(&u32::try_from(length).ok()?.to_le_bytes());
    Some(())
}
