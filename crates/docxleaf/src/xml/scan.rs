use quick_xml::events::BytesRef;
use quick_xml::events::BytesText;

use crate::error::Error;

use super::Attributes;
use super::Builder;
use super::Tag;

pub(super) struct Unread;

impl From<Error> for Unread {
    fn from(_: Error) -> Self {
        Self
    }
}

const SPACE: u8 = 1;
const MARKUP: u8 = 2;
const NAME_END: u8 = 4;
const SYNTAX: u8 = 8;

const CLASSES: [u8; 256] = {
    let mut classes = [0; 256];
    classes[b' ' as usize] = SPACE | NAME_END;
    classes[b'\t' as usize] = SPACE | NAME_END;
    classes[b'\r' as usize] = SPACE | NAME_END;
    classes[b'\n' as usize] = SPACE | NAME_END;
    classes[b'/' as usize] = NAME_END;
    classes[b'>' as usize] = NAME_END;
    classes[b'<' as usize] = MARKUP | SYNTAX;
    classes[b'&' as usize] = MARKUP | SYNTAX;
    classes[b'=' as usize] = SYNTAX;
    classes[b'"' as usize] = SYNTAX;
    classes[b'\'' as usize] = SYNTAX;
    classes
};

fn class(byte: u8) -> u8 {
    CLASSES[usize::from(byte)]
}

fn find(bytes: &[u8], from: usize, wanted: impl Fn(u8) -> bool) -> Option<usize> {
    let mut at = from;
    loop {
        if wanted(*bytes.get(at)?) {
            return Some(at);
        }
        at += 1;
    }
}

fn plain_run(bytes: &[u8], from: usize, ends: impl Fn(u8) -> bool) -> Result<usize, Unread> {
    let at = find(bytes, from, |byte| class(byte) & (NAME_END | SYNTAX) != 0).ok_or(Unread)?;
    match bytes.get(at) {
        Some(byte) if at > from && ends(*byte) => Ok(at),
        _ => Err(Unread),
    }
}

pub(super) fn read(text: &str, builder: &mut Builder<'_>) -> Result<(), Unread> {
    let bytes = text.as_bytes();
    let part = |from: usize, to: usize| text.get(from..to).ok_or(Unread);
    let mut open: Vec<&str> = Vec::new();
    let mut attributes: Vec<(&str, &str)> = Vec::new();
    let mut at = 0;
    if bytes.starts_with(b"<?xml") {
        let mut end = find(bytes, 5, |byte| byte == b'>').ok_or(Unread)?;
        while bytes.get(end - 1) != Some(&b'?') {
            end = find(bytes, end + 1, |byte| byte == b'>').ok_or(Unread)?;
        }
        at = end + 1;
    }
    loop {
        let Some(mark) = find(bytes, at, |byte| class(byte) & MARKUP != 0) else {
            if at < bytes.len() {
                builder.text(&BytesText::from_escaped(part(at, bytes.len())?).xml10_content())?;
            }
            break;
        };
        if mark > at {
            builder.text(&BytesText::from_escaped(part(at, mark)?).xml10_content())?;
        }
        if bytes.get(mark) == Some(&b'&') {
            let end = find(bytes, mark + 1, |byte| matches!(byte, b';' | b'&' | b'<'))
                .filter(|end| bytes.get(*end) == Some(&b';'))
                .ok_or(Unread)?;
            builder.reference(&BytesRef::new(part(mark + 1, end)?))?;
            at = end + 1;
            continue;
        }
        if bytes.get(mark + 1) == Some(&b'/') {
            let name = open.pop().ok_or(Unread)?;
            let rest = bytes.get(mark + 2..).ok_or(Unread)?;
            let end = if rest.starts_with(name.as_bytes()) && rest.get(name.len()) == Some(&b'>') {
                mark + 2 + name.len()
            } else {
                let end = find(bytes, mark + 2, |byte| byte == b'>').ok_or(Unread)?;
                if part(mark + 2, end)?.trim_end_matches([' ', '\t', '\r', '\n']) != name {
                    return Err(Unread);
                }
                end
            };
            builder.end()?;
            at = end + 1;
            continue;
        }
        if bytes.get(mark + 1..mark + 4) == Some(b"!--") {
            let mut end = mark + 1;
            loop {
                end = find(bytes, end + 1, |byte| byte == b'>').ok_or(Unread)?;
                if bytes.get(end - 2..end) == Some(b"--") {
                    break;
                }
            }
            if end < mark + 6 {
                return Err(Unread);
            }
            at = end + 1;
            continue;
        }
        if matches!(bytes.get(mark + 1), Some(b'!' | b'?')) {
            return Err(Unread);
        }
        let name_end = plain_run(bytes, mark + 1, |byte| class(byte) & NAME_END != 0)?;
        let name = part(mark + 1, name_end)?;
        attributes.clear();
        let mut cursor = name_end;
        let (content_end, empty) = loop {
            let next = find(bytes, cursor, |byte| class(byte) & SPACE == 0).ok_or(Unread)?;
            match bytes.get(next) {
                Some(b'>') => break (next, false),
                Some(b'/') if bytes.get(next + 1) == Some(&b'>') => break (next, true),
                _ if next == cursor => return Err(Unread),
                _ => {}
            }
            let key_end = plain_run(bytes, next, |byte| byte == b'=')?;
            let key = part(next, key_end)?;
            let quote = *bytes.get(key_end + 1).ok_or(Unread)?;
            if !matches!(quote, b'"' | b'\'') {
                return Err(Unread);
            }
            let value_end =
                find(bytes, key_end + 2, |byte| byte == quote || byte == b'<').ok_or(Unread)?;
            if bytes.get(value_end) != Some(&quote) {
                return Err(Unread);
            }
            if attributes.iter().any(|(earlier, _)| *earlier == key) {
                return Err(Unread);
            }
            attributes.push((key, part(key_end + 2, value_end)?));
            cursor = value_end + 1;
        };
        let content = part(mark + 1, content_end)?;
        let tag = Tag {
            name,
            attributes_raw: part(name_end, content_end)?,
            attributes: Attributes::Strict {
                content,
                list: &attributes,
            },
        };
        if empty {
            builder.empty(&tag)?;
            at = content_end + 2;
        } else {
            builder.start(&tag)?;
            open.push(name);
            at = content_end + 1;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "scan.test.rs"]
mod tests;
