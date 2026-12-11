use std::cell::RefCell;
use std::collections::HashMap;
use std::collections::HashSet;

use super::u16_at;
use super::u32_at;

const TEXT_BOX_ENTRY: usize = 22;
const REUSABLE: usize = 8;
const SHAPE: usize = 14;
const SHAPE_ENTRY: usize = 26;
const RECORD: usize = 8;
const CONTAINER: u16 = 0x000F;
const GROUP: u16 = 0xF003;
const SHAPE_RECORD: u16 = 0xF004;
const SHAPE_ID: u16 = 0xF00A;
const MAX_NESTING: usize = 64;
const CLUSTER_ID: usize = 1;

#[derive(Default)]
pub(super) struct TextBoxes {
    ranges: Vec<(u32, u32)>,
    by_shape: HashMap<u32, Vec<usize>>,
    anchors: Vec<(u32, u32)>,
    taken: RefCell<HashSet<usize>>,
}

pub(super) struct Places {
    pub(super) texts: (u32, u32),
    pub(super) story: (u32, u32),
    pub(super) shapes: (u32, u32),
    pub(super) anchored: u32,
}

impl TextBoxes {
    pub(super) fn read(table: &[u8], places: &Places, drawings: (u32, u32)) -> Self {
        let Places {
            texts,
            story,
            shapes,
            anchored,
        } = *places;
        let mut boxes = Self::default();
        let mut tops = HashMap::new();
        if let Some(drawings) = super::slice(table, drawings) {
            drawing_groups(drawings, &mut tops);
        }
        let plc = super::slice(table, texts).unwrap_or_default();
        let count = plc.len().saturating_sub(4) / (4 + TEXT_BOX_ENTRY);
        let data = (count + 1) * 4;
        let cps = super::bounds(plc.get(..data).unwrap_or_default(), story);
        for index in 0..count.saturating_sub(1) {
            #[cfg(test)]
            super::worked(1);
            let entry = data + index * TEXT_BOX_ENTRY;
            let (Some(start), Some(end), Some(reusable), Some(shape)) = (
                cps.get(index).copied(),
                cps.get(index + 1).copied(),
                u16_at(plc, entry + REUSABLE),
                u32_at(plc, entry + SHAPE),
            ) else {
                break;
            };
            if reusable & 1 != 0 || start >= end {
                continue;
            }
            let top = tops.get(&shape).copied().unwrap_or(shape);
            boxes
                .by_shape
                .entry(top)
                .or_default()
                .push(boxes.ranges.len());
            boxes.ranges.push((start, end));
        }
        let plc = super::slice(table, shapes).unwrap_or_default();
        let count = plc.len().saturating_sub(4) / (4 + SHAPE_ENTRY);
        let data = (count + 1) * 4;
        for index in 0..count {
            #[cfg(test)]
            super::worked(1);
            let (Some(cp), Some(shape)) = (
                u32_at(plc, index * 4),
                u32_at(plc, data + index * SHAPE_ENTRY),
            ) else {
                break;
            };
            boxes.anchors.push((anchored.saturating_add(cp), shape));
        }
        boxes.anchors.sort_by_key(|(cp, _)| *cp);
        boxes
    }

    pub(super) fn anchors(&self) -> &[(u32, u32)] {
        &self.anchors
    }

    pub(super) fn take(&self, shape: u32) -> Vec<(u32, u32)> {
        let Some(indices) = self.by_shape.get(&shape) else {
            return Vec::new();
        };
        let mut taken = self.taken.borrow_mut();
        if indices.first().is_none_or(|index| taken.contains(index)) {
            return Vec::new();
        }
        taken.extend(indices.iter().copied());
        indices
            .iter()
            .map(|index| {
                #[cfg(test)]
                super::worked(1);
                self.ranges[*index]
            })
            .collect()
    }

    pub(super) fn untaken(&self) -> Vec<(u32, u32)> {
        let taken = self.taken.borrow();
        (0..self.ranges.len())
            .filter(|index| !taken.contains(index))
            .map(|index| self.ranges[index])
            .collect()
    }
}

fn records(bytes: &[u8]) -> impl Iterator<Item = (u16, u16, &[u8])> {
    let mut at = 0;
    std::iter::from_fn(move || {
        #[cfg(test)]
        super::worked(1);
        let kind = u16_at(bytes, at)?;
        let record = u16_at(bytes, at + 2)?;
        let length = usize::try_from(u32_at(bytes, at + 4)?).ok()?;
        let body = bytes.get(at + RECORD..(at + RECORD).checked_add(length)?)?;
        at += RECORD + length;
        Some((kind & CONTAINER, record, body))
    })
}

fn drawing_groups(content: &[u8], tops: &mut HashMap<u32, u32>) {
    let Some(first) = u32_at(content, 4).and_then(|length| usize::try_from(length).ok()) else {
        return;
    };
    let mut at = RECORD.saturating_add(first);
    while let Some(rest) = content.get(at + CLUSTER_ID..) {
        let Some((_, _, body)) = records(rest).next() else {
            break;
        };
        outside(body, 0, tops);
        at += CLUSTER_ID + RECORD + body.len();
    }
}

fn outside(bytes: &[u8], depth: usize, tops: &mut HashMap<u32, u32>) {
    if depth > MAX_NESTING {
        return;
    }
    for (version, record, body) in records(bytes) {
        if version != CONTAINER {
            continue;
        }
        if record == GROUP {
            for (_, child, inner) in records(body) {
                if child == GROUP || child == SHAPE_RECORD {
                    let mut found = Vec::new();
                    inside(inner, depth + 1, &mut found);
                    if let Some(top) = found.first().copied() {
                        for shape in found {
                            tops.entry(shape).or_insert(top);
                        }
                    }
                }
            }
        } else {
            outside(body, depth + 1, tops);
        }
    }
}

fn inside(bytes: &[u8], depth: usize, found: &mut Vec<u32>) {
    if depth > MAX_NESTING {
        return;
    }
    for (version, record, body) in records(bytes) {
        if record == SHAPE_ID {
            if let Some(shape) = u32_at(body, 0) {
                found.push(shape);
            }
        } else if version == CONTAINER {
            inside(body, depth + 1, found);
        }
    }
}
