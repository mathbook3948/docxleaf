use std::collections::HashMap;

use crate::error::Error;
use crate::model::Block;
use crate::model::Parity;
use crate::model::Section;
use crate::model::SectionStart;
use crate::model::Slots;
use crate::package::Package;
use crate::package::Part;
use crate::package::PartKind;
use crate::styles::toggle_is_on;
use crate::xml::Element;
use crate::xml::Ns;

use super::locate::MainBody;

pub(super) fn load_sections(
    package: &mut Package<'_>,
    document: &Part,
    main: &MainBody<'_>,
) -> Result<(Vec<Part>, Vec<Section>), Error> {
    let mut properties = Vec::new();
    section_properties(main.elements.iter().copied(), &mut properties);
    properties.extend(main.section);
    let mut indices: HashMap<String, usize> = HashMap::new();
    let mut parts: Vec<Part> = Vec::new();
    let mut sections: Vec<Section> = Vec::new();
    for section_properties in properties {
        let page_numbering = section_properties.child(Ns::W, "pgNumType");
        let mut section = Section {
            title_page: section_properties
                .child(Ns::W, "titlePg")
                .is_some_and(toggle_is_on),
            number_format: page_numbering
                .and_then(|numbering| numbering.attribute(Ns::W, "fmt"))
                .map(|format| format.trim().to_string())
                .filter(|format| !format.is_empty()),
            number_start: page_numbering
                .and_then(|numbering| numbering.attribute(Ns::W, "start"))
                .and_then(|start| start.trim().parse().ok()),
            start: section_start(section_properties),
            chapter_level: page_numbering
                .and_then(|numbering| numbering.attribute(Ns::W, "chapStyle"))
                .and_then(|level| level.trim().parse::<u8>().ok())
                .filter(|level| (1..=6).contains(level)),
            chapter_separator: page_numbering
                .and_then(|numbering| numbering.attribute(Ns::W, "chapSep"))
                .and_then(|separator| match separator.trim() {
                    "period" => Some('.'),
                    "colon" => Some(':'),
                    "emDash" => Some('\u{2014}'),
                    "enDash" => Some('\u{2013}'),
                    _ => None,
                }),
            ..Section::default()
        };
        for reference in section_properties.elements() {
            let (slots, kind) = match (reference.ns(), reference.name()) {
                (Ns::W, "headerReference") => (&mut section.headers, PartKind::Header),
                (Ns::W, "footerReference") => (&mut section.footers, PartKind::Footer),
                _ => continue,
            };
            let slot = match reference.attribute(Ns::W, "type") {
                None | Some("default") => &mut slots.default,
                Some("first") => &mut slots.first,
                Some("even") => &mut slots.even,
                Some(_) => continue,
            };
            if slot.is_some() {
                continue;
            }
            let Some(id) = reference.attribute(Ns::R, "id") else {
                continue;
            };
            let Some(name) = document.part_name(id, kind) else {
                continue;
            };
            let index = match indices.get(&name) {
                Some(index) => *index,
                None => {
                    let Some(part) = package.part_named(&name, kind)? else {
                        continue;
                    };
                    let index = parts.len();
                    indices.insert(name, index);
                    parts.push(part);
                    index
                }
            };
            *slot = Some(index);
        }
        if let Some(previous) = sections.last().cloned() {
            section.headers = inherit(section.headers, previous.headers);
            section.footers = inherit(section.footers, previous.footers);
        }
        sections.push(section);
    }
    Ok((parts, sections))
}

fn inherit(slots: Slots, previous: Slots) -> Slots {
    Slots {
        default: slots.default.or(previous.default),
        first: slots.first.or(previous.first),
        even: slots.even.or(previous.even),
    }
}

fn section_properties<'e>(
    elements: impl Iterator<Item = Element<'e>>,
    found: &mut Vec<Element<'e>>,
) {
    for element in elements {
        if element.ns() != Ns::W {
            continue;
        }
        match element.name() {
            "p" => found.extend(element.properties("pPr").child("sectPr")),
            "sdt" => {
                for content in element.children_named(Ns::W, "sdtContent") {
                    section_properties(content.elements(), found);
                }
            }
            "customXml" | "ins" | "moveTo" | "smartTag" => {
                section_properties(element.elements(), found);
            }
            _ => {}
        }
    }
}

fn section_start(section: Element<'_>) -> SectionStart {
    match section
        .child(Ns::W, "type")
        .and_then(|kind| kind.attribute(Ns::W, "val"))
        .map(str::trim)
    {
        Some("continuous" | "nextColumn") => SectionStart::Continuous,
        Some("oddPage") => SectionStart::OddPage,
        Some("evenPage") => SectionStart::EvenPage,
        _ => SectionStart::NextPage,
    }
}

pub(super) fn break_sections(blocks: Vec<Block>, sections: &[Section]) -> Vec<Block> {
    let mut ended = 0usize;
    let mut out = Vec::with_capacity(blocks.len());
    for block in blocks {
        let ends = matches!(block, Block::SectionEnd);
        out.push(block);
        if ends {
            ended = ended.saturating_add(1);
            let start = sections
                .get(ended)
                .map_or(SectionStart::NextPage, |section| section.start);
            match start {
                SectionStart::NextPage => out.push(Block::PageBreak),
                SectionStart::Continuous => {}
                SectionStart::OddPage => out.push(Block::ParityBreak(Parity::Odd)),
                SectionStart::EvenPage => out.push(Block::ParityBreak(Parity::Even)),
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "sections.test.rs"]
mod tests;
