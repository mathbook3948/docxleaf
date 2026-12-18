use crate::xml::is_document_char;

use super::u16_at;
use super::u32_at;

const HEADER_SIZE: usize = 4;
const VERSION: u32 = 0xFFFF_FFFF;
const KIND: u16 = 0b11;
const CHOSEN_SHIFT: u16 = 2;
const CHOSEN: u16 = 0b1_1111;
const UNDEFINED: u16 = 25;
const CHECK_BOX: u16 = 1;
const DROP_DOWN: u16 = 2;
const LIMITS: usize = 4;
const AFTER_DEFAULT: usize = 5;
const EXTENDED: u16 = 0xFFFF;
const LIST_HEADER: usize = 6;

pub(super) fn value(data: &[u8], offset: u32) -> Option<String> {
    let at = usize::try_from(offset).ok()?;
    let mut at = at.checked_add(usize::from(u16_at(data, at.checked_add(HEADER_SIZE)?)?))?;
    if u32_at(data, at)? != VERSION {
        return None;
    }
    let bits = u16_at(data, at + 4)?;
    let kind = bits & KIND;
    let chosen = (bits >> CHOSEN_SHIFT) & CHOSEN;
    at = skip_string(data, at + 6 + LIMITS)?;
    let default = u16_at(data, at)?;
    let chosen = if chosen == UNDEFINED { default } else { chosen };
    match kind {
        CHECK_BOX => Some(if chosen == 0 { "\u{2610}" } else { "\u{2612}" }.to_string()),
        DROP_DOWN => {
            at += 2;
            for _ in 0..AFTER_DEFAULT {
                at = skip_string(data, at)?;
            }
            if u16_at(data, at)? != EXTENDED || chosen >= u16_at(data, at + 2)? {
                return None;
            }
            at += LIST_HEADER;
            for _ in 0..chosen {
                at = at.checked_add(2 + 2 * usize::from(u16_at(data, at)?))?;
            }
            let length = usize::from(u16_at(data, at)?);
            let units: Vec<u16> = data
                .get(at + 2..at.checked_add(2 + 2 * length)?)?
                .as_chunks::<2>()
                .0
                .iter()
                .map(|pair| u16::from_le_bytes(*pair))
                .collect();
            Some(
                char::decode_utf16(units)
                    .filter_map(Result::ok)
                    .filter(|character| is_document_char(*character))
                    .collect(),
            )
        }
        _ => None,
    }
}

fn skip_string(data: &[u8], at: usize) -> Option<usize> {
    at.checked_add(2 + 2 * usize::from(u16_at(data, at)?) + 2)
}

#[cfg(test)]
#[path = "forms.test.rs"]
mod tests;
