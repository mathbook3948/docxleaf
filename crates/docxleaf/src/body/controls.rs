use std::borrow::Cow;
use std::mem;

use crate::binding;
use crate::binding::Items;
use crate::binding::Stores;
use crate::dates;
use crate::dates::Formatted;
use crate::dates::Moment;
use crate::error::Error;
use crate::model::Inline;
use crate::model::TextStyle;
use crate::package::Package;
use crate::symbols;
use crate::xml::Child;
use crate::xml::Element;
use crate::xml::Ns;
use crate::xml::is_document_char;

use super::Content;
use super::Piece;
use super::Reader;

pub(super) const SHOWN_PER_INPUT_BYTE: u64 = 4;

pub(super) const SHOWN_FLOOR: u64 = 1024 * 1024;

pub(super) struct Binding {
    stores: Stores,
    bound: Option<Option<Vec<String>>>,
    repeating: usize,
    language: Option<String>,
}

pub(super) enum Scope {
    Unbound,
    Bound { outer: Option<Option<Vec<String>>> },
}

pub(super) fn load_binding(
    package: &mut Package<'_>,
    language: Option<&str>,
) -> Result<Option<Box<Binding>>, Error> {
    let mut stores = Stores::default();
    let limits = package.limits().clone();
    for (id, name) in package.data_store_parts() {
        let Ok(Some(bytes)) = package.part_bytes(&name) else {
            continue;
        };
        let id = match id {
            Some(id) => Some(id.to_string()),
            None => match package.data_store_properties(&name) {
                Some(properties) => match package.part_bytes(&properties) {
                    Ok(Some(properties)) => {
                        Stores::item_id(&properties, &limits, package.budget())?
                    }
                    _ => None,
                },
                None => None,
            },
        };
        let id = id.unwrap_or_else(|| format!("part:{name}"));
        stores.add(&id, &bytes, &limits, package.budget())?;
    }
    if stores.is_empty() {
        return Ok(None);
    }
    Ok(Some(Box::new(Binding {
        stores,
        bound: None,
        repeating: 0,
        language: language.map(str::to_string),
    })))
}

fn bind(binding: &mut Binding, shown_bytes_left: &mut u64, sdt: Element<'_>) -> Scope {
    if binding.repeating > 0 {
        return Scope::Unbound;
    }
    let Some((shown, multiline)) = bound_value(&binding.stores, sdt, binding.language.as_deref())
    else {
        return Scope::Unbound;
    };
    let bytes = u64::try_from(shown.len()).unwrap_or(u64::MAX);
    let Some(left) = shown_bytes_left.checked_sub(bytes) else {
        return Scope::Unbound;
    };
    *shown_bytes_left = left;
    let lines = binding::displayed(&shown, multiline);
    Scope::Bound {
        outer: binding.bound.replace(Some(lines)),
    }
}

