use std::collections::HashMap;
use std::collections::HashSet;
use std::mem;
use std::slice;

use crate::anchors;
use crate::anchors::is_anchor_name;
use crate::error::Error;
use crate::lists::Lists;
use crate::lists::OpenList;
use crate::lists::default_indent;
use crate::lists::listing_entry;
use crate::math;
use crate::model::Block;
use crate::model::Document;
use crate::model::Inline;
use crate::model::Marker;
use crate::model::Note;
use crate::model::NoteKind;
use crate::model::Paragraph;
use crate::model::Role;
use crate::model::TextStyle;
use crate::numbering::Counters;
use crate::numbering::Numbering;
use crate::numbering::left_indent;
use crate::package::Package;
use crate::package::Part;
use crate::package::PartKind;
use crate::styles::CharacterRun;
use crate::styles::NumberingRef;
use crate::styles::RunBase;
use crate::styles::Styles;
use crate::styles::Toggles;
use crate::styles::font_of;
use crate::styles::highlight_of;
use crate::styles::own_font;
use crate::styles::toggle_is_on;
use crate::styles::underline_of;
use crate::styles::vertical_of;
use crate::symbols;
use crate::xml::Child;
use crate::xml::Element;
use crate::xml::Ns;
use crate::xml::Properties;
use crate::xml::is_document_char;

mod chunks;
mod controls;
mod fields;
mod graphics;
mod locate;
mod notes;
mod pictures;
mod resolved;
mod sections;
mod tables;

use chunks::Chunks;
use chunks::load_chunks;
use controls::Binding;
use controls::SHOWN_FLOOR;
use controls::SHOWN_PER_INPUT_BYTE;
use controls::load_binding;
use controls::push_lines;
use fields::Fields;
use fields::entry_title;
use fields::opens_listing;
use notes::CommentSource;
use notes::NoteSource;
use notes::ReferencedComment;
use notes::remap_inlines;
use pictures::Equations;
use pictures::load_equations;
use pictures::load_graphics;
use resolved::ResolvedStyles;
use sections::break_sections;
use sections::load_sections;

const MAX_GRID_COLUMNS: usize = 1024;
const PRIVATE_USE: std::ops::RangeInclusive<u32> = 0xE000..=0xF8FF;

pub(crate) fn read(package: &mut Package<'_>) -> Result<Document, Error> {
    read_as(package, Mode::Main)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Main,
    Chunk,
}

