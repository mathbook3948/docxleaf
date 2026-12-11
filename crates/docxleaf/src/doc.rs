use crate::cfb;
use crate::error::Error;
use crate::error::ErrorKind;
use crate::limits::Limits;
use crate::model::Document;

mod build;
mod characters;
mod lists;
mod properties;
mod sections;
mod text;

const WORD_DOCUMENT: &str = "WordDocument";
const IDENT: u16 = 0xA5EC;
const FIRST_TABLE_FORMAT: u16 = 0x00C1;
const ENCRYPTED: u16 = 0x0100;
const TABLE_ONE: u16 = 0x0200;
const FIB_BASE: usize = 32;
const MAIN_LENGTH: usize = 3;
const STYLE_SHEET: usize = 2;
const SECTIONS: usize = 12;
const CHARACTER_BINS: usize = 24;
const PARAGRAPH_BINS: usize = 26;
const CLX: usize = 66;
const LISTS: usize = 146;
const LIST_INSTANCES: usize = 148;
const LEVELS_PER_TABLE: usize = 3;

#[cfg(test)]
thread_local! {
    static WORK: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
fn worked(steps: usize) {
    WORK.with(|work| work.set(work.get().saturating_add(steps)));
}

#[cfg(test)]
fn work() -> usize {
    WORK.with(std::cell::Cell::get) + crate::grid::work()
}

#[cfg(test)]
#[path = "doc.test.rs"]
mod tests;

pub(crate) fn is_word_document(bytes: &[u8]) -> bool {
    cfb::is_compound(bytes) && cfb::stream_size(bytes, WORD_DOCUMENT).is_some()
}

pub(crate) fn read(bytes: &[u8], limits: &Limits) -> Result<Document, Error> {
    let mut total = 0u64;
    let word = stream(bytes, WORD_DOCUMENT, limits, &mut total)?;
    let fib = Fib::read(&word)?;
    let table = stream(bytes, fib.table, limits, &mut total)?;
    let text = text::main_text(&word, &table, &fib).ok_or_else(damaged)?;
    let paragraphs = properties::Paragraphs::read(&word, &table, fib.paragraphs);
    let characters = characters::Characters::read(&word, &table, fib.characters);
    let styles = properties::Styles::read(&table, fib.styles);
    let sections = sections::Sections::read(&word, &table, fib.sections);
    let numbering = lists::numbering(&table, fib.lists, fib.list_instances);
    let deepest = (limits.max_depth / LEVELS_PER_TABLE).max(1);
    let (blocks, sections) = build::blocks(
        &text,
        &paragraphs,
        &characters,
        &styles,
        &numbering,
        &sections,
        deepest,
    );
    Ok(Document {
        blocks,
        notes: Vec::new(),
        comments: Vec::new(),
        running: Vec::new(),
        sections,
        even_and_odd_headers: false,
        pictures: Vec::new(),
    })
}

struct Fib {
    table: &'static str,
    main_length: u32,
    clx: (u32, u32),
    styles: (u32, u32),
    sections: (u32, u32),
    paragraphs: (u32, u32),
    characters: (u32, u32),
    lists: (u32, u32),
    list_instances: (u32, u32),
}

impl Fib {
    fn read(word: &[u8]) -> Result<Self, Error> {
        let ident = u16_at(word, 0).ok_or_else(damaged)?;
        let version = u16_at(word, 2).ok_or_else(damaged)?;
        if version < FIRST_TABLE_FORMAT {
            return Err(Error::new(
                ErrorKind::CompoundFile,
                "the file is a Word 6 or Word 95 document, which docxleaf does not read",
            ));
        }
        if ident != IDENT {
            return Err(damaged());
        }
        let flags = u16_at(word, 0x0A).ok_or_else(damaged)?;
        if flags & ENCRYPTED != 0 {
            return Err(Error::new(
                ErrorKind::CompoundFile,
                "the .doc file is password-protected",
            ));
        }
        let shorts = usize::from(u16_at(word, FIB_BASE).ok_or_else(damaged)?);
        let longs_at = FIB_BASE + 2 + shorts * 2;
        let longs = usize::from(u16_at(word, longs_at).ok_or_else(damaged)?);
        let main_length = u32_at(word, longs_at + 2 + MAIN_LENGTH * 4).ok_or_else(damaged)?;
        let blob = longs_at + 2 + longs * 4 + 2;
        let pair = |index: usize| -> Result<(u32, u32), Error> {
            Ok((
                u32_at(word, blob + index * 4).ok_or_else(damaged)?,
                u32_at(word, blob + index * 4 + 4).ok_or_else(damaged)?,
            ))
        };
        Ok(Self {
            table: if flags & TABLE_ONE != 0 {
                "1Table"
            } else {
                "0Table"
            },
            main_length,
            clx: pair(CLX)?,
            styles: pair(STYLE_SHEET)?,
            sections: pair(SECTIONS)?,
            paragraphs: pair(PARAGRAPH_BINS)?,
            characters: pair(CHARACTER_BINS)?,
            lists: pair(LISTS).unwrap_or_default(),
            list_instances: pair(LIST_INSTANCES).unwrap_or_default(),
        })
    }
}

fn stream(bytes: &[u8], name: &str, limits: &Limits, total: &mut u64) -> Result<Vec<u8>, Error> {
    let size = cfb::stream_size(bytes, name).ok_or_else(damaged)?;
    if size > limits.max_part_bytes {
        return Err(Error::new(
            ErrorKind::LimitExceeded,
            format!(
                "the {name} stream holds {size} bytes, more than the limit of {}",
                limits.max_part_bytes
            ),
        ));
    }
    *total = total.saturating_add(size);
    if *total > limits.max_total_bytes {
        return Err(Error::new(
            ErrorKind::LimitExceeded,
            format!(
                "the .doc file holds more than the limit of {} bytes",
                limits.max_total_bytes
            ),
        ));
    }
    let max = usize::try_from(size).unwrap_or(usize::MAX);
    cfb::stream(bytes, name, max).ok_or_else(damaged)
}

fn damaged() -> Error {
    Error::new(ErrorKind::CompoundFile, "the .doc file is damaged")
}

fn slice(bytes: &[u8], (start, length): (u32, u32)) -> Option<&[u8]> {
    let start = usize::try_from(start).ok()?;
    bytes.get(start..start.checked_add(usize::try_from(length).ok()?)?)
}

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    let pair = bytes.get(at..at.checked_add(2)?)?;
    Some(u16::from_le_bytes([pair[0], pair[1]]))
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    let quad = bytes.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes([quad[0], quad[1], quad[2], quad[3]]))
}
