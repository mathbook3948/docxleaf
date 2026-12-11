use crate::model::TextStyle;
use crate::model::Vertical;

use super::properties::Sprms;
use super::properties::pages;
use super::u16_at;
use super::u32_at;

const FKP: usize = 512;
const DELETED: u16 = 0x0800;
const BOLD: u16 = 0x0835;
const ITALIC: u16 = 0x0836;
const STRIKE: u16 = 0x0837;
const SMALL_CAPS: u16 = 0x083A;
const CAPS: u16 = 0x083B;
const HIDDEN: u16 = 0x083C;
const DOUBLE_STRIKE: u16 = 0x2A53;
const UNDERLINE: u16 = 0x2A3E;
const POSITION: u16 = 0x2A48;
const HIGHLIGHT: u16 = 0x2A0C;
const STYLE: u16 = 0x4A30;
const SAME_AS_STYLE: u8 = 0x80;
const OPPOSITE_OF_STYLE: u8 = 0x81;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Look {
    bold: bool,
    italic: bool,
    strike: bool,
    underline: bool,
    highlight: bool,
    caps: bool,
    small_caps: bool,
    hidden: bool,
    deleted: bool,
    vertical: Vertical,
}

impl Look {
    pub(super) fn styled(sprms: &[u8], base: Self) -> Self {
        let mut look = base;
        look.apply(sprms, &base);
        look
    }

    fn apply(&mut self, sprms: &[u8], style: &Self) {
        for (code, operand) in Sprms::new(sprms) {
            #[cfg(test)]
            super::worked(1);
            let Some(value) = operand.first().copied() else {
                continue;
            };
            let toggle = |styled: bool| match value {
                0 => false,
                SAME_AS_STYLE => styled,
                OPPOSITE_OF_STYLE => !styled,
                _ => true,
            };
            match code {
                BOLD => self.bold = toggle(style.bold),
                ITALIC => self.italic = toggle(style.italic),
                STRIKE | DOUBLE_STRIKE => self.strike = toggle(style.strike),
                SMALL_CAPS => self.small_caps = toggle(style.small_caps),
                CAPS => self.caps = toggle(style.caps),
                HIDDEN => self.hidden = toggle(style.hidden),
                DELETED => self.deleted = value != 0,
                UNDERLINE => self.underline = value != 0,
                HIGHLIGHT => self.highlight = value != 0,
                POSITION => {
                    self.vertical = match value {
                        1 => Vertical::Superscript,
                        2 => Vertical::Subscript,
                        _ => Vertical::Baseline,
                    };
                }
                _ => {}
            }
        }
    }

    pub(super) fn without_emphasis(self) -> Self {
        Self {
            bold: false,
            italic: false,
            strike: false,
            ..self
        }
    }

    pub(super) fn shown(&self) -> bool {
        !self.hidden && !self.deleted
    }

    pub(super) fn caps(&self) -> bool {
        self.caps
    }

    pub(super) fn text_style(&self) -> TextStyle {
        TextStyle {
            bold: self.bold,
            italic: self.italic,
            strike: self.strike,
            underline: self.underline,
            highlight: self.highlight,
            vertical: self.vertical,
            caps: false,
            small_caps: self.small_caps && !self.caps,
            code: false,
        }
    }
}

struct Run<'w> {
    start: u32,
    end: u32,
    sprms: &'w [u8],
}

#[derive(Default)]
pub(super) struct Characters<'w> {
    runs: Vec<Run<'w>>,
}

impl<'w> Characters<'w> {
    pub(super) fn read(word: &'w [u8], table: &[u8], plc: (u32, u32)) -> Self {
        let mut runs = Vec::new();
        for fkp in pages(word, table, plc) {
            let crun = usize::from(fkp[FKP - 1]);
            for index in 0..crun {
                #[cfg(test)]
                super::worked(1);
                let (Some(start), Some(end)) =
                    (u32_at(fkp, index * 4), u32_at(fkp, (index + 1) * 4))
                else {
                    break;
                };
                let Some(offset) = fkp
                    .get((crun + 1) * 4 + index)
                    .map(|at| usize::from(*at) * 2)
                else {
                    break;
                };
                if start >= end {
                    continue;
                }
                let sprms = fkp
                    .get(offset)
                    .filter(|_| offset > 0)
                    .and_then(|size| fkp.get(offset + 1..offset + 1 + usize::from(*size)))
                    .unwrap_or_default();
                runs.push(Run { start, end, sprms });
            }
        }
        runs.sort_by_key(|run| run.start);
        Self { runs }
    }

    pub(super) fn index_at(&self, position: u32) -> Option<usize> {
        let index = self.runs.partition_point(|run| run.end <= position);
        self.runs
            .get(index)
            .filter(|run| run.start <= position)
            .map(|_| index)
    }

    pub(super) fn look(
        &self,
        index: Option<usize>,
        paragraph: Look,
        styles: &impl Fn(u16) -> Look,
    ) -> Look {
        let sprms = index
            .and_then(|index| self.runs.get(index))
            .map_or(&[][..], |run| run.sprms);
        let character = Sprms::new(sprms)
            .filter(|(code, _)| *code == STYLE)
            .filter_map(|(_, operand)| u16_at(operand, 0))
            .last();
        let style = character.map_or(paragraph, |character| {
            let look = styles(character);
            Look {
                deleted: paragraph.deleted,
                ..look.merged_over(paragraph)
            }
        });
        let mut look = style;
        look.apply(sprms, &style);
        look
    }
}

impl Look {
    fn merged_over(self, paragraph: Self) -> Self {
        Self {
            bold: self.bold || paragraph.bold,
            italic: self.italic || paragraph.italic,
            strike: self.strike || paragraph.strike,
            underline: self.underline || paragraph.underline,
            highlight: self.highlight || paragraph.highlight,
            caps: self.caps || paragraph.caps,
            small_caps: self.small_caps || paragraph.small_caps,
            hidden: self.hidden || paragraph.hidden,
            deleted: self.deleted || paragraph.deleted,
            vertical: if self.vertical == Vertical::Baseline {
                paragraph.vertical
            } else {
                self.vertical
            },
        }
    }
}