#[derive(Clone, Copy)]
enum Control<'e> {
    Text { multiline: bool },
    List(Element<'e>),
    Date(Element<'e>),
    CheckBox(Element<'e>),
}

impl<'e> Control<'e> {
    fn of(properties: Element<'e>) -> Option<Self> {
        for property in properties.elements() {
            match (property.ns(), property.name()) {
                (Ns::W, "text") => {
                    let multiline = property
                        .attribute(Ns::W, "multiLine")
                        .is_some_and(|value| matches!(value, "1" | "true" | "on"));
                    return Some(Self::Text { multiline });
                }
                (Ns::W, "dropDownList" | "comboBox") => return Some(Self::List(property)),
                (Ns::W, "date") => return Some(Self::Date(property)),
                (Ns::W14, "checkbox") => return Some(Self::CheckBox(property)),
                (
                    Ns::W,
                    "picture" | "docPartObj" | "docPartList" | "group" | "citation"
                    | "bibliography" | "equation",
                ) => return None,
                _ => {}
            }
        }
        Some(Self::Text { multiline: false })
    }
}

fn bound_value<'s>(
    stores: &'s Stores,
    sdt: Element<'s>,
    language: Option<&str>,
) -> Option<(Cow<'s, str>, bool)> {
    let properties = sdt.child(Ns::W, "sdtPr")?;
    let binding = properties.child(Ns::W, "dataBinding")?;
    let control = Control::of(properties)?;
    let value = stores.value(
        binding.attribute(Ns::W, "storeItemID"),
        binding
            .attribute(Ns::W, "prefixMappings")
            .unwrap_or_default(),
        binding.attribute(Ns::W, "xpath")?,
    )?;
    if value.trim().is_empty() {
        return None;
    }
    let (shown, multiline): (Cow<'s, str>, bool) = match control {
        Control::Text { multiline } => (value.into(), multiline),
        Control::List(list) => {
            let item = list
                .children_named(Ns::W, "listItem")
                .find(|item| item.attribute(Ns::W, "value") == Some(value))
                .and_then(|item| item.attribute(Ns::W, "displayText"));
            (item.unwrap_or(value).into(), false)
        }
        Control::Date(date) => (bound_date(date, value, language)?, false),
        Control::CheckBox(check) => (check_box_glyph(check, value).to_string().into(), false),
    };
    (!shown.trim().is_empty()).then_some((shown, multiline))
}

fn bound_date<'s>(
    date: Element<'_>,
    value: &'s str,
    language: Option<&str>,
) -> Option<Cow<'s, str>> {
    let Some(moment) = Moment::parse(value) else {
        return Some(value.into());
    };
    let picture = date
        .child(Ns::W, "dateFormat")
        .and_then(|format| format.attribute(Ns::W, "val"))?;
    let language = date
        .child(Ns::W, "lid")
        .and_then(|lid| lid.attribute(Ns::W, "val"))
        .or(language);
    match moment.format(picture, language.is_none_or(dates::is_english)) {
        Formatted::Text(text) => Some(text.into()),
        Formatted::NeedsNames => None,
    }
}

fn check_box_glyph(check: Element<'_>, value: &str) -> char {
    let checked = matches!(value.trim(), "true" | "1");
    let (state, fallback) = if checked {
        ("checkedState", '\u{2612}')
    } else {
        ("uncheckedState", '\u{2610}')
    };
    check
        .child(Ns::W14, state)
        .and_then(|state| {
            let code = u32::from_str_radix(state.attribute(Ns::W14, "val")?.trim(), 16).ok()?;
            match state.attribute(Ns::W14, "font") {
                Some(font) if symbols::is_symbol_font(font) => symbols::to_unicode(font, code),
                _ => char::from_u32(code),
            }
        })
        .filter(|glyph| {
            is_document_char(*glyph) && !glyph.is_whitespace() && !symbols::is_private_use(*glyph)
        })
        .unwrap_or(fallback)
}

struct Repeat<'e> {
    items: Items,
    count: u32,
    template: Element<'e>,
}

fn expand<'e>(
    binding: &mut Binding,
    shown_bytes_left: &mut u64,
    sdt: Element<'e>,
) -> Option<Repeat<'e>> {
    if binding.repeating > 0 {
        return None;
    }
    let properties = sdt.child(Ns::W, "sdtPr")?;
    properties.child(Ns::W15, "repeatingSection")?;
    let data = properties.child(Ns::W15, "dataBinding")?;
    let items = binding.stores.items(
        data.attribute(Ns::W, "storeItemID"),
        data.attribute(Ns::W, "prefixMappings").unwrap_or_default(),
        data.attribute(Ns::W, "xpath")?,
    )?;
    let count = binding.stores.count(&items);
    if count == 0 {
        return None;
    }
    let template = sdt
        .children_named(Ns::W, "sdtContent")
        .flat_map(Element::elements)
        .find(|element| {
            element.is(Ns::W, "sdt")
                && element.child(Ns::W, "sdtPr").is_some_and(|properties| {
                    properties.child(Ns::W15, "repeatingSectionItem").is_some()
                })
        })?;
    let cost = u64::from(count).saturating_mul(weight(template));
    *shown_bytes_left = shown_bytes_left.checked_sub(cost)?;
    Some(Repeat {
        items,
        count,
        template,
    })
}

