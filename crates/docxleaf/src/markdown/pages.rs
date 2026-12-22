use std::collections::HashMap;

use crate::model::Block;
use crate::model::Document;
use crate::model::PageField;
use crate::model::PageFormat;
use crate::model::PageValue;
use crate::model::Parity;
use crate::model::Section;
use crate::model::Slots;
use crate::numbering::format_number;

use super::Blocks;
use super::Kind;
use super::Layout;
use super::notes::render_definitions;
use super::render_block;

pub(super) const REPEAT_ALLOWANCE: usize = 16 * 1024;

const MAX_CHAPTER_LEVELS: usize = 6;

const SLOT_BASE: u32 = 0x0E;

const SLOT_KINDS: usize = 18;

const VALUES: [PageValue; 3] = [PageValue::Page, PageValue::Count, PageValue::SectionPages];

const FORMATS: [PageFormat; 6] = [
    PageFormat::Section,
    PageFormat::Decimal,
    PageFormat::LowerRoman,
    PageFormat::UpperRoman,
    PageFormat::LowerLetter,
    PageFormat::UpperLetter,
];

pub(super) fn render_text(document: &Document) -> String {
    let mut lists = Layout::for_document(document);
    let pages = with_parity_blanks(document, body_pages(document, &mut lists));
    let count = pages.len();
    let infos = page_infos(document, &pages);
    let heading_shift = lists.heading_shift;
    let mut running = Running::new(&document.running, |blocks| {
        render_running(blocks, heading_shift)
    });
    let mut out = Blocks::default();
    let mut body_bytes = 0usize;
    let mut previous_section = None;
    let shown = pages.iter().filter(|page| !page.text.is_empty()).count();
    for (index, (page, info)) in pages.iter().zip(&infos).enumerate() {
        let section = document.sections.get(page.section);
        let first_of_section = previous_section != Some(page.section);
        previous_section = Some(page.section);
        if page.text.is_empty() && (shown > 0 || index > 0) {
            continue;
        }
        body_bytes = body_bytes.saturating_add(page.text.len());
        if shown > 1 {
            out.push(
                &format!("<!-- page {} -->", index.saturating_add(1)),
                Kind::Other,
            );
        }
        let choose = |slots: fn(&Section) -> Slots| {
            let slots = section.map(slots)?;
            if first_of_section && section.is_some_and(|section| section.title_page) {
                slots.first
            } else if document.even_and_odd_headers && info.number.is_multiple_of(2) {
                slots.even
            } else {
                slots.default
            }
        };
        let header = choose(|section| section.headers);
        let footer = choose(|section| section.footers);
        let mut filler = Filler::new(numbers_of(document, page, info, count));
        push_running(
            &mut out,
            &mut running,
            header,
            body_bytes,
            &mut filler,
            "header",
        );
        if !page.text.is_empty() {
            out.push(&filler.fill(&page.text), Kind::Other);
        }
        push_running(
            &mut out,
            &mut running,
            footer,
            body_bytes,
            &mut filler,
            "footer",
        );
    }
    let mut result = out.take();
    let definitions = render_definitions(document, heading_shift);
    if !definitions.is_empty() {
        if !result.is_empty() {
            result.push_str("\n\n");
        }
        let last = pages.last().zip(infos.last());
        let mut filler = match last {
            Some((page, info)) => Filler::new(numbers_of(document, page, info, count)),
            None => Filler::new(Numbers {
                page: 1,
                count,
                section_pages: count,
                format: "decimal",
                chapter: None,
            }),
        };
        result.push_str(&filler.fill(&definitions));
    }
    if !result.is_empty() {
        result.push('\n');
    }
    result
}

fn section_format(section: Option<&Section>) -> &str {
    section
        .and_then(|section| section.number_format.as_deref())
        .unwrap_or("decimal")
}

struct PageInfo {
    number: u32,
    section_pages: usize,
}

fn numbers_of<'a>(
    document: &'a Document,
    page: &'a Page,
    info: &PageInfo,
    count: usize,
) -> Numbers<'a> {
    let section = document.sections.get(page.section);
    Numbers {
        page: info.number,
        count,
        section_pages: info.section_pages,
        format: section_format(section),
        chapter: page.chapter.as_deref().map(|label| {
            let separator = section
                .and_then(|section| section.chapter_separator)
                .unwrap_or('-');
            (label, separator)
        }),
    }
}

#[derive(Default)]
struct Counter {
    previous: Option<(usize, u32)>,
}

impl Counter {
    fn next(&self, document: &Document, section: usize) -> u32 {
        let restart = match self.previous {
            Some((previous, _)) if previous == section => None,
            _ => document
                .sections
                .get(section)
                .and_then(|section| section.number_start),
        };
        restart
            .or_else(|| self.previous.map(|(_, number)| number.saturating_add(1)))
            .unwrap_or(1)
    }

    fn advance(&mut self, section: usize, number: u32) {
        self.previous = Some((section, number));
    }
}