fn read_as(package: &mut Package<'_>, mode: Mode) -> Result<Document, Error> {
    let document = package.main_document()?;
    let styles = package
        .related_part(PartKind::Styles)?
        .map(|part| Styles::parse(part.root()))
        .unwrap_or_default();
    let numbering = package
        .related_part(PartKind::Numbering)?
        .map(|part| Numbering::parse(part.root(), &styles))
        .unwrap_or_else(Numbering::word_default);
    let footnotes = package.related_part(PartKind::Footnotes)?;
    let endnotes = package.related_part(PartKind::Endnotes)?;
    let comments = package.related_part(PartKind::Comments)?;
    let comments_extended = package.related_part(PartKind::CommentsExtended)?;
    let even_and_odd_headers = package
        .related_part(PartKind::Settings)?
        .and_then(|part| {
            part.root()
                .child(Ns::W, "evenAndOddHeaders")
                .map(toggle_is_on)
        })
        .unwrap_or(false);
    let main = locate::locate(&document)?;
    let (running_parts, sections) = match mode {
        Mode::Main => load_sections(package, &document, &main)?,
        Mode::Chunk => (Vec::new(), Vec::new()),
    };

    let parts: Vec<&Part> = [&document]
        .into_iter()
        .chain(footnotes.as_ref())
        .chain(endnotes.as_ref())
        .chain(comments.as_ref())
        .chain(&running_parts)
        .collect();
    let graphics = load_graphics(package, &parts)?;
    let equations = load_equations(package, &parts);

    let chunks = match mode {
        Mode::Main => load_chunks(package, &document)?,
        Mode::Chunk => Chunks::none(&document),
    };
    let binding = if parts.iter().any(|part| part.has_name("dataBinding")) {
        load_binding(package, styles.language())?
    } else {
        None
    };
    let shown_bytes_left = package
        .bytes_read()
        .saturating_mul(SHOWN_PER_INPUT_BYTE)
        .saturating_add(SHOWN_FLOOR);
    let mut reader = Reader {
        part: &document,
        chunks,
        binding,
        shown_bytes_left,
        graphics: &graphics,
        rendered_graphics: HashSet::new(),
        equations,
        styles: ResolvedStyles::new(&styles),
        numbering: &numbering,
        counters: Counters::default(),
        note_sources: [
            NoteSource::new(NoteKind::Footnote, footnotes.as_ref(), "footnote"),
            NoteSource::new(NoteKind::Endnote, endnotes.as_ref(), "endnote"),
        ],
        notes: Vec::new(),
        note_index: HashMap::new(),
        comment_source: CommentSource::new(comments.as_ref(), comments_extended.as_ref()),
        referenced_comments: Vec::new(),
        comment_index: HashMap::new(),
        fields: Fields::default(),
        lists: Lists::default(),
        ends_sections: mode == Mode::Main,
        drop_cap: Vec::new(),
        leading_breaks: Vec::new(),
        block_depth: 0,
        chapter: None,
        entry: false,
        table_styles: Vec::new(),
    };
    let mut blocks = reader.blocks(main.elements.iter().copied());
    if mode == Mode::Main {
        blocks = break_sections(blocks, &sections);
    }
    reader.ends_sections = false;
    let running: Vec<Vec<Block>> = running_parts
        .iter()
        .map(|part| reader.isolated_blocks(part, part.root()))
        .collect();
    let (comments, map) = reader.finish_comments();
    let mut document = Document {
        blocks,
        notes: reader.notes,
        comments,
        running,
        sections,
        even_and_odd_headers,
        pictures: Vec::new(),
    };
    if !map.is_empty() {
        document.for_each_inlines(&mut |inlines, _| remap_inlines(inlines, &map));
    }
    if mode == Mode::Main {
        anchors::resolve(&mut document);
    }
    Ok(document)
}

struct Reader<'r, 'e> {
    part: &'e Part,
    chunks: Chunks<'e>,
    binding: Option<Box<Binding>>,
    shown_bytes_left: u64,
    graphics: &'e HashMap<String, Part>,
    rendered_graphics: HashSet<String>,
    equations: Equations,
    styles: ResolvedStyles<'r>,
    numbering: &'r Numbering,
    counters: Counters,
    note_sources: [NoteSource<'e>; 2],
    notes: Vec<Note>,
    note_index: HashMap<(NoteKind, String), usize>,
    comment_source: CommentSource<'e>,
    referenced_comments: Vec<ReferencedComment>,
    comment_index: HashMap<String, usize>,
    fields: Fields,
    lists: Lists,
    ends_sections: bool,
    drop_cap: Vec<Inline>,
    leading_breaks: Vec<LeadingBreak<'e>>,
    block_depth: usize,
    chapter: Option<(u8, String)>,
    entry: bool,
    table_styles: Vec<Toggles>,
}

struct LeadingBreak<'e> {
    element: Element<'e>,
    depth: usize,
}

enum Piece {
    Inline(Inline),
    Break(Break),
}

#[derive(Clone, Copy)]
enum Break {
    Manual,
    Rendered,
    Paragraph,
}

impl Break {
    fn block(self) -> Option<Block> {
        match self {
            Break::Manual => Some(Block::ManualPageBreak),
            Break::Rendered => Some(Block::PageBreak),
            Break::Paragraph => None,
        }
    }
}

#[derive(Default)]
struct Content {
    pieces: Vec<Piece>,
    floating: Vec<Block>,
}

impl Content {
    fn push(&mut self, fields: &mut Fields, piece: Piece) {
        if let Err(piece) = fields.hold(piece) {
            self.pieces.push(piece);
        }
    }

