use std::mem;

use crate::model::Inline;
use crate::model::PageField;
use crate::model::PageFormat;
use crate::model::PageValue;

pub(crate) fn is_form_choice(instruction: &str) -> bool {
    instruction.split_whitespace().next().is_some_and(|name| {
        name.eq_ignore_ascii_case("FORMCHECKBOX") || name.eq_ignore_ascii_case("FORMDROPDOWN")
    })
}

pub(crate) fn page_field(instruction: &str) -> Option<Inline> {
    let word = instruction.split_whitespace().next()?;
    let (value, default) = if word.eq_ignore_ascii_case("PAGE") {
        (PageValue::Page, PageFormat::Section)
    } else if word.eq_ignore_ascii_case("NUMPAGES") {
        (PageValue::Count, PageFormat::Decimal)
    } else if word.eq_ignore_ascii_case("SECTIONPAGES") {
        (PageValue::SectionPages, PageFormat::Decimal)
    } else {
        return None;
    };
    let rest = instruction.trim_start().get(word.len()..)?;
    let mut tokens = tokenize(rest).into_iter();
    let mut format = None;
    while let Some(token) = tokens.next() {
        if token == "\\*" {
            format = format.or(tokens.next().and_then(|name| format_switch(&name)));
        }
    }
    Some(Inline::Page(PageField {
        value,
        format: format.unwrap_or(default),
    }))
}

fn format_switch(name: &str) -> Option<PageFormat> {
    match name {
        "Arabic" => Some(PageFormat::Decimal),
        "roman" => Some(PageFormat::LowerRoman),
        "ROMAN" | "Roman" => Some(PageFormat::UpperRoman),
        "alphabetic" => Some(PageFormat::LowerLetter),
        "ALPHABETIC" | "Alphabetic" => Some(PageFormat::UpperLetter),
        _ => None,
    }
}

pub(crate) fn is_listing_field(instruction: &str) -> bool {
    instruction
        .split_whitespace()
        .next()
        .is_some_and(|name| name.eq_ignore_ascii_case("TOC") || name.eq_ignore_ascii_case("INDEX"))
}

pub(crate) fn link_instruction(instruction: &str) -> Option<String> {
    let name = instruction.split_whitespace().next()?;
    if ["REF", "PAGEREF", "NOTEREF"]
        .iter()
        .any(|field| name.eq_ignore_ascii_case(field))
    {
        return reference_instruction(instruction.trim_start().get(name.len()..)?);
    }
    hyperlink(instruction)
}

pub(crate) fn hyperlink(instruction: &str) -> Option<String> {
    let name = instruction.split_whitespace().next()?;
    if !name.eq_ignore_ascii_case("HYPERLINK") {
        return None;
    }
    let rest = instruction.trim_start();
    let rest = rest.get("HYPERLINK".len()..)?;
    let mut target = None;
    let mut anchor = None;
    let mut tokens = tokenize(rest).into_iter();
    while let Some(token) = tokens.next() {
        match token.as_str() {
            "\\l" => anchor = tokens.next(),
            "\\o" | "\\t" => {
                tokens.next();
            }
            switch if switch.starts_with('\\') => {}
            _ if target.is_none() => target = Some(token),
            _ => {}
        }
    }
    match (target, anchor) {
        (Some(target), Some(anchor)) => Some(format!("{target}#{anchor}")),
        (Some(target), None) => Some(target),
        (None, Some(anchor)) => Some(format!("#{anchor}")),
        (None, None) => None,
    }
}

fn reference_instruction(rest: &str) -> Option<String> {
    let tokens = tokenize(rest);
    let bookmark = tokens.iter().find(|token| !token.starts_with('\\'))?;
    tokens
        .iter()
        .any(|token| token.eq_ignore_ascii_case("\\h"))
        .then(|| format!("#{bookmark}"))
}

pub(crate) fn link_entry_title(inlines: &mut Vec<Inline>) {
    let Some(target) = drop_page_leader(inlines) else {
        return;
    };
    if inlines
        .iter()
        .any(|inline| matches!(inline, Inline::Link { .. }))
    {
        return;
    }
    let shown = inlines
        .iter()
        .rposition(|inline| !matches!(inline, Inline::Anchor(_)))
        .map_or(0, |at| at.saturating_add(1));
    let anchors = inlines.split_off(shown);
    if !inlines.is_empty() {
        let title = mem::take(inlines);
        inlines.push(Inline::Link {
            target,
            inlines: title,
        });
    }
    inlines.extend(anchors);
}

pub(crate) fn drop_page_leader(inlines: &mut Vec<Inline>) -> Option<String> {
    let tab_at = inlines
        .iter()
        .rposition(|inline| matches!(inline, Inline::Text { text, .. } if text.contains('\t')))?;
    let mut tail = String::new();
    let mut target = None;
    if let Some(Inline::Text { text, .. }) = inlines.get(tab_at) {
        tail.push_str(text.rsplit('\t').next().unwrap_or_default());
    }
    for inline in inlines.get(tab_at.saturating_add(1)..).unwrap_or_default() {
        match inline {
            Inline::Text { text, .. } => tail.push_str(text),
            Inline::Link {
                inlines,
                target: link,
            } => {
                plain_text_of(inlines, &mut tail);
                target = Some(link.clone());
            }
            Inline::Anchor(_) => {}
            _ => return None,
        }
    }
    if !is_page_number(tail.trim()) {
        return None;
    }
    let anchors: Vec<Inline> = inlines
        .drain(tab_at.saturating_add(1)..)
        .filter(|inline| matches!(inline, Inline::Anchor(_)))
        .collect();
    if let Some(Inline::Text { text, .. }) = inlines.last_mut()
        && let Some(cut) = text.rfind('\t')
    {
        text.truncate(cut);
        let kept = text.trim_end().len();
        text.truncate(kept);
    }
    inlines.extend(anchors);
    target
}

fn plain_text_of(inlines: &[Inline], out: &mut String) {
    for inline in inlines {
        match inline {
            Inline::Text { text, .. } => out.push_str(text),
            Inline::Link { inlines, .. } => plain_text_of(inlines, out),
            _ => {}
        }
    }
}

fn is_page_number(text: &str) -> bool {
    !text.is_empty()
        && (text.chars().all(|character| character.is_ascii_digit())
            || text
                .chars()
                .all(|character| "ivxlcdmIVXLCDM".contains(character)))
}

fn tokenize(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut characters = text.chars().peekable();
    while let Some(&next) = characters.peek() {
        if next.is_whitespace() {
            characters.next();
        } else if next == '"' {
            characters.next();
            let mut token = String::new();
            for character in characters.by_ref() {
                if character == '"' {
                    break;
                }
                token.push(character);
            }
            tokens.push(token);
        } else {
            let mut token = String::new();
            while let Some(&character) = characters.peek() {
                if character.is_whitespace() {
                    break;
                }
                token.push(character);
                characters.next();
            }
            tokens.push(token);
        }
    }
    tokens
}