fn with_parity_blanks(document: &Document, pages: Vec<Page>) -> Vec<Page> {
    let mut counter = Counter::default();
    let mut out = Vec::with_capacity(pages.len());
    for page in pages {
        let wanted = counter.next(document, page.section);
        let blank_after = out.last().map(|last: &Page| last.section);
        if let Some(previous) = blank_after
            && page.parity.is_some_and(|parity| !parity.holds_for(wanted))
        {
            let blank = counter.next(document, previous);
            counter.advance(previous, blank);
            out.push(Page {
                section: previous,
                text: String::new(),
                chapter: None,
                parity: None,
            });
        }
        let number = counter.next(document, page.section);
        counter.advance(page.section, number);
        out.push(page);
    }
    out
}

fn page_infos(document: &Document, pages: &[Page]) -> Vec<PageInfo> {
    let mut per_section: HashMap<usize, usize> = HashMap::new();
    for page in pages {
        let pages = per_section.entry(page.section).or_insert(0);
        *pages = pages.saturating_add(1);
    }
    let mut counter = Counter::default();
    pages
        .iter()
        .map(|page| {
            let number = counter.next(document, page.section);
            counter.advance(page.section, number);
            PageInfo {
                number,
                section_pages: per_section.get(&page.section).copied().unwrap_or(1),
            }
        })
        .collect()
}

struct Page {
    section: usize,
    text: String,
    chapter: Option<String>,
    parity: Option<Parity>,
}

fn chapter_of(
    document: &Document,
    section: usize,
    first: &[Option<String>; MAX_CHAPTER_LEVELS],
    latest: &[Option<String>; MAX_CHAPTER_LEVELS],
) -> Option<String> {
    let level = document.sections.get(section)?.chapter_level?;
    let index = usize::from(level.saturating_sub(1));
    first
        .get(index)
        .and_then(Option::as_ref)
        .or_else(|| latest.get(index).and_then(Option::as_ref))
        .cloned()
}

fn body_pages(document: &Document, lists: &mut Layout) -> Vec<Page> {
    let mut pages = Vec::new();
    let mut current = Blocks::default();
    let mut section = 0usize;
    let mut page_section = 0usize;
    let mut has_content = false;
    let mut page_parity = None;
    let mut latest: [Option<String>; MAX_CHAPTER_LEVELS] = Default::default();
    let mut first: [Option<String>; MAX_CHAPTER_LEVELS] = Default::default();
    for block in &document.blocks {
        let (starts_page, parity) = match block {
            Block::SectionEnd => {
                section = section.saturating_add(1);
                has_content = true;
                continue;
            }
            Block::Chapter { level, label } => {
                let index = usize::from(level.saturating_sub(1));
                if let (Some(latest), Some(first)) = (latest.get_mut(index), first.get_mut(index)) {
                    if first.is_none() {
                        *first = Some(label.clone());
                    }
                    *latest = Some(label.clone());
                }
                continue;
            }
            Block::PageBreak => (has_content, None),
            Block::ParityBreak(parity) => (has_content, Some(*parity)),
            Block::ManualPageBreak => (true, None),
            Block::Paragraph(_) | Block::Table(_) | Block::Math(_) => (false, None),
        };
        if starts_page {
            lists.open.clear();
            let chapter = chapter_of(document, page_section, &first, &latest);
            pages.push(Page {
                section: page_section,
                text: current.take(),
                chapter,
                parity: page_parity,
            });
            current = Blocks::default();
            first = Default::default();
            page_section = section;
            page_parity = parity;
            has_content = false;
            continue;
        }
        let Some((text, kind)) = render_block(block, lists) else {
            continue;
        };
        if !has_content {
            page_section = section;
        }
        current.push(&text, kind);
        has_content = true;
    }
    let chapter = chapter_of(document, page_section, &first, &latest);
    pages.push(Page {
        section: page_section,
        text: current.take(),
        chapter,
        parity: page_parity,
    });
    pages
}

fn push_running(
    out: &mut Blocks,
    running: &mut Running,
    index: Option<usize>,
    body_bytes: usize,
    filler: &mut Filler,
    label: &str,
) {
    let Some(text) = index.and_then(|index| running.showing(index, body_bytes, filler)) else {
        return;
    };
    out.push(&format!("<!-- {label} -->"), Kind::Other);
    out.push(&text, Kind::Other);
    out.push(&format!("<!-- /{label} -->"), Kind::Other);
}

pub(super) fn slot_of(field: PageField) -> char {
    let value = VALUES.iter().position(|value| *value == field.value);
    let format = FORMATS.iter().position(|format| *format == field.format);
    let index = value
        .unwrap_or(0)
        .saturating_mul(FORMATS.len())
        .saturating_add(format.unwrap_or(0));
    u32::try_from(index)
        .ok()
        .and_then(|index| char::from_u32(SLOT_BASE.saturating_add(index)))
        .unwrap_or(char::REPLACEMENT_CHARACTER)
}

