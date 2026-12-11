use std::mem;

use crate::grid::Nest;
use crate::model::Block;
use crate::model::Inline;
use crate::model::Paragraph;
use crate::model::Parity;
use crate::model::Role;
use crate::model::Section;
use crate::model::SectionStart;
use crate::model::TextStyle;

use super::properties::Facts;
use super::properties::Paragraphs;
use super::properties::Styles;
use super::sections::Sections;
use super::text::Text;

const MAX_HEADING: u8 = 6;

pub(super) fn blocks(
    text: &Text,
    paragraphs: &Paragraphs,
    styles: &Styles,
    sections: &Sections,
    deepest: usize,
) -> (Vec<Block>, Vec<Section>) {
    let mut builder = Builder {
        paragraphs,
        styles,
        deepest,
        blocks: Vec::new(),
        nest: Nest::default(),
        segments: Vec::new(),
        inlines: Vec::new(),
        text: String::new(),
        fields: Vec::new(),
        hidden: 0,
    };
    let closed = closed_fields(&text.characters);
    let (mut begins, mut separators) = (0usize, 0usize);
    let characters = text.characters.iter().zip(&text.positions).zip(&text.cps);
    for ((character, position), cp) in characters {
        #[cfg(test)]
        super::worked(1);
        match *character {
            '\r' => builder.end_paragraph(*position, false),
            '\u{7}' => builder.end_paragraph(*position, true),
            '\u{c}' => match sections.ending_at(cp.saturating_add(1)) {
                Some(next) => {
                    builder.end_paragraph(*position, false);
                    builder.end_section(next);
                }
                None if builder.hidden == 0 => builder.page_break(),
                None => {}
            },
            '\u{13}' => {
                if closed.begins.get(begins).copied().unwrap_or(false) {
                    builder.fields.push(false);
                    builder.hidden += 1;
                }
                begins += 1;
            }
            '\u{14}' => {
                if closed.separators.get(separators).copied().unwrap_or(false)
                    && let Some(shown) = builder.fields.last_mut()
                    && !*shown
                {
                    *shown = true;
                    builder.hidden -= 1;
                }
                separators += 1;
            }
            '\u{15}' => {
                if builder.fields.pop() == Some(false) {
                    builder.hidden -= 1;
                }
            }
            _ if builder.hidden > 0 => {}
            '\u{b}' => builder.inline(Inline::LineBreak),
            '\u{1e}' => builder.text.push('-'),
            other if other == '\t' || !other.is_control() => builder.text.push(other),
            _ => {}
        }
    }
    if !builder.text.is_empty() || !builder.inlines.is_empty() {
        builder.end_paragraph(u32::MAX, false);
    }
    builder.nest.reach(0, &mut builder.blocks, &[]);
    (builder.blocks, sections.model())
}

struct Fields {
    begins: Vec<bool>,
    separators: Vec<bool>,
}

fn closed_fields(characters: &[char]) -> Fields {
    let mut begins = Vec::new();
    let mut owners = Vec::new();
    let mut open = Vec::new();
    for character in characters {
        match character {
            '\u{13}' => {
                open.push(begins.len());
                begins.push(false);
            }
            '\u{14}' => owners.push(open.last().copied()),
            '\u{15}' => {
                if let Some(begin) = open.pop() {
                    begins[begin] = true;
                }
            }
            _ => {}
        }
    }
    let separators = owners
        .into_iter()
        .map(|owner| owner.is_some_and(|begin| begins[begin]))
        .collect();
    Fields { begins, separators }
}

struct Builder<'d> {
    paragraphs: &'d Paragraphs,
    styles: &'d Styles,
    deepest: usize,
    blocks: Vec<Block>,
    nest: Nest,
    segments: Vec<Vec<Inline>>,
    inlines: Vec<Inline>,
    text: String,
    fields: Vec<bool>,
    hidden: usize,
}

impl Builder<'_> {
    fn flush_text(&mut self) {
        if !self.text.is_empty() {
            self.inlines.push(Inline::Text {
                text: mem::take(&mut self.text),
                style: TextStyle::default(),
            });
        }
    }

    fn inline(&mut self, inline: Inline) {
        self.flush_text();
        self.inlines.push(inline);
    }

    fn page_break(&mut self) {
        self.flush_text();
        let inlines = mem::take(&mut self.inlines);
        self.segments.push(inlines);
    }

    fn end_paragraph(&mut self, position: u32, cell_mark: bool) {
        self.flush_text();
        let last = mem::take(&mut self.inlines);
        let mut segments = mem::take(&mut self.segments);
        segments.push(last);
        let run = self.paragraphs.at(position);
        let facts = run.map_or_else(Facts::default, |run| run.facts);
        let level = if facts.in_table || facts.depth > 0 {
            usize::try_from(facts.depth)
                .unwrap_or(usize::MAX)
                .clamp(1, self.deepest)
        } else {
            0
        };
        let role = self.role(&facts);
        let page_break = facts
            .page_break
            .unwrap_or(self.styles.role(facts.style).page_break);
        if level == 0 {
            if page_break {
                self.nest.place(Block::PageBreak, 0, &mut self.blocks, &[]);
            }
            for (index, inlines) in segments.into_iter().enumerate() {
                if index > 0 {
                    self.nest
                        .place(Block::ManualPageBreak, 0, &mut self.blocks, &[]);
                }
                self.place(role.clone(), inlines, 0);
            }
            return;
        }
        let inlines: Vec<Inline> = segments.into_iter().flatten().collect();
        let (row_end, cell_end) = if level == 1 {
            (cell_mark && facts.row_end, cell_mark && !facts.row_end)
        } else {
            (
                facts.inner_row_end,
                !facts.inner_row_end && (facts.inner_cell || cell_mark),
            )
        };
        self.place(role, inlines, level);
        if row_end {
            let shape = run.and_then(|run| run.shape.as_ref());
            self.nest.end_row(level, &mut self.blocks, &[], shape);
        } else if cell_end {
            self.nest.end_cell(level, &mut self.blocks, &[]);
        }
    }

    fn place(&mut self, role: Role, inlines: Vec<Inline>, level: usize) {
        let empty = inlines.iter().all(|inline| match inline {
            Inline::Text { text, .. } => text.trim().is_empty(),
            _ => false,
        });
        if empty {
            self.nest.reach(level, &mut self.blocks, &[]);
            return;
        }
        let paragraph = Block::Paragraph(Paragraph { role, inlines });
        self.nest.place(paragraph, level, &mut self.blocks, &[]);
    }

    fn end_section(&mut self, next: Option<SectionStart>) {
        let Some(start) = next else {
            return;
        };
        self.nest.reach(0, &mut self.blocks, &[]);
        self.blocks.push(Block::SectionEnd);
        match start {
            SectionStart::NextPage => self.blocks.push(Block::PageBreak),
            SectionStart::Continuous => {}
            SectionStart::OddPage => self.blocks.push(Block::ParityBreak(Parity::Odd)),
            SectionStart::EvenPage => self.blocks.push(Block::ParityBreak(Parity::Even)),
        }
    }

    fn role(&self, facts: &Facts) -> Role {
        let style = self.styles.role(facts.style);
        match facts.outline.map(|level| level + 1).or(style.heading) {
            Some(level) if level <= MAX_HEADING => Role::Heading { level, label: None },
            _ if style.title => Role::Title,
            _ => Role::Body,
        }
    }
}
