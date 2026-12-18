use std::mem;

use crate::fields::drop_page_leader;
use crate::fields::is_form_choice;
use crate::fields::is_listing_field;
use crate::fields::link_entry_title;
use crate::fields::link_instruction;
use crate::fields::page_field;
use crate::model::Inline;
use crate::model::TextStyle;
use crate::styles::RunBase;
use crate::xml::Element;
use crate::xml::Ns;

use super::Content;
use super::Piece;
use super::Reader;
use super::form_value;

struct Field {
    instruction: String,
    pieces: Vec<Piece>,
    form: Option<(String, TextStyle)>,
    in_result: bool,
    listing: bool,
}

#[derive(Default)]
pub(super) struct Fields {
    open: Vec<Field>,
    listing: usize,
    unflushed: usize,
}

impl Fields {
    fn begin(&mut self, form: Option<(String, TextStyle)>) {
        self.open.push(Field {
            instruction: String::new(),
            pieces: Vec::new(),
            form,
            in_result: false,
            listing: false,
        });
    }

    pub(super) fn instruction(&mut self) -> Option<Option<&mut String>> {
        let field = self.open.last_mut()?;
        Some((!field.in_result).then_some(&mut field.instruction))
    }

    fn separate(&mut self) {
        let Some(field) = self.open.last_mut() else {
            return;
        };
        if !field.in_result && is_listing_field(&field.instruction) {
            field.listing = true;
            self.listing += 1;
        }
        field.in_result = true;
    }

    fn end(&mut self) -> Option<Field> {
        let field = self.open.pop()?;
        if field.listing {
            self.listing -= 1;
        }
        self.unflushed = self.unflushed.min(self.open.len());
        Some(field)
    }

    pub(super) fn hold(&mut self, piece: Piece) -> Result<(), Piece> {
        let Some(index) = self.open.len().checked_sub(1) else {
            return Err(piece);
        };
        let field = &mut self.open[index];
        if field.in_result {
            field.pieces.push(piece);
            self.unflushed = self.unflushed.min(index);
        }
        Ok(())
    }

    fn flush(&mut self, out: &mut Vec<Piece>) {
        for field in self.open.iter_mut().skip(self.unflushed) {
            #[cfg(test)]
            crate::work::Work::Binding.add(1);
            out.append(&mut field.pieces);
        }
        self.unflushed = self.open.len();
    }

    pub(super) fn in_listing(&self) -> bool {
        self.listing > 0
    }
}

pub(super) fn opens_listing(paragraph: Element<'_>) -> bool {
    let mut opening = Opening::default();
    opening.walk(paragraph)
}

#[derive(Default)]
struct Opening {
    depth: usize,
    instruction: String,
}

impl Opening {
    fn walk(&mut self, parent: Element<'_>) -> bool {
        for element in parent.elements().filter(|element| element.ns() == Ns::W) {
            let found = match element.name() {
                "r" => self.run(element),
                "sdt" => element
                    .child(Ns::W, "sdtContent")
                    .is_some_and(|content| self.walk(content)),
                "ins" | "moveTo" | "smartTag" | "customXml" | "dir" | "bdo" => self.walk(element),
                _ => false,
            };
            if found {
                return true;
            }
        }
        false
    }

    fn run(&mut self, run: Element<'_>) -> bool {
        for part in run.elements() {
            match (part.name(), part.attribute(Ns::W, "fldCharType")) {
                ("fldChar", Some("begin")) => self.depth += 1,
                ("fldChar", Some("separate" | "end")) if self.depth == 1 => {
                    if is_listing_field(&self.instruction) {
                        return true;
                    }
                    self.instruction.clear();
                    self.depth = 0;
                }
                ("fldChar", Some("end")) => self.depth = self.depth.saturating_sub(1),
                ("instrText", _) if self.depth == 1 => self.instruction.push_str(&part.text()),
                _ => {}
            }
        }
        false
    }
}

