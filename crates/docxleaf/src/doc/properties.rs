use std::collections::HashMap;
use std::collections::HashSet;

use crate::grid::CellShape;
use crate::grid::Merge;
use crate::grid::RowShape;

use super::characters::Change;
use super::characters::Look;
use crate::styles::Listing;
use crate::styles::is_code_paragraph_name;
use crate::styles::is_code_run_name;
use crate::styles::is_monospace;
use crate::styles::is_quote_name;
use crate::styles::listing_of_name;

use super::slice;
use super::u16_at;
use super::u32_at;

const FKP: usize = 512;
const PAGE_MASK: u32 = 0x003F_FFFF;
const BX_PAP: usize = 13;
const PARAGRAPH_STYLE: u16 = 1;
const CHARACTER_STYLE: u16 = 2;
const NO_STYLE: u16 = 0x0FFF;
const STANDARD_FONT: usize = 14;
const STANDARD_FONT_HEADER: u16 = 18;
const MAX_STYLE_CHAIN: usize = 64;
const HEADINGS: std::ops::RangeInclusive<u16> = 1..=9;
const LISTINGS: [(std::ops::RangeInclusive<u16>, bool); 2] = [(10..=18, false), (19..=27, true)];
const TITLE: u16 = 62;
const BODY_OUTLINE: u8 = 9;
const MAX_COLUMNS: usize = 63;
const TC80: usize = 20;
const PAGE_BREAK_BEFORE: u16 = 0x2407;
const LIST_LEVEL: u16 = 0x260A;
const LIST: u16 = 0x460B;
const STYLE: u16 = 0x4600;
const LEFT_INDENT: u16 = 0x840F;
const LOGICAL_LEFT_INDENT: u16 = 0x845E;
const IN_TABLE: u16 = 0x2416;
const ROW_END: u16 = 0x2417;
const INNER_CELL: u16 = 0x244B;
const INNER_ROW_END: u16 = 0x244C;
const TABLE_DEPTH: u16 = 0x6649;
const OUTLINE: u16 = 0x2640;
const TABLE_DEFINITION: u16 = 0xD608;
const VERTICAL_MERGE: u16 = 0xD62B;
const HORIZONTAL_MERGE: u16 = 0x5624;
const CHANGE_TABS: u16 = 0xC615;
const HUGE_PAPX: u16 = 0x6646;
const MAX_PRC_DATA: usize = 0x3FA2;
const LONG_OPERAND: u8 = 255;

#[derive(Clone, Copy, Default)]
pub(super) struct Facts {
    pub(super) style: u16,
    pub(super) in_table: bool,
    pub(super) row_end: bool,
    pub(super) depth: u32,
    pub(super) inner_cell: bool,
    pub(super) inner_row_end: bool,
    pub(super) outline: Option<u8>,
    pub(super) page_break: Option<bool>,
    pub(super) list: Option<u16>,
    pub(super) level: Option<u8>,
    pub(super) indent: Option<i32>,
}

pub(super) fn is_paragraph_fact(code: u16) -> bool {
    matches!(
        code,
        IN_TABLE
            | PAGE_BREAK_BEFORE
            | STYLE
            | LIST
            | LIST_LEVEL
            | LEFT_INDENT
            | LOGICAL_LEFT_INDENT
            | ROW_END
            | INNER_CELL
            | INNER_ROW_END
            | TABLE_DEPTH
            | OUTLINE
    )
}