    fn text(&mut self, fields: &mut Fields, text: String, style: TextStyle) {
        if text.is_empty() {
            return;
        }
        let text = if style.caps {
            text.to_uppercase()
        } else {
            text
        };
        let style = TextStyle {
            caps: false,
            small_caps: style.small_caps && !style.caps,
            ..style
        };
        self.push(fields, Piece::Inline(Inline::Text { text, style }));
    }
}

impl<'e> Reader<'_, 'e> {
    fn blocks(&mut self, elements: impl Iterator<Item = Element<'e>>) -> Vec<Block> {
        let outer_drop_cap = mem::take(&mut self.drop_cap);
        self.block_depth += 1;
        let mut blocks = Vec::new();
        for element in elements {
            self.collect_block(element, &mut blocks);
        }
        self.flush_drop_cap(&mut blocks);
        self.drop_cap = outer_drop_cap;
        let depth = self.block_depth;
        self.leading_breaks.retain(|pending| pending.depth < depth);
        self.block_depth -= 1;
        blocks
    }

    fn flush_drop_cap(&mut self, blocks: &mut Vec<Block>) {
        if !self.drop_cap.is_empty() {
            blocks.push(Block::Paragraph(Paragraph {
                role: Role::Body,
                inlines: mem::take(&mut self.drop_cap),
            }));
        }
    }

    fn collect_blocks(&mut self, container: Element<'e>, blocks: &mut Vec<Block>) {
        for element in container.elements() {
            self.collect_block(element, blocks);
        }
    }

    fn collect_block(&mut self, element: Element<'e>, blocks: &mut Vec<Block>) {
        if element.is(Ns::Math, "oMathPara") || element.is(Ns::Math, "oMath") {
            let latex = math::display(element);
            if !latex.is_empty() {
                blocks.push(Block::Math(latex));
            }
            return;
        }
        if element.ns() != Ns::W {
            return;
        }
        match element.name() {
            "p" => self.paragraph(element, blocks),
            "tbl" => {
                self.flush_drop_cap(blocks);
                self.lists.close();
                let mut lead = Content::default();
                let base = self.paragraph_run(None, &Role::Body);
                self.lead_with_breaks(&base, &mut lead);
                for piece in lead.pieces {
                    if let Piece::Break(kind) = piece {
                        blocks.extend(kind.block());
                    }
                }
                let anchors = table_anchors(element);
                if !anchors.is_empty() {
                    blocks.push(anchor_paragraph(anchors));
                }
                blocks.push(Block::Table(self.table(element)));
            }
            "br" => self.leading_breaks.push(LeadingBreak {
                element,
                depth: self.block_depth,
            }),
            "bookmarkStart" => {
                if let Some(anchor) = anchor_of(element) {
                    blocks.push(anchor_paragraph(vec![anchor]));
                }
            }
            "sdt" => {
                let unshown = self.control(element, true, |reader, content| {
                    reader.collect_blocks(content, blocks)
                });
                if let Some(lines) = unshown {
                    let mut inlines = Vec::new();
                    push_lines(&mut inlines, lines, TextStyle::default());
                    blocks.push(Block::Paragraph(Paragraph {
                        role: Role::Body,
                        inlines,
                    }));
                }
            }
            "altChunk" => self.alt_chunk(element, blocks),
            "customXml" | "ins" | "moveTo" | "smartTag" => {
                self.collect_blocks(element, blocks);
            }
            _ => {}
        }
    }

    fn lead_with_breaks(&mut self, base: &RunBase, content: &mut Content) {
        for pending in mem::take(&mut self.leading_breaks) {
            self.run_part(
                pending.element,
                base.apply(&CharacterRun::default()),
                None,
                content,
            );
        }
    }

    fn paragraph(&mut self, paragraph: Element<'e>, blocks: &mut Vec<Block>) {
        let properties = paragraph.properties("pPr");
        let drop_cap = is_drop_cap(&properties);
        let role = if drop_cap {
            Role::Body
        } else {
            self.role(paragraph, &properties)
        };
        if properties
            .child("pageBreakBefore")
            .is_some_and(toggle_is_on)
        {
            blocks.push(Block::PageBreak);
        }

        let mut content = Content::default();
        let base = self.paragraph_run(paragraph_style_id(&properties), &role);
        self.lead_with_breaks(&base, &mut content);
        self.inlines(paragraph, base, &mut content);
        self.flush_fields(&mut content);
        if drop_cap {
            for piece in content.pieces {
                match piece {
                    Piece::Inline(inline) => self.drop_cap.push(inline),
                    Piece::Break(kind) => blocks.extend(kind.block()),
                }
            }
        } else {
            let has_content = content.pieces.iter().any(
                |piece| matches!(piece, Piece::Inline(inline) if has_text(slice::from_ref(inline))),
            );
            if has_content && !self.drop_cap.is_empty() {
                let cap = mem::take(&mut self.drop_cap);
                content
                    .pieces
                    .splice(0..0, cap.into_iter().map(Piece::Inline));
            }
            if has_content {
                self.lists.end(&role);
            } else {
                self.lists.skip();
            }
            if self.entry {
                entry_title(&mut content.pieces);
            }
            let chapter = self.chapter.take().filter(|_| self.ends_sections);
            split_at_page_breaks(role, chapter, content.pieces, blocks);
        }
        blocks.extend(content.floating);

        if self.ends_sections && properties.child("sectPr").is_some() {
            blocks.push(Block::SectionEnd);
        }
    }

    fn role(&mut self, paragraph: Element<'_>, properties: &Properties<'_>) -> Role {
        self.chapter = None;
        let style = paragraph_style_id(properties)
            .map(|id| self.styles.paragraph(id))
            .unwrap_or_default();
        let direct_heading = properties
            .child("outlineLvl")
            .and_then(|level| level.attribute(Ns::W, "val"))
            .and_then(|level| level.trim().parse::<u8>().ok())
            .map(|level| {
                (level < 9).then(|| Role::Heading {
                    level: level.saturating_add(1).min(6),
                    label: None,
                })
            });
        let heading = direct_heading.unwrap_or(style.heading);
        let plain = if style.code {
            Role::Code
        } else if style.quote {
            Role::Quote
        } else {
            Role::Body
        };
        let numbering = direct_numbering(properties, style.numbering)
            .map(|reference| self.numbering.instance(reference));
        let marker = numbering.and_then(|reference| {
            self.counters
                .next(self.numbering, &reference.num_id, reference.level)
                .map(|marker| (reference, marker))
        });
        let numbered = match (&heading, marker) {
            (None, Some((reference, marker))) => {
                let indent = properties
                    .child("ind")
                    .and_then(left_indent)
                    .or_else(|| self.numbering.indent(&reference.num_id, reference.level))
                    .unwrap_or_else(|| default_indent(reference.level));
                let list = self
                    .numbering
                    .list_of(&reference.num_id)
                    .unwrap_or(reference.num_id.as_str())
                    .to_string();
                Some((
                    marker,
                    OpenList {
                        indent,
                        list,
                        level: reference.level,
                    },
                ))
            }
            (Some(Role::Heading { level, .. }), Some((reference, marker))) => {
                self.chapter = chapter_label(&marker).map(|label| (*level, label));
                Some((
                    marker,
                    OpenList {
                        indent: 0,
                        list: reference.num_id,
                        level: reference.level,
                    },
                ))
            }
            (None, None) => style
                .listing
                .filter(|_| self.in_listing(paragraph))
                .map(listing_entry),
            _ => None,
        };
        self.entry = numbered
            .as_ref()
            .is_some_and(|(_, list)| list.is_contents());
        let indent = properties
            .child("ind")
            .and_then(left_indent)
            .or(style.indent)
            .unwrap_or(0);
        self.lists.role(heading, plain, numbered, indent)
    }

    fn in_listing(&self, paragraph: Element<'_>) -> bool {
        self.fields.in_listing() || opens_listing(paragraph)
    }

    fn inlines(&mut self, parent: Element<'e>, style: RunBase, content: &mut Content) {
        for element in parent.elements() {
            match (element.ns(), element.name()) {
                (Ns::W, "r") => self.run(element, style, content),
                (Ns::W, "p") => {
                    self.inlines(element, style, content);
                    content.push(&mut self.fields, Piece::Break(Break::Paragraph));
                }
                (Ns::W, "hyperlink") => self.hyperlink(element, style, content),
                (Ns::W, "fldSimple") => self.simple_field(element, style, content),
                (Ns::W, "sdt") => {
                    let unshown = self.control(element, true, |reader, inner| {
                        reader.inlines(inner, style, content);
                    });
                    if let Some(lines) = unshown {
                        self.show_lines(lines, style.style, content);
                    }
                }
                (Ns::W, "ins" | "moveTo" | "smartTag" | "customXml" | "dir" | "bdo") => {
                    self.inlines(element, style, content);
                }
                (Ns::W, "bookmarkStart") => {
                    if let Some(anchor) = anchor_of(element) {
                        content.push(&mut self.fields, Piece::Inline(anchor));
                    }
                }
                _ => self.run_part(
                    element,
                    style.apply(&CharacterRun::default()),
                    None,
                    content,
                ),
            }
        }
    }

    fn equation(&mut self, element: Element<'_>, content: &mut Content) {
        let display = element.is(Ns::Math, "oMathPara");
        let latex = if display {
            math::display(element)
        } else {
            math::inline(element)
        };
        if !latex.is_empty() {
            content.push(
                &mut self.fields,
                Piece::Inline(Inline::Math { latex, display }),
            );
        }
    }

    fn run(&mut self, run: Element<'e>, inherited: RunBase, content: &mut Content) {
        let properties = run.properties("rPr");
        let id = properties
            .child("rStyle")
            .and_then(|style| style.attribute(Ns::W, "val"));
        let character = self.styles.character(id);
        let hidden = properties
            .child("vanish")
            .map_or_else(|| inherited.hides(&character), toggle_is_on);
        if hidden {
            return;
        }
        let style = self.run_style(&properties, &inherited, &character);
        if self.shows_bound_value(style, content) {
            return;
        }
        let symbol_font = match own_font(&properties) {
            Some(font) => font.as_deref().and_then(symbols::symbol_font_name),
            None => character.symbol_font.unwrap_or(inherited.symbol_font),
        };
        for element in run.elements() {
            self.run_part(element, style, symbol_font, content);
        }
    }

    fn text_part(
        &mut self,
        element: Element<'e>,
        style: TextStyle,
        symbol_font: Option<&str>,
        content: &mut Content,
    ) {
        for child in element.children() {
            match child {
                Child::Text(chunk) => {
                    let text = match symbol_font {
                        Some(font) => symbols::convert_text(font, chunk),
                        None => symbols::without_private_use(chunk.to_string()),
                    };
                    content.text(&mut self.fields, text, style);
                }
                Child::Element(inner) if inner.is(Ns::W, "t") => {
                    self.text_part(inner, style, symbol_font, content);
                }
                Child::Element(inner) if inner.is(Ns::W, "br") => {
                    self.run_part(inner, style, symbol_font, content);
                }
                Child::Element(_) => {}
            }
        }
    }

    fn run_part(
        &mut self,
        element: Element<'e>,
        style: TextStyle,
        symbol_font: Option<&str>,
        content: &mut Content,
    ) {
        if element.is(Ns::W, "t") {
            self.text_part(element, style, symbol_font, content);
            return;
        }
        if let Some(text) = character_text(element, symbol_font) {
            content.text(&mut self.fields, text, style);
            return;
        }
        match (element.ns(), element.name()) {
            (Ns::W, "br") => match element.attribute(Ns::W, "type") {
                Some("page") => content.push(&mut self.fields, Piece::Break(Break::Manual)),
                Some("column") => content.text(&mut self.fields, " ".to_string(), style),
                _ => content.push(&mut self.fields, Piece::Inline(Inline::LineBreak)),
            },
            (Ns::W, "cr") => content.push(&mut self.fields, Piece::Inline(Inline::LineBreak)),
            (Ns::W, "ruby") => {
                let part_text =
                    |name: &str| element.child(Ns::W, name).map(run_text).unwrap_or_default();
                let (base, reading) = (part_text("rubyBase"), part_text("rt"));
                if reading.trim().is_empty() {
                    content.text(&mut self.fields, base, style);
                } else if !base.is_empty() {
                    content.push(
                        &mut self.fields,
                        Piece::Inline(Inline::Ruby { base, reading }),
                    );
                }
            }
            (Ns::W, "lastRenderedPageBreak") => {
                content.push(&mut self.fields, Piece::Break(Break::Rendered));
            }
            (Ns::W, "footnoteReference") => {
                self.note_reference(NoteKind::Footnote, element, content)
            }
            (Ns::W, "endnoteReference") => self.note_reference(NoteKind::Endnote, element, content),
            (Ns::W, "commentReference") => self.comment_reference(element, content),
            (Ns::W, "fldChar") => self.field_char(element, style, content),
            (Ns::W, "instrText") => match self.fields.instruction() {
                None => self.text_part(element, style, symbol_font, content),
                Some(Some(instruction)) => instruction.push_str(&element.text()),
                Some(None) => {}
            },
            (Ns::W, "drawing" | "pict" | "object") => self.picture(element, content),
            (Ns::Math, "oMath" | "oMathPara") => self.equation(element, content),
            _ => {}
        }
    }

    fn paragraph_run(&mut self, id: Option<&str>, role: &Role) -> RunBase {
        match self.table_styles.last().copied() {
            Some(table) => {
                let shown = if matches!(role, Role::Code) {
                    role
                } else {
                    &Role::Body
                };
                self.styles.paragraph_run(id, shown).in_table(table)
            }
            None => self.styles.paragraph_run(id, role),
        }
    }

    fn run_style(
        &mut self,
        properties: &Properties<'_>,
        inherited: &RunBase,
        character: &CharacterRun,
    ) -> TextStyle {
        let mut style = inherited.apply(character);
        let toggle = |name: &'static str| properties.child(name).map(toggle_is_on);
        if let Some(bold) = toggle("b") {
            style.bold = bold;
        }
        if let Some(italic) = toggle("i") {
            style.italic = italic;
        }
        let (single, double) = inherited.strikes(character);
        style.strike = toggle("strike").unwrap_or(single) || toggle("dstrike").unwrap_or(double);
        if !character.link
            && let Some(underline) = properties.child("u").and_then(underline_of)
        {
            style.underline = underline;
        }
        if let Some(highlight) = properties.child("highlight").and_then(highlight_of) {
            style.highlight = highlight;
        }
        if let Some(caps) = toggle("caps") {
            style.caps = caps;
        }
        if let Some(small_caps) = toggle("smallCaps") {
            style.small_caps = small_caps;
        }
        if let Some(vertical) = properties.child("vertAlign").and_then(vertical_of) {
            style.vertical = vertical;
        }
        if let Some(font) = font_of(properties) {
            style.code = self.styles.is_code_font(&font);
        }
        style
    }

    fn detached_blocks(&mut self, part: &'e Part, container: Element<'e>) -> Vec<Block> {
        let outer_breaks = mem::take(&mut self.leading_breaks);
        let blocks = self.isolated_blocks(part, container);
        self.leading_breaks = outer_breaks;
        blocks
    }

    fn isolated_blocks(&mut self, part: &'e Part, container: Element<'e>) -> Vec<Block> {
        let outer_fields = mem::take(&mut self.fields);
        let outer_lists = mem::take(&mut self.lists);
        let outer_part = mem::replace(&mut self.part, part);
        let outer_ends = mem::replace(&mut self.ends_sections, false);
        let blocks = self.blocks(container.elements());
        self.ends_sections = outer_ends;
        self.part = outer_part;
        self.fields = outer_fields;
        self.lists = outer_lists;
        blocks
    }
}