fn weight(element: Element<'_>) -> u64 {
    let mut total = 0u64;
    let mut pending = vec![element];
    while let Some(element) = pending.pop() {
        #[cfg(test)]
        crate::work::Work::Binding.add(1);
        total = total.saturating_add(1);
        for child in element.children() {
            match child {
                Child::Element(child) => pending.push(child),
                Child::Text(text) => {
                    total = total.saturating_add(u64::try_from(text.len()).unwrap_or(u64::MAX));
                }
            }
        }
    }
    total
}

fn repeats(sdt: Element<'_>) -> bool {
    sdt.child(Ns::W, "sdtPr").is_some_and(|properties| {
        properties.elements().any(|property| {
            property.is(Ns::W15, "repeatingSection") || property.is(Ns::W15, "repeatingSectionItem")
        })
    })
}

pub(super) fn push_lines(inlines: &mut Vec<Inline>, lines: Vec<String>, style: TextStyle) {
    for (index, line) in lines.into_iter().enumerate() {
        if index > 0 {
            inlines.push(Inline::LineBreak);
        }
        if !line.is_empty() {
            inlines.push(Inline::Text { text: line, style });
        }
    }
}

impl<'e> Reader<'_, 'e> {
    pub(super) fn control(
        &mut self,
        sdt: Element<'e>,
        shows_text: bool,
        mut read: impl FnMut(&mut Self, Element<'e>),
    ) -> Option<Vec<String>> {
        let Some(binding) = self.binding.as_deref_mut() else {
            for content in sdt.children_named(Ns::W, "sdtContent") {
                read(self, content);
            }
            return None;
        };
        if let Some(repeat) = expand(binding, &mut self.shown_bytes_left, sdt) {
            for index in 0..repeat.count {
                let binding = self.binding.as_deref_mut()?;
                let Some(item) = binding.stores.item(&repeat.items, index) else {
                    continue;
                };
                let outer = binding.stores.enter(&repeat.items, item);
                for content in repeat.template.children_named(Ns::W, "sdtContent") {
                    read(self, content);
                }
                self.binding
                    .as_deref_mut()?
                    .stores
                    .leave(&repeat.items, outer);
            }
            return None;
        }
        let repeats = usize::from(repeats(sdt));
        binding.repeating += repeats;
        let scope = if shows_text {
            bind(binding, &mut self.shown_bytes_left, sdt)
        } else {
            Scope::Unbound
        };
        for content in sdt.children_named(Ns::W, "sdtContent") {
            read(self, content);
        }
        let binding = self.binding.as_deref_mut()?;
        binding.repeating -= repeats;
        match scope {
            Scope::Unbound => None,
            Scope::Bound { outer } => mem::replace(&mut binding.bound, outer)?,
        }
    }

    pub(super) fn shows_bound_value(&mut self, style: TextStyle, content: &mut Content) -> bool {
        let Some(bound) = self
            .binding
            .as_deref_mut()
            .and_then(|binding| binding.bound.as_mut())
        else {
            return false;
        };
        if let Some(lines) = bound.take() {
            self.show_lines(lines, style, content);
        }
        true
    }

    pub(super) fn show_lines(
        &mut self,
        lines: Vec<String>,
        style: TextStyle,
        content: &mut Content,
    ) {
        for (index, line) in lines.into_iter().enumerate() {
            if index > 0 {
                content.push(&mut self.fields, Piece::Inline(Inline::LineBreak));
            }
            content.text(&mut self.fields, line, style);
        }
    }
}