pub(super) fn entry_title(pieces: &mut Vec<Piece>) {
    let mut inlines = Vec::new();
    let mut breaks = Vec::new();
    for piece in pieces.drain(..) {
        match piece {
            Piece::Inline(inline) => inlines.push(inline),
            Piece::Break(kind) => breaks.push(Piece::Break(kind)),
        }
    }
    link_entry_title(&mut inlines);
    pieces.extend(breaks);
    pieces.extend(inlines.into_iter().map(Piece::Inline));
}

impl<'e> Reader<'_, 'e> {
    pub(super) fn hyperlink(&mut self, link: Element<'e>, style: RunBase, content: &mut Content) {
        let target = link
            .attribute(Ns::R, "id")
            .and_then(|id| self.part.hyperlink(id))
            .map(str::to_string)
            .or_else(|| {
                link.attribute(Ns::W, "anchor")
                    .map(|anchor| format!("#{anchor}"))
            });
        let mut inner = Content::default();
        let outer_fields = mem::take(&mut self.fields);
        self.inlines(link, style, &mut inner);
        self.flush_fields(&mut inner);
        self.fields = outer_fields;
        content.floating.append(&mut inner.floating);
        self.wrap_link(target, inner.pieces, content);
    }

    pub(super) fn simple_field(
        &mut self,
        field: Element<'e>,
        style: RunBase,
        content: &mut Content,
    ) {
        let instruction = field.attribute(Ns::W, "instr");
        if let Some(inline) = instruction.and_then(page_field) {
            content.push(&mut self.fields, Piece::Inline(inline));
            return;
        }
        let target = instruction.and_then(link_instruction);
        let mut inner = Content::default();
        let outer_fields = mem::take(&mut self.fields);
        self.inlines(field, style, &mut inner);
        self.flush_fields(&mut inner);
        self.fields = outer_fields;
        content.floating.append(&mut inner.floating);
        self.wrap_link(target, inner.pieces, content);
    }

    fn wrap_link(&mut self, target: Option<String>, pieces: Vec<Piece>, content: &mut Content) {
        let Some(target) = target.filter(|target| !target.is_empty()) else {
            for piece in pieces {
                content.push(&mut self.fields, piece);
            }
            return;
        };
        let mut inlines = Vec::new();
        let mut breaks = Vec::new();
        for piece in pieces {
            match piece {
                Piece::Inline(inline) => inlines.push(inline),
                Piece::Break(kind) => breaks.push(Piece::Break(kind)),
            }
        }
        if target.starts_with('#') {
            let _ = drop_page_leader(&mut inlines);
        }
        for inline in &mut inlines {
            if let Inline::Text { style, .. } = inline {
                style.underline = false;
            }
        }
        content.push(
            &mut self.fields,
            Piece::Inline(Inline::Link { target, inlines }),
        );
        for piece in breaks {
            content.push(&mut self.fields, piece);
        }
    }

    pub(super) fn field_char(
        &mut self,
        element: Element<'_>,
        style: TextStyle,
        content: &mut Content,
    ) {
        match element.attribute(Ns::W, "fldCharType") {
            Some("begin") => self.fields.begin(
                element
                    .child(Ns::W, "ffData")
                    .and_then(form_value)
                    .map(|text| (text, style)),
            ),
            Some("separate") => self.fields.separate(),
            Some("end") => {
                if let Some(field) = self.fields.end() {
                    if let Some((text, style)) = field.form
                        && is_form_choice(&field.instruction)
                    {
                        content.text(&mut self.fields, text, style);
                        return;
                    }
                    if let Some(inline) = page_field(&field.instruction) {
                        content.push(&mut self.fields, Piece::Inline(inline));
                        return;
                    }
                    let target = link_instruction(&field.instruction);
                    self.wrap_link(target, field.pieces, content);
                }
            }
            _ => {}
        }
    }

    pub(super) fn flush_fields(&mut self, content: &mut Content) {
        self.fields.flush(&mut content.pieces);
    }
}

#[cfg(test)]
#[path = "fields.test.rs"]
mod tests;