fn chapter_label(marker: &Marker) -> Option<String> {
    let label = match marker {
        Marker::Bullet => return None,
        Marker::Number(number) => number.to_string(),
        Marker::Label(label) => label
            .trim_end_matches(|c: char| c == '.' || c.is_whitespace())
            .to_string(),
    };
    (!label.is_empty()).then_some(label)
}

fn split_at_page_breaks(
    role: Role,
    mut chapter: Option<(u8, String)>,
    pieces: Vec<Piece>,
    blocks: &mut Vec<Block>,
) {
    let mut push_chapter = |blocks: &mut Vec<Block>| {
        if let Some((level, label)) = chapter.take() {
            blocks.push(Block::Chapter { level, label });
        }
    };
    if !pieces.iter().any(|piece| matches!(piece, Piece::Break(_))) {
        push_chapter(blocks);
        blocks.push(Block::Paragraph(Paragraph {
            role,
            inlines: pieces
                .into_iter()
                .filter_map(|piece| match piece {
                    Piece::Inline(inline) => Some(inline),
                    Piece::Break(_) => None,
                })
                .collect(),
        }));
        return;
    }
    let mut role = Some(role);
    let mut inlines = Vec::new();
    for piece in pieces {
        match piece {
            Piece::Inline(inline) => inlines.push(inline),
            Piece::Break(kind) => {
                if has_text(&inlines) {
                    let role = role.take().unwrap_or(Role::Body);
                    push_chapter(blocks);
                    blocks.push(Block::Paragraph(Paragraph {
                        role,
                        inlines: mem::take(&mut inlines),
                    }));
                }
                blocks.extend(kind.block());
            }
        }
    }
    if role.is_some() {
        push_chapter(blocks);
    }
    blocks.push(Block::Paragraph(Paragraph {
        role: role.unwrap_or(Role::Body),
        inlines,
    }));
}