fn slot_index(character: char) -> Option<usize> {
    let index = usize::try_from(u32::from(character).checked_sub(SLOT_BASE)?).ok()?;
    (index < SLOT_KINDS).then_some(index)
}

fn field_at(index: usize) -> Option<PageField> {
    Some(PageField {
        value: *VALUES.get(index.checked_div(FORMATS.len())?)?,
        format: *FORMATS.get(index.checked_rem(FORMATS.len())?)?,
    })
}

struct Numbers<'a> {
    page: u32,
    count: usize,
    section_pages: usize,
    format: &'a str,
    chapter: Option<(&'a str, char)>,
}

impl Numbers<'_> {
    fn format(&self, field: PageField) -> String {
        let number = match field.value {
            PageValue::Page => self.page,
            PageValue::Count => saturate(self.count),
            PageValue::SectionPages => saturate(self.section_pages),
        };
        let format = match field.format {
            PageFormat::Section => self.format,
            PageFormat::Decimal => "decimal",
            PageFormat::LowerRoman => "lowerRoman",
            PageFormat::UpperRoman => "upperRoman",
            PageFormat::LowerLetter => "lowerLetter",
            PageFormat::UpperLetter => "upperLetter",
        };
        let text = format_number(format, number);
        match self.chapter {
            Some((chapter, separator)) if field.value == PageValue::Page => {
                format!("{chapter}{separator}{text}")
            }
            _ => text,
        }
    }
}

fn saturate(number: usize) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}

struct Filler<'a> {
    numbers: Numbers<'a>,
    cache: [Option<String>; SLOT_KINDS],
}

impl<'a> Filler<'a> {
    fn new(numbers: Numbers<'a>) -> Self {
        Self {
            numbers,
            cache: std::array::from_fn(|_| None),
        }
    }

    fn value(&mut self, index: usize) -> &str {
        let Some(slot) = self.cache.get_mut(index) else {
            return "";
        };
        if slot.is_none() {
            *slot = field_at(index).map(|field| self.numbers.format(field));
        }
        slot.as_deref().unwrap_or_default()
    }

    fn fill(&mut self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut copied = 0;
        for (at, byte) in text.bytes().enumerate() {
            if let Some(index) = slot_index(char::from(byte)) {
                out.push_str(text.get(copied..at).unwrap_or_default());
                out.push_str(self.value(index));
                copied = at.saturating_add(1);
            }
        }
        out.push_str(text.get(copied..).unwrap_or_default());
        out
    }
}

struct RenderedPart {
    text: String,
    fixed_bytes: usize,
    slots: [usize; SLOT_KINDS],
    shown: bool,
}

impl RenderedPart {
    fn new(text: String) -> Self {
        let mut slots = [0usize; SLOT_KINDS];
        for index in text.chars().filter_map(slot_index) {
            if let Some(count) = slots.get_mut(index) {
                *count = count.saturating_add(1);
            }
        }
        let slot_total = slots
            .iter()
            .fold(0usize, |total, count| total.saturating_add(*count));
        Self {
            fixed_bytes: text.len().saturating_sub(slot_total),
            text,
            slots,
            shown: false,
        }
    }

    fn size(&self, filler: &mut Filler) -> usize {
        let mut size = self.fixed_bytes;
        for (index, count) in self.slots.iter().enumerate() {
            if *count > 0 {
                size = size.saturating_add(count.saturating_mul(filler.value(index).len()));
            }
        }
        size
    }
}

struct Running {
    parts: Vec<Option<RenderedPart>>,
    repeated_bytes: usize,
}

impl Running {
    fn new(blocks: &[Vec<Block>], mut render: impl FnMut(&[Block]) -> String) -> Self {
        let parts = blocks
            .iter()
            .map(|blocks| {
                let text = render(blocks);
                (!text.trim().is_empty()).then(|| RenderedPart::new(text))
            })
            .collect();
        Self {
            parts,
            repeated_bytes: 0,
        }
    }

    fn showing(&mut self, index: usize, body_bytes: usize, filler: &mut Filler) -> Option<String> {
        let part = self.parts.get_mut(index)?.as_mut()?;
        if part.shown {
            let repeated = self.repeated_bytes.saturating_add(part.size(filler));
            if repeated > body_bytes.saturating_add(REPEAT_ALLOWANCE) {
                return None;
            }
            self.repeated_bytes = repeated;
        } else {
            part.shown = true;
        }
        Some(filler.fill(&part.text))
    }
}

fn render_running(blocks: &[Block], heading_shift: u8) -> String {
    let mut lists = Layout {
        open: Vec::new(),
        heading_shift,
    };
    let mut out = Blocks::default();
    for block in blocks {
        if let Some((text, kind)) = render_block(block, &mut lists) {
            out.push(&text, kind);
        }
    }
    out.take()
}

#[cfg(test)]
#[path = "pages.test.rs"]
mod tests;