impl Facts {
    pub(super) fn apply(&mut self, sprms: &[u8], mut shape: Option<&mut RowShape>) {
        for (code, operand) in Sprms::new(sprms) {
            #[cfg(test)]
            crate::work::Work::Doc.add(1);
            let flag = operand.first().is_some_and(|value| *value != 0);
            match code {
                IN_TABLE => self.in_table = flag,
                PAGE_BREAK_BEFORE => self.page_break = Some(flag),
                STYLE => {
                    *self = Self {
                        style: u16_at(operand, 0).unwrap_or(self.style),
                        in_table: self.in_table,
                        row_end: self.row_end,
                        depth: self.depth,
                        inner_cell: self.inner_cell,
                        inner_row_end: self.inner_row_end,
                        ..Self::default()
                    };
                }
                LIST => self.list = u16_at(operand, 0),
                LIST_LEVEL => self.level = operand.first().copied(),
                LEFT_INDENT | LOGICAL_LEFT_INDENT => {
                    self.indent = u16_at(operand, 0).map(|value| i32::from(value.cast_signed()));
                }
                ROW_END => self.row_end = flag,
                INNER_CELL => self.inner_cell = flag,
                INNER_ROW_END => self.inner_row_end = flag,
                TABLE_DEPTH => self.depth = u32_at(operand, 0).unwrap_or(0),
                OUTLINE => {
                    self.outline = operand
                        .first()
                        .copied()
                        .filter(|level| *level < BODY_OUTLINE)
                }
                TABLE_DEFINITION => {
                    if let Some(shape) = shape.as_deref_mut() {
                        *shape = row_shape(operand);
                    }
                }
                VERTICAL_MERGE => {
                    if let (Some(shape), Some(cell), Some(merge)) =
                        (shape.as_deref_mut(), operand.first(), operand.get(1))
                        && let Some(cell) = shape.cells.get_mut(usize::from(*cell))
                    {
                        cell.down = vertical(*merge);
                    }
                }
                HORIZONTAL_MERGE => {
                    if let (Some(shape), Some(first), Some(limit)) =
                        (shape.as_deref_mut(), operand.first(), operand.get(1))
                    {
                        let (first, limit) = (usize::from(*first), usize::from(*limit));
                        for (index, cell) in
                            shape.cells.iter_mut().enumerate().take(limit).skip(first)
                        {
                            cell.across = if index == first {
                                Merge::First
                            } else {
                                Merge::Continue
                            };
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

fn row_shape(operand: &[u8]) -> RowShape {
    let columns = operand
        .first()
        .map_or(0, |count| usize::from(*count).min(MAX_COLUMNS));
    let edge = |index: usize| {
        u16_at(operand, 1 + index * 2)
            .map(|value| i32::from(i16::from_le_bytes(value.to_le_bytes())))
    };
    let formats = 1 + (columns + 1) * 2;
    let mut shape = RowShape {
        left: edge(0).unwrap_or(0),
        cells: Vec::with_capacity(columns),
    };
    for column in 0..columns {
        let Some(right) = edge(column + 1) else {
            break;
        };
        let flags = u16_at(operand, formats + column * TC80).unwrap_or(0);
        shape.cells.push(CellShape {
            across: match flags & 0x0003 {
                1 => Merge::Continue,
                2 | 3 => Merge::First,
                _ => Merge::None,
            },
            down: vertical(u8::try_from((flags >> 5) & 0x0003).unwrap_or(0)),
            right: Some(right),
        });
    }
    shape
}

fn vertical(flag: u8) -> Merge {
    match flag {
        1 => Merge::Continue,
        3 => Merge::First,
        _ => Merge::None,
    }
}

pub(super) struct Run {
    start: u32,
    end: u32,
    pub(super) facts: Facts,
    pub(super) shape: Option<RowShape>,
}

#[derive(Default)]
pub(super) struct Paragraphs {
    runs: Vec<Run>,
}

impl Paragraphs {
    pub(super) fn read(word: &[u8], table: &[u8], data: &[u8], plc: (u32, u32)) -> Self {
        let mut runs = Vec::new();
        let mut huge = Huge {
            data,
            read: HashMap::new(),
            budget: data.len(),
        };
        for fkp in pages(word, table, plc) {
            read_fkp(fkp, &mut huge, &mut runs);
        }
        runs.sort_by_key(|run| run.start);
        Self { runs }
    }

    pub(super) fn at(&self, position: u32) -> Option<&Run> {
        let index = self.runs.partition_point(|run| run.end <= position);
        self.runs.get(index).filter(|run| run.start <= position)
    }
}

pub(super) fn pages<'w>(word: &'w [u8], table: &[u8], plc: (u32, u32)) -> Vec<&'w [u8]> {
    let mut pages = Vec::new();
    let Some(bins) = slice(table, plc) else {
        return pages;
    };
    let count = bins.len().saturating_sub(4) / 8;
    let mut seen = HashSet::new();
    for index in 0..count {
        #[cfg(test)]
        crate::work::Work::Doc.add(1);
        let Some(page) = u32_at(bins, (count + 1) * 4 + index * 4).map(|pn| pn & PAGE_MASK) else {
            break;
        };
        if !seen.insert(page) {
            continue;
        }
        if let Some(fkp) = usize::try_from(page)
            .ok()
            .and_then(|page| page.checked_mul(FKP))
            .and_then(|at| word.get(at..at.checked_add(FKP)?))
        {
            pages.push(fkp);
        }
    }
    pages
}

struct Huge<'d> {
    data: &'d [u8],
    read: HashMap<u32, (Facts, RowShape, bool)>,
    budget: usize,
}

impl Huge<'_> {
    fn facts(&mut self, offset: u32, style: u16) -> Option<(Facts, RowShape)> {
        let (mut facts, shape, styled) = match self.read.get(&offset) {
            Some(known) => known.clone(),
            None => {
                let read = self.read(offset)?;
                self.read.insert(offset, read.clone());
                read
            }
        };
        if !styled {
            facts.style = style;
        }
        Some((facts, shape))
    }

    fn read(&mut self, offset: u32) -> Option<(Facts, RowShape, bool)> {
        let at = usize::try_from(offset).ok()?;
        let length = i16::from_le_bytes([*self.data.get(at)?, *self.data.get(at + 1)?]);
        let length = usize::try_from(length)
            .ok()
            .filter(|length| *length <= MAX_PRC_DATA)?;
        let sprms = self.data.get(at + 2..at.checked_add(2 + length)?)?;
        self.budget = self.budget.checked_sub(length)?;
        let mut facts = Facts::default();
        let mut shape = RowShape::default();
        facts.apply(sprms, Some(&mut shape));
        let styled = Sprms::new(sprms).any(|(code, _)| code == STYLE);
        Some((facts, shape, styled))
    }
}

fn read_fkp(fkp: &[u8], huge: &mut Huge<'_>, runs: &mut Vec<Run>) {
    let crun = usize::from(fkp[FKP - 1]);
    for index in 0..crun {
        #[cfg(test)]
        crate::work::Work::Doc.add(1);
        let (Some(start), Some(end)) = (u32_at(fkp, index * 4), u32_at(fkp, (index + 1) * 4))
        else {
            return;
        };
        let Some(offset) = fkp
            .get((crun + 1) * 4 + index * BX_PAP)
            .map(|at| usize::from(*at) * 2)
        else {
            return;
        };
        if offset == 0 || start >= end {
            continue;
        }
        let Some(group) = papx(fkp, offset) else {
            continue;
        };
        let Some(style) = u16_at(group, 0) else {
            continue;
        };
        let sprms = group.get(2..).unwrap_or_default();
        let (facts, shape) = match Sprms::new(sprms).next() {
            Some((HUGE_PAPX, operand)) => u32_at(operand, 0)
                .and_then(|offset| huge.facts(offset, style))
                .unwrap_or_default(),
            _ => {
                let mut facts = Facts {
                    style,
                    ..Facts::default()
                };
                let mut shape = RowShape::default();
                facts.apply(sprms, Some(&mut shape));
                (facts, shape)
            }
        };
        let row_end = facts.row_end || facts.inner_row_end;
        runs.push(Run {
            start,
            end,
            facts,
            shape: (row_end && !shape.cells.is_empty()).then_some(shape),
        });
    }
}

fn papx(fkp: &[u8], offset: usize) -> Option<&[u8]> {
    let cb = usize::from(*fkp.get(offset)?);
    let (at, length) = if cb == 0 {
        (offset + 2, usize::from(*fkp.get(offset + 1)?) * 2)
    } else {
        (offset + 1, cb * 2 - 1)
    };
    fkp.get(at..at.checked_add(length)?)
}

pub(super) struct Sprms<'b> {
    bytes: &'b [u8],
    at: usize,
}

impl<'b> Sprms<'b> {
    pub(super) fn new(bytes: &'b [u8]) -> Self {
        Self { bytes, at: 0 }
    }

    pub(super) fn position(&self) -> usize {
        self.at
    }
}

impl<'b> Iterator for Sprms<'b> {
    type Item = (u16, &'b [u8]);

    fn next(&mut self) -> Option<Self::Item> {
        let code = u16_at(self.bytes, self.at)?;
        let start = self.at + 2;
        let (operand_at, size) = match code >> 13 {
            0 | 1 => (start, 1),
            2 | 4 | 5 => (start, 2),
            3 => (start, 4),
            7 => (start, 3),
            _ if code == TABLE_DEFINITION => (
                start + 2,
                usize::from(u16_at(self.bytes, start)?).saturating_sub(1),
            ),
            _ if code == CHANGE_TABS && self.bytes.get(start) == Some(&LONG_OPERAND) => {
                let deleted = usize::from(*self.bytes.get(start + 1)?);
                let added_at = start + 2 + deleted * 4;
                let added = usize::from(*self.bytes.get(added_at)?);
                (start + 1, 1 + deleted * 4 + 1 + added * 3)
            }
            _ => (start + 1, usize::from(*self.bytes.get(start)?)),
        };
        let operand = self.bytes.get(operand_at..operand_at.checked_add(size)?)?;
        self.at = operand_at + size;
        Some((code, operand))
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct StyleRole {
    pub(super) heading: Option<u8>,
    pub(super) title: bool,
    pub(super) page_break: bool,
    pub(super) list: Option<u16>,
    pub(super) level: Option<u8>,
    pub(super) indent: Option<i32>,
    pub(super) quote: bool,
    pub(super) code: bool,
    pub(super) listing: Option<Listing>,
}

struct Style {
    built_in: u16,
    base: u16,
    name: String,
    facts: Facts,
    character: Vec<u8>,
}

#[derive(Default)]
pub(super) struct Styles {
    roles: Vec<StyleRole>,
    changes: Vec<Change>,
    code_fonts: Vec<bool>,
}

impl Styles {
    pub(super) fn read(table: &[u8], range: (u32, u32), fonts: &[String]) -> Self {
        let styles = read_styles(table, range);
        let mut roles: Vec<StyleRole> = (0..styles.len())
            .map(|index| resolve(&styles, index))
            .collect();
        let mut changes = changes(&styles);
        let base = changes
            .first()
            .and_then(Change::font)
            .or_else(|| standard_font(table, range))
            .and_then(|font| fonts.get(usize::from(font)));
        let code_fonts: Vec<bool> = fonts
            .iter()
            .map(|font| {
                is_monospace(font) && !base.is_some_and(|base| base.eq_ignore_ascii_case(font))
            })
            .collect();
        let is_code = |font: u16| code_fonts.get(usize::from(font)).copied().unwrap_or(false);
        for (index, change) in changes.iter_mut().enumerate() {
            let named = |test: fn(&str) -> bool| chain_has_name(&styles, index, test);
            let font_code = change.font().map(is_code);
            if let Some(role) = roles.get_mut(index) {
                role.code = named(is_code_paragraph_name) || font_code == Some(true);
                role.quote = named(is_quote_name);
            }
            change.code = if named(is_code_run_name) {
                Some(true)
            } else {
                font_code
            };
        }
        Self {
            roles,
            changes,
            code_fonts,
        }
    }

    pub(super) fn is_code_font(&self, font: u16) -> bool {
        self.code_fonts
            .get(usize::from(font))
            .copied()
            .unwrap_or(false)
    }

    pub(super) fn change(&self, style: u16) -> Change {
        self.changes
            .get(usize::from(style))
            .copied()
            .unwrap_or_default()
    }

    pub(super) fn look(&self, style: u16) -> Look {
        self.change(style).over(Look::default())
    }

    pub(super) fn role(&self, style: u16) -> StyleRole {
        self.roles
            .get(usize::from(style))
            .copied()
            .unwrap_or_default()
    }
}

fn standard_font(table: &[u8], range: (u32, u32)) -> Option<u16> {
    let sheet = slice(table, range)?;
    (u16_at(sheet, 0)? >= STANDARD_FONT_HEADER)
        .then(|| u16_at(sheet, STANDARD_FONT))
        .flatten()
}

fn chain_has_name(styles: &[Option<Style>], index: usize, test: fn(&str) -> bool) -> bool {
    let mut current = index;
    for _ in 0..MAX_STYLE_CHAIN {
        #[cfg(test)]
        crate::work::Work::Doc.add(1);
        let Some(Some(style)) = styles.get(current) else {
            return false;
        };
        if test(&style.name) {
            return true;
        }
        if style.base == NO_STYLE || usize::from(style.base) == current {
            return false;
        }
        current = usize::from(style.base);
    }
    false
}

fn resolve(styles: &[Option<Style>], index: usize) -> StyleRole {
    let mut role = StyleRole::default();
    let mut kind_known = false;
    let mut page_break = None;
    let mut current = index;
    for _ in 0..MAX_STYLE_CHAIN {
        #[cfg(test)]
        crate::work::Work::Doc.add(1);
        let Some(Some(style)) = styles.get(current) else {
            break;
        };
        page_break = page_break.or(style.facts.page_break);
        role.list = role.list.or(style.facts.list);
        role.level = role.level.or(style.facts.level);
        role.indent = role.indent.or(style.facts.indent);
        role.listing = role.listing.or_else(|| listing_level(style));
        if !kind_known {
            let name = style.name.to_ascii_lowercase();
            role.title = style.built_in == TITLE || name == "title";
            role.heading = HEADINGS
                .contains(&style.built_in)
                .then(|| u8::try_from(style.built_in).ok())
                .flatten()
                .or_else(|| {
                    name.strip_prefix("heading ")
                        .and_then(|level| level.trim().parse::<u8>().ok())
                        .filter(|level| (1..=BODY_OUTLINE).contains(level))
                })
                .or(style.facts.outline.map(|level| level + 1));
            kind_known = role.title || role.heading.is_some();
        }
        if style.base == NO_STYLE || usize::from(style.base) == current {
            break;
        }
        current = usize::from(style.base);
    }
    role.page_break = page_break.unwrap_or(false);
    role
}

fn listing_level(style: &Style) -> Option<Listing> {
    LISTINGS
        .iter()
        .find(|(range, _)| range.contains(&style.built_in))
        .and_then(|(range, contents)| {
            let level = u8::try_from(style.built_in - range.start() + 1).ok()?;
            Some(Listing {
                level,
                contents: *contents,
            })
        })
        .or_else(|| listing_of_name(&style.name))
}

fn read_styles(table: &[u8], range: (u32, u32)) -> Vec<Option<Style>> {
    let mut styles = Vec::new();
    let Some(sheet) = slice(table, range) else {
        return styles;
    };
    let (Some(header), Some(count), Some(base_size)) =
        (u16_at(sheet, 0), u16_at(sheet, 2), u16_at(sheet, 4))
    else {
        return styles;
    };
    let base_size = usize::from(base_size);
    let mut at = 2 + usize::from(header);
    for _ in 0..count {
        #[cfg(test)]
        crate::work::Work::Doc.add(1);
        let Some(size) = u16_at(sheet, at).map(usize::from) else {
            break;
        };
        let body = sheet.get(at + 2..(at + 2).saturating_add(size));
        at = at.saturating_add(2 + size);
        styles.push(
            body.filter(|body| !body.is_empty())
                .and_then(|body| style(body, base_size)),
        );
    }
    styles
}

fn style(body: &[u8], base_size: usize) -> Option<Style> {
    let built_in = u16_at(body, 0)? & 0x0FFF;
    let second = u16_at(body, 2)?;
    let length = usize::from(u16_at(body, base_size)?);
    let name_end = (base_size + 2).checked_add(length.checked_mul(2)?)?;
    let units: Vec<u16> = body
        .get(base_size + 2..name_end)?
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .collect();
    let kind = second & 0x000F;
    let count = u16_at(body, 4).map_or(0, |third| usize::from(third & 0x000F));
    let mut upxs = Vec::with_capacity(count);
    let mut at = name_end + 2;
    for _ in 0..count {
        at += at % 2;
        let Some(size) = u16_at(body, at).map(usize::from) else {
            break;
        };
        let Some(upx) = body.get(at + 2..(at + 2).saturating_add(size)) else {
            break;
        };
        upxs.push(upx);
        at += 2 + size;
    }
    let mut facts = Facts::default();
    let character = match kind {
        PARAGRAPH_STYLE => {
            if let Some(sprms) = upxs.first().and_then(|upx| upx.get(2..)) {
                facts.apply(sprms, None);
            }
            upxs.get(1)
        }
        CHARACTER_STYLE => upxs.first(),
        _ => None,
    };
    Some(Style {
        built_in,
        base: second >> 4,
        name: String::from_utf16_lossy(&units),
        facts,
        character: character.map(|upx| upx.to_vec()).unwrap_or_default(),
    })
}

fn changes(styles: &[Option<Style>]) -> Vec<Change> {
    let mut changes: Vec<Option<Change>> = vec![None; styles.len()];
    for index in 0..styles.len() {
        let mut chain = Vec::new();
        let mut current = index;
        while changes.get(current).is_some_and(Option::is_none) && chain.len() < MAX_STYLE_CHAIN {
            #[cfg(test)]
            crate::work::Work::Doc.add(1);
            if chain.contains(&current) {
                break;
            }
            chain.push(current);
            let Some(Some(style)) = styles.get(current) else {
                break;
            };
            if style.base == NO_STYLE {
                break;
            }
            current = usize::from(style.base);
        }
        let mut base = changes.get(current).copied().flatten().unwrap_or_default();
        for step in chain.into_iter().rev() {
            if let Some(look) = changes.get(step).copied().flatten() {
                base = look;
                continue;
            }
            if let Some(Some(style)) = styles.get(step) {
                base = base.then(Change::read(&style.character));
            }
            changes[step] = Some(base);
        }
    }
    changes.into_iter().map(Option::unwrap_or_default).collect()
}

#[cfg(test)]
#[path = "properties.test.rs"]
mod tests;