fn has_text(inlines: &[Inline]) -> bool {
    inlines.iter().any(|inline| match inline {
        Inline::Text { text, .. } => !text.trim().is_empty(),
        Inline::Link { inlines, .. } => has_text(inlines),
        Inline::NoteRef(_)
        | Inline::CommentRef(_)
        | Inline::Page(_)
        | Inline::Math { .. }
        | Inline::Ruby { .. }
        | Inline::Image { .. } => true,
        Inline::LineBreak | Inline::Anchor(_) => false,
    })
}

fn direct_numbering(
    properties: &Properties<'_>,
    inherited: Option<NumberingRef>,
) -> Option<NumberingRef> {
    if properties.child("numPr").is_none() {
        return inherited;
    }
    let value = |name: &'static str| {
        properties
            .all("numPr")
            .filter_map(|numbering| numbering.child(Ns::W, name))
            .last()
            .and_then(|element| element.attribute(Ns::W, "val"))
            .map(str::trim)
    };
    let level = value("ilvl").and_then(|level| level.parse::<u8>().ok());
    match value("numId") {
        Some("0") => None,
        Some(num_id) => Some(NumberingRef {
            num_id: num_id.to_string(),
            level: level.unwrap_or(0),
            direct: true,
        }),
        None => inherited.map(|reference| NumberingRef {
            level: level.unwrap_or(reference.level),
            ..reference
        }),
    }
}

