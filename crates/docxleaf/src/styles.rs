use std::collections::HashMap;

use crate::model::Role;
use crate::model::TextStyle;
use crate::model::Vertical;
use crate::xml::Element;
use crate::xml::Ns;

const MAX_CHAIN: usize = 64;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Styles {
    by_id: HashMap<String, StyleDef>,
    base_font: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ParagraphFacts {
    pub(crate) heading: Option<Role>,
    pub(crate) numbering: Option<NumberingRef>,
    pub(crate) quote: bool,
    pub(crate) code: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NumberingRef {
    pub(crate) num_id: String,
    pub(crate) level: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct StyleDef {
    numbering_kind: bool,
    name: Option<String>,
    based_on: Option<String>,
    outline_level: Option<u32>,
    num_id: Option<String>,
    num_level: Option<u8>,
    bold: Option<bool>,
    italic: Option<bool>,
    strike: Option<bool>,
    underline: Option<bool>,
    highlight: Option<bool>,
    caps: Option<bool>,
    small_caps: Option<bool>,
    vertical: Option<Vertical>,
    font: Option<String>,
}

pub(crate) fn toggle_is_on(element: Element<'_>) -> bool {
    !matches!(element.attribute(Ns::W, "val"), Some("false" | "0" | "off"))
}

impl StyleDef {
    fn read(style: Element<'_>) -> Self {
        let value_of = |name: &str| {
            style
                .child(Ns::W, name)
                .and_then(|element| element.attribute(Ns::W, "val"))
                .map(str::to_string)
        };
        let mut def = Self {
            name: value_of("name"),
            based_on: value_of("basedOn"),
            ..Self::default()
        };
        if let Some(paragraph) = style.child(Ns::W, "pPr") {
            def.outline_level = paragraph
                .child(Ns::W, "outlineLvl")
                .and_then(|element| element.attribute(Ns::W, "val"))
                .and_then(|value| value.trim().parse().ok());
            if let Some(numbering) = paragraph.child(Ns::W, "numPr") {
                def.num_id = numbering
                    .child(Ns::W, "numId")
                    .and_then(|element| element.attribute(Ns::W, "val"))
                    .map(|value| value.trim().to_string());
                def.num_level = numbering
                    .child(Ns::W, "ilvl")
                    .and_then(|element| element.attribute(Ns::W, "val"))
                    .and_then(|value| value.trim().parse().ok());
            }
        }
        if let Some(run) = style.child(Ns::W, "rPr") {
            def.bold = run.child(Ns::W, "b").map(toggle_is_on);
            def.italic = run.child(Ns::W, "i").map(toggle_is_on);
            def.caps = run.child(Ns::W, "caps").map(toggle_is_on);
            def.small_caps = run.child(Ns::W, "smallCaps").map(toggle_is_on);
            def.underline = run.child(Ns::W, "u").map(value_is_not_none);
            def.highlight = run.child(Ns::W, "highlight").map(value_is_not_none);
            def.vertical = run
                .child(Ns::W, "vertAlign")
                .map(|element| vertical_of(element.attribute(Ns::W, "val")));
            def.font = font_of(run);
            let single = run.child(Ns::W, "strike").map(toggle_is_on);
            let double = run.child(Ns::W, "dstrike").map(toggle_is_on);
            def.strike = match (single, double) {
                (None, None) => None,
                (single, double) => Some(single == Some(true) || double == Some(true)),
            };
        }
        def
    }

    fn heading_decision(&self) -> Option<Option<Role>> {
        if let Some(role) = self.name.as_deref().and_then(heading_of_name) {
            return Some(Some(role));
        }
        match self.outline_level? {
            level @ 0..=8 => Some(Some(Role::Heading(
                u8::try_from(level.saturating_add(1).min(6)).ok()?,
            ))),
            9 => Some(None),
            _ => None,
        }
    }
}

pub(crate) fn value_is_not_none(element: Element<'_>) -> bool {
    element
        .attribute(Ns::W, "val")
        .is_none_or(|value| !value.trim().eq_ignore_ascii_case("none"))
}

fn is_link_name(name: &str) -> bool {
    is_named(name, &["hyperlink", "followedhyperlink"])
}

pub(crate) fn vertical_of(value: Option<&str>) -> Vertical {
    match value.map(str::trim) {
        Some("superscript") => Vertical::Superscript,
        Some("subscript") => Vertical::Subscript,
        _ => Vertical::Baseline,
    }
}

pub(crate) fn font_of(properties: Element<'_>) -> Option<String> {
    let fonts = properties.child(Ns::W, "rFonts")?;
    if fonts.attribute(Ns::W, "asciiTheme").is_some() {
        return None;
    }
    let ascii = fonts.attribute(Ns::W, "ascii");
    let themed = fonts.attribute(Ns::W, "hAnsiTheme").is_some();
    ascii
        .or_else(|| (!themed).then(|| fonts.attribute(Ns::W, "hAnsi")).flatten())
        .map(str::trim)
        .filter(|font| !font.is_empty())
        .map(str::to_string)
}

fn is_monospace(font: &str) -> bool {
    font.split(|character: char| !character.is_alphanumeric())
        .map(str::to_lowercase)
        .any(|word| {
            word.ends_with("mono")
                || word.ends_with("coding")
                || MONOSPACE_WORDS.contains(&word.as_str())
        })
}

const MONOSPACE_WORDS: [&str; 14] = [
    "monospace",
    "monospaced",
    "courier",
    "consolas",
    "menlo",
    "monaco",
    "console",
    "typewriter",
    "inconsolata",
    "code",
    "hack",
    "fixedsys",
    "terminal",
    "cousine",
];

const CODE_PARAGRAPH_NAMES: [&str; 6] = [
    "html preformatted",
    "preformatted text",
    "source code",
    "code",
    "code block",
    "macro text",
];

const CODE_RUN_NAMES: [&str; 10] = [
    "html code",
    "html keyboard",
    "html typewriter",
    "html sample",
    "source text",
    "verbatim char",
    "code",
    "code char",
    "inline code",
    "macro text char",
];

fn is_named(name: &str, names: &[&str]) -> bool {
    let lowered = name.trim().to_lowercase();
    names.contains(&lowered.as_str())
}

const QUOTE_NAMES: [&str; 5] = [
    "quote",
    "intense quote",
    "block text",
    "block quotation",
    "quotations",
];

fn is_quote_name(name: &str) -> bool {
    is_named(name, &QUOTE_NAMES)
}

fn is_code_paragraph_name(name: &str) -> bool {
    is_named(name, &CODE_PARAGRAPH_NAMES)
}

fn is_code_run_name(name: &str) -> bool {
    is_named(name, &CODE_RUN_NAMES)
}

fn heading_of_name(name: &str) -> Option<Role> {
    let lowered = name.trim().to_lowercase();
    if lowered == "title" {
        return Some(Role::Title);
    }
    let number = lowered.strip_prefix("heading")?.trim_start();
    let level: u8 = number.parse().ok()?;
    (1..=9)
        .contains(&level)
        .then_some(Role::Heading(level.min(6)))
}

impl Styles {
    pub(crate) fn parse(root: Element<'_>) -> Self {
        let mut by_id = HashMap::new();
        for style in root.elements().filter(|element| element.is(Ns::W, "style")) {
            let Some(id) = style.attribute(Ns::W, "styleId") else {
                continue;
            };
            let mut def = StyleDef::read(style);
            def.numbering_kind = style.attribute(Ns::W, "type") == Some("numbering");
            by_id.entry(id.to_string()).or_insert(def);
        }
        let mut styles = Self {
            by_id,
            base_font: None,
        };
        let default_font = root
            .child(Ns::W, "docDefaults")
            .and_then(|defaults| defaults.child(Ns::W, "rPrDefault"))
            .and_then(|default| default.child(Ns::W, "rPr"))
            .and_then(font_of);
        let normal_font = root
            .elements()
            .find(|style| {
                style.is(Ns::W, "style")
                    && style.attribute(Ns::W, "type") == Some("paragraph")
                    && style
                        .attribute(Ns::W, "default")
                        .is_some_and(|value| matches!(value, "1" | "true" | "on"))
            })
            .and_then(|style| style.attribute(Ns::W, "styleId"))
            .and_then(|id| styles.font_of_chain(id));
        styles.base_font = normal_font.or(default_font);
        styles
    }

    fn font_of_chain(&self, style_id: &str) -> Option<String> {
        self.chain(style_id)
            .into_iter()
            .find_map(|def| def.font.clone())
    }

    pub(crate) fn is_code_font(&self, font: &str) -> bool {
        is_monospace(font)
            && !self
                .base_font
                .as_deref()
                .is_some_and(|base| base.eq_ignore_ascii_case(font))
    }

    fn has_code_font(&self, chain: &[&StyleDef]) -> bool {
        chain
            .iter()
            .find_map(|def| def.font.as_deref())
            .is_some_and(|font| self.is_code_font(font))
    }

    fn chain(&self, style_id: &str) -> Vec<&StyleDef> {
        let mut visited: Vec<&str> = Vec::new();
        let mut chain = Vec::new();
        let mut next = Some(style_id);
        while let Some(id) = next {
            if chain.len() >= MAX_CHAIN || visited.contains(&id) {
                break;
            }
            let Some((key, def)) = self.by_id.get_key_value(id) else {
                break;
            };
            visited.push(key.as_str());
            chain.push(def);
            next = def.based_on.as_deref();
        }
        chain
    }

    pub(crate) fn paragraph(&self, style_id: &str) -> ParagraphFacts {
        let chain = self.chain(style_id);
        let heading = chain
            .iter()
            .find_map(|def| def.heading_decision())
            .flatten();
        let numbering = chain
            .iter()
            .find(|def| def.num_id.is_some())
            .and_then(|def| {
                let num_id = def.num_id.as_deref()?;
                (num_id != "0").then(|| NumberingRef {
                    num_id: num_id.to_string(),
                    level: def.num_level.unwrap_or(0),
                })
            });
        let named = |test: fn(&str) -> bool| {
            chain
                .iter()
                .any(|def| def.name.as_deref().is_some_and(test))
        };
        ParagraphFacts {
            heading,
            numbering,
            quote: named(is_quote_name),
            code: named(is_code_paragraph_name) || self.has_code_font(&chain),
        }
    }

    pub(crate) fn is_link_style(&self, style_id: &str) -> bool {
        is_link_name(style_id)
            || self
                .chain(style_id)
                .iter()
                .any(|def| def.name.as_deref().is_some_and(is_link_name))
    }

    pub(crate) fn run(&self, style_id: &str) -> TextStyle {
        let chain = self.chain(style_id);
        TextStyle {
            bold: chain.iter().find_map(|def| def.bold).unwrap_or(false),
            italic: chain.iter().find_map(|def| def.italic).unwrap_or(false),
            strike: chain.iter().find_map(|def| def.strike).unwrap_or(false),
            vertical: chain
                .iter()
                .find_map(|def| def.vertical)
                .unwrap_or_default(),
            underline: !self.is_link_style(style_id)
                && chain.iter().find_map(|def| def.underline).unwrap_or(false),
            highlight: chain.iter().find_map(|def| def.highlight).unwrap_or(false),
            caps: chain.iter().find_map(|def| def.caps).unwrap_or(false),
            small_caps: chain.iter().find_map(|def| def.small_caps).unwrap_or(false),
            code: chain
                .iter()
                .any(|def| def.name.as_deref().is_some_and(is_code_run_name))
                || self.has_code_font(&chain),
        }
    }

    pub(crate) fn numbering_style_num_id(&self, style_id: &str) -> Option<&str> {
        let chain = self.chain(style_id);
        if !chain.first()?.numbering_kind {
            return None;
        }
        chain.into_iter().find_map(|def| def.num_id.as_deref())
    }
}

#[cfg(test)]
#[path = "styles.test.rs"]
mod tests;
