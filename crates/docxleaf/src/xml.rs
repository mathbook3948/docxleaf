use std::borrow::Cow;

use quick_xml::NsReader;
use quick_xml::escape::resolve_predefined_entity;
use quick_xml::events::BytesStart;
use quick_xml::events::Event;
use quick_xml::name::QName;
use quick_xml::name::ResolveResult;

use crate::error::Error;
use crate::error::ErrorKind;
use crate::limits::Limits;

const MARKUP_COMPATIBILITY: &str = "http://schemas.openxmlformats.org/markup-compatibility/2006";

const UNDERSTOOD: [&str; 17] = [
    "http://schemas.openxmlformats.org/wordprocessingml/2006/main",
    "http://purl.oclc.org/ooxml/wordprocessingml/main",
    "http://schemas.openxmlformats.org/drawingml/2006/main",
    "http://purl.oclc.org/ooxml/drawingml/main",
    "http://schemas.openxmlformats.org/drawingml/2006/picture",
    "http://purl.oclc.org/ooxml/drawingml/picture",
    "http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing",
    "http://purl.oclc.org/ooxml/drawingml/wordprocessingDrawing",
    "http://schemas.openxmlformats.org/officeDocument/2006/math",
    "http://purl.oclc.org/ooxml/officeDocument/math",
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
    "http://purl.oclc.org/ooxml/officeDocument/relationships",
    "http://schemas.microsoft.com/office/word/2010/wordml",
    "http://schemas.microsoft.com/office/word/2010/wordprocessingDrawing",
    "http://schemas.microsoft.com/office/word/2010/wordprocessingShape",
    "http://schemas.microsoft.com/office/word/2010/wordprocessingGroup",
    "http://schemas.microsoft.com/office/word/2010/wordprocessingCanvas",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ns {
    W,
    R,
    Rels,
    Wp,
    A,
    Diagram,
    Chart,
    Wps,
    Vml,
    Office,
    Math,
    W14,
    W15,
    None,
    Other,
}

impl Ns {
    fn of(uri: &str) -> Self {
        match uri {
            "http://schemas.openxmlformats.org/wordprocessingml/2006/main"
            | "http://purl.oclc.org/ooxml/wordprocessingml/main" => Self::W,
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
            | "http://purl.oclc.org/ooxml/officeDocument/relationships" => Self::R,
            "http://schemas.openxmlformats.org/package/2006/relationships" => Self::Rels,
            "http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing"
            | "http://purl.oclc.org/ooxml/drawingml/wordprocessingDrawing" => Self::Wp,
            "http://schemas.openxmlformats.org/drawingml/2006/main"
            | "http://purl.oclc.org/ooxml/drawingml/main" => Self::A,
            "http://schemas.openxmlformats.org/drawingml/2006/diagram"
            | "http://purl.oclc.org/ooxml/drawingml/diagram" => Self::Diagram,
            "http://schemas.openxmlformats.org/drawingml/2006/chart"
            | "http://purl.oclc.org/ooxml/drawingml/chart" => Self::Chart,
            "http://schemas.microsoft.com/office/word/2010/wordprocessingShape" => Self::Wps,
            "urn:schemas-microsoft-com:vml" => Self::Vml,
            "urn:schemas-microsoft-com:office:office" => Self::Office,
            "http://schemas.openxmlformats.org/officeDocument/2006/math"
            | "http://purl.oclc.org/ooxml/officeDocument/math" => Self::Math,
            "http://schemas.microsoft.com/office/word/2010/wordml" => Self::W14,
            "http://schemas.microsoft.com/office/word/2012/wordml" => Self::W15,
            _ => Self::Other,
        }
    }

    fn resolved(result: &ResolveResult<'_>) -> Self {
        match result {
            ResolveResult::Bound(namespace) => Self::of(namespace.0),
            ResolveResult::Unbound => Self::None,
            ResolveResult::Unknown(_) => Self::Other,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Attribute {
    pub(crate) ns: Ns,
    pub(crate) name: String,
    pub(crate) value: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Node {
    Element(Element),
    Text(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Element {
    pub(crate) ns: Ns,
    pub(crate) name: String,
    pub(crate) attributes: Vec<Attribute>,
    pub(crate) children: Vec<Node>,
}

#[derive(Debug)]
pub(crate) struct TreeBudget {
    remaining: u64,
    limit: u64,
}

impl TreeBudget {
    pub(crate) fn new(limits: &Limits) -> Self {
        Self {
            remaining: limits.max_tree_bytes,
            limit: limits.max_tree_bytes,
        }
    }

    fn charge(&mut self, bytes: usize) -> Result<(), Error> {
        let bytes = u64::try_from(bytes).unwrap_or(u64::MAX);
        self.remaining = self.remaining.checked_sub(bytes).ok_or_else(|| {
            Error::new(
                ErrorKind::LimitExceeded,
                format!("the parsed XML would hold more than {} bytes", self.limit),
            )
        })?;
        Ok(())
    }
}

pub(crate) fn parse_within(
    bytes: &[u8],
    limits: &Limits,
    budget: &mut TreeBudget,
) -> Result<Element, Error> {
    let text = decode(bytes)?;
    let mut reader = NsReader::from_str(&text);
    let mut open: Vec<Open> = Vec::new();
    let mut root = None;
    loop {
        let (resolved, event) = reader.read_resolved_event().map_err(bad_xml)?;
        let ns = Ns::resolved(&resolved);
        let markup_compatibility = matches!(&resolved, ResolveResult::Bound(namespace) if namespace.0 == MARKUP_COMPATIBILITY);
        let understood = |element: &Element| {
            markup_compatibility
                && element.name == "Choice"
                && requires_understood(&reader, element)
        };
        match event {
            Event::Start(start) => {
                check_depth(&open, limits)?;
                let element = start_element(&reader, ns, &start)?;
                budget.charge(element.footprint())?;
                let understood = understood(&element);
                open.push(Open::new(element, markup_compatibility, understood));
            }
            Event::Empty(start) => {
                check_depth(&open, limits)?;
                let element = start_element(&reader, ns, &start)?;
                budget.charge(element.footprint())?;
                let understood = understood(&element);
                let closed = Open::new(element, markup_compatibility, understood);
                if let Some(done) = close(&mut open, closed) {
                    if root.is_some() {
                        return Err(bad_xml("the part has more than one root element"));
                    }
                    root = Some(done);
                }
            }
            Event::End(_) => {
                let Some(closed) = open.pop() else {
                    return Err(bad_xml("an end tag closes no element"));
                };
                if let Some(done) = close(&mut open, closed) {
                    if root.is_some() {
                        return Err(bad_xml("the part has more than one root element"));
                    }
                    root = Some(done);
                }
            }
            Event::Text(chunk) => push_text(&mut open, &chunk.xml10_content(), budget)?,
            Event::CData(chunk) => push_text(&mut open, &chunk.xml10_content(), budget)?,
            Event::GeneralRef(reference) => {
                let character = match reference.resolve_char_ref().map_err(bad_xml)? {
                    Some(character) => character.to_string(),
                    None => resolve_predefined_entity(&reference)
                        .ok_or_else(|| bad_xml("an entity reference names no predefined entity"))?
                        .to_string(),
                };
                push_text(&mut open, &character, budget)?;
            }
            Event::DocType(_) => return Err(bad_xml("a part declares a document type")),
            Event::Eof => break,
            Event::Comment(_) | Event::Decl(_) | Event::PI(_) => {}
        }
    }
    if !open.is_empty() {
        return Err(bad_xml("the part ends inside an element"));
    }
    root.ok_or_else(|| bad_xml("the part has no root element"))
}

fn check_depth(open: &[Open], limits: &Limits) -> Result<(), Error> {
    if open.len() >= limits.max_depth {
        return Err(Error::new(
            ErrorKind::LimitExceeded,
            format!("XML nests deeper than {} elements", limits.max_depth),
        ));
    }
    Ok(())
}

struct Open {
    element: Element,
    markup_compatibility: bool,
    understood: bool,
    selected: Option<Vec<Node>>,
    fallback: Option<Vec<Node>>,
}

impl Open {
    fn new(element: Element, markup_compatibility: bool, understood: bool) -> Self {
        Self {
            element,
            markup_compatibility,
            understood,
            selected: None,
            fallback: None,
        }
    }

    fn is_alternate_content(&self) -> bool {
        self.markup_compatibility && self.element.name == "AlternateContent"
    }
}

fn requires_understood(reader: &NsReader<&[u8]>, choice: &Element) -> bool {
    let Some(requires) = choice
        .attributes
        .iter()
        .find(|attribute| attribute.ns == Ns::None && attribute.name == "Requires")
    else {
        return false;
    };
    let mut any = false;
    for prefix in requires.value.split_ascii_whitespace() {
        any = true;
        let probe = format!("{prefix}:x");
        let (resolved, _) = reader.resolver().resolve_element(QName(&probe));
        match resolved {
            ResolveResult::Bound(namespace) if UNDERSTOOD.contains(&namespace.0) => {}
            _ => return false,
        }
    }
    any
}

fn decode(bytes: &[u8]) -> Result<Cow<'_, str>, Error> {
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return utf8(rest);
    }
    let utf16 = |rest: &[u8], unit: fn([u8; 2]) -> u16| {
        let units = rest
            .chunks(2)
            .map(|pair| match pair {
                [a, b] => Ok(unit([*a, *b])),
                _ => Err(bad_xml("a UTF-16 part has an odd length")),
            })
            .collect::<Result<Vec<u16>, Error>>()?;
        String::from_utf16(&units)
            .map(Cow::Owned)
            .map_err(|_| bad_xml("a UTF-16 part holds an unpaired surrogate"))
    };
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        return utf16(rest, u16::from_le_bytes);
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        return utf16(rest, u16::from_be_bytes);
    }
    utf8(bytes)
}

fn utf8(bytes: &[u8]) -> Result<Cow<'_, str>, Error> {
    std::str::from_utf8(bytes)
        .map(Cow::Borrowed)
        .map_err(|_| bad_xml("a part is not UTF-8"))
}

fn start_element(
    reader: &NsReader<&[u8]>,
    ns: Ns,
    start: &BytesStart<'_>,
) -> Result<Element, Error> {
    let mut attributes = Vec::new();
    for attribute in start.attributes() {
        let attribute = attribute.map_err(bad_xml)?;
        if attribute.key.0 == "xmlns" || attribute.key.0.starts_with("xmlns:") {
            continue;
        }
        let (resolved, local) = reader.resolver().resolve_attribute(attribute.key);
        let value = attribute
            .normalized_value(quick_xml::XmlVersion::Implicit1_0)
            .map_err(bad_xml)?;
        attributes.push(Attribute {
            ns: Ns::resolved(&resolved),
            name: local.as_ref().to_string(),
            value: without_control_characters(&value).into_owned(),
        });
    }
    Ok(Element {
        ns,
        name: start.local_name().as_ref().to_string(),
        attributes,
        children: Vec::new(),
    })
}

fn close(open: &mut [Open], closed: Open) -> Option<Element> {
    let replacement = if closed.is_alternate_content() {
        closed.selected.or(closed.fallback).unwrap_or_default()
    } else if let Some(parent) = open
        .last_mut()
        .filter(|parent| parent.is_alternate_content() && closed.markup_compatibility)
    {
        match closed.element.name.as_str() {
            "Choice" if closed.understood && parent.selected.is_none() => {
                parent.selected = Some(closed.element.children);
            }
            "Fallback" if parent.fallback.is_none() => {
                parent.fallback = Some(closed.element.children);
            }
            _ => {}
        }
        return None;
    } else {
        vec![Node::Element(closed.element)]
    };
    match open.last_mut() {
        Some(parent) => {
            parent.element.children.extend(replacement);
            None
        }
        None => replacement.into_iter().find_map(|node| match node {
            Node::Element(element) => Some(element),
            Node::Text(_) => None,
        }),
    }
}

fn push_text(open: &mut [Open], chunk: &str, budget: &mut TreeBudget) -> Result<(), Error> {
    let Some(parent) = open.last_mut() else {
        return Ok(());
    };
    let chunk = without_control_characters(chunk);
    let chunk = chunk.as_ref();
    match parent.element.children.last_mut() {
        Some(Node::Text(text)) => {
            budget.charge(chunk.len())?;
            text.push_str(chunk);
        }
        _ => {
            budget.charge(size_of::<Node>().saturating_add(chunk.len()))?;
            parent.element.children.push(Node::Text(chunk.to_string()));
        }
    }
    Ok(())
}

pub(crate) fn is_document_char(character: char) -> bool {
    character >= ' ' || matches!(character, '\t' | '\n' | '\r')
}

fn without_control_characters(text: &str) -> Cow<'_, str> {
    let forbidden = |character: char| !is_document_char(character);
    if text.contains(forbidden) {
        Cow::Owned(
            text.chars()
                .filter(|character| !forbidden(*character))
                .collect(),
        )
    } else {
        Cow::Borrowed(text)
    }
}

fn bad_xml(error: impl std::fmt::Display) -> Error {
    Error::new(ErrorKind::BadXml, format!("bad XML: {error}"))
}

impl Element {
    fn footprint(&self) -> usize {
        self.attributes
            .iter()
            .map(|attribute| {
                size_of::<Attribute>()
                    .saturating_add(attribute.name.len())
                    .saturating_add(attribute.value.len())
            })
            .fold(
                size_of::<Node>().saturating_add(self.name.len()),
                usize::saturating_add,
            )
    }

    pub(crate) fn is(&self, ns: Ns, name: &str) -> bool {
        self.ns == ns && self.name == name
    }

    pub(crate) fn attribute(&self, ns: Ns, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|attribute| attribute.ns == ns && attribute.name == name)
            .map(|attribute| attribute.value.as_str())
    }

    pub(crate) fn elements(&self) -> impl Iterator<Item = &Element> {
        self.children.iter().filter_map(|node| match node {
            Node::Element(element) => Some(element),
            Node::Text(_) => None,
        })
    }

    pub(crate) fn child(&self, ns: Ns, name: &str) -> Option<&Element> {
        self.elements().find(|element| element.is(ns, name))
    }

    pub(crate) fn text(&self) -> String {
        let mut text = String::new();
        for node in &self.children {
            match node {
                Node::Text(chunk) => text.push_str(chunk),
                Node::Element(element) => text.push_str(&element.text()),
            }
        }
        text
    }
}

#[cfg(test)]
#[path = "xml.test.rs"]
mod tests;