fn run_text(container: Element<'_>) -> String {
    let mut text = String::new();
    for run in wrapped(container, "r") {
        let symbol_font = symbol_font_of(&run.properties("rPr"));
        for part in run.elements() {
            if let Some(part) = character_text(part, symbol_font.as_deref()) {
                text.push_str(&part);
            }
        }
    }
    text
}

fn text_element(element: Element<'_>) -> String {
    let mut text = String::new();
    for child in element.children() {
        match child {
            Child::Text(chunk) => text.push_str(chunk),
            Child::Element(inner) if inner.is(Ns::W, "t") => text.push_str(&text_element(inner)),
            Child::Element(_) => {}
        }
    }
    text
}

fn symbol_font_of(properties: &Properties<'_>) -> Option<String> {
    font_of(properties).filter(|font| symbols::is_symbol_font(font))
}

fn character_text(element: Element<'_>, symbol_font: Option<&str>) -> Option<String> {
    if element.ns() != Ns::W {
        return None;
    }
    match element.name() {
        "t" => {
            let text = text_element(element);
            Some(match symbol_font {
                Some(font) => symbols::convert_text(font, &text),
                None => symbols::without_private_use(text),
            })
        }
        "tab" | "ptab" => Some("\t".to_string()),
        "noBreakHyphen" => Some("-".to_string()),
        "sym" => Some(symbol(element).map(String::from).unwrap_or_default()),
        _ => None,
    }
}

fn is_drop_cap(properties: &Properties<'_>) -> bool {
    properties
        .child("framePr")
        .and_then(|frame| frame.attribute(Ns::W, "dropCap"))
        .is_some_and(|kind| matches!(kind.trim(), "drop" | "margin"))
}

fn anchor_of(element: Element<'_>) -> Option<Inline> {
    element
        .attribute(Ns::W, "name")
        .filter(|name| is_anchor_name(name))
        .map(|name| Inline::Anchor(name.to_string()))
}

fn anchor_paragraph(anchors: Vec<Inline>) -> Block {
    Block::Paragraph(Paragraph {
        role: Role::Body,
        inlines: anchors,
    })
}

fn table_anchors(table: Element<'_>) -> Vec<Inline> {
    let mut anchors: Vec<Inline> = table.elements().filter_map(anchor_of).collect();
    for row in wrapped(table, "tr") {
        anchors.extend(row.elements().filter_map(anchor_of));
    }
    anchors
}

fn wrapped<'e>(parent: Element<'e>, name: &'e str) -> Vec<Element<'e>> {
    let mut found = Vec::new();
    for element in parent.elements() {
        if element.is(Ns::W, name) {
            found.push(element);
        } else if element.is(Ns::W, "sdt") {
            for content in element.children_named(Ns::W, "sdtContent") {
                found.extend(wrapped(content, name));
            }
        } else if element.is(Ns::W, "customXml") || element.is(Ns::W, "ins") {
            found.extend(wrapped(element, name));
        }
    }
    found
}

fn symbol(element: Element<'_>) -> Option<char> {
    let code = element.attribute(Ns::W, "char")?;
    let code = u32::from_str_radix(code.trim(), 16).ok()?;
    if let Some(font) = element.attribute(Ns::W, "font")
        && symbols::is_symbol_font(font)
    {
        return symbols::to_unicode(font, code);
    }
    if PRIVATE_USE.contains(&code) {
        return None;
    }
    char::from_u32(code).filter(|character| is_document_char(*character))
}

fn form_value(data: Element<'_>) -> Option<String> {
    if let Some(check) = data.child(Ns::W, "checkBox") {
        let checked = check
            .child(Ns::W, "checked")
            .or_else(|| check.child(Ns::W, "default"))
            .is_some_and(toggle_is_on);
        return Some(if checked { "\u{2612}" } else { "\u{2610}" }.to_string());
    }
    let list = data.child(Ns::W, "ddList")?;
    let index = |name: &str| {
        list.child(Ns::W, name)
            .and_then(|chosen| chosen.attribute(Ns::W, "val"))
            .and_then(|value| value.trim().parse::<usize>().ok())
    };
    let chosen = index("result").or_else(|| index("default")).unwrap_or(0);
    list.children_named(Ns::W, "listEntry")
        .nth(chosen)
        .and_then(|entry| entry.attribute(Ns::W, "val"))
        .map(str::to_string)
}

fn paragraph_style_id<'a>(properties: &Properties<'a>) -> Option<&'a str> {
    properties.child("pStyle")?.attribute(Ns::W, "val")
}

#[cfg(test)]
#[path = "body.test.rs"]
mod tests;
