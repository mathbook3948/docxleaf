use super::*;
use crate::model::Block;
use crate::model::Inline;
use crate::model::Paragraph;
use crate::model::Role;
use crate::model::Row;
use crate::model::TextStyle;

fn text_cell(text: &str, rows: u32) -> Cell {
    Cell {
        blocks: vec![Block::Paragraph(Paragraph {
            role: Role::Body,
            inlines: vec![Inline::Text {
                text: text.to_string(),
                style: TextStyle::default(),
            }],
        })],
        columns: 1,
        rows,
    }
}

#[test]
fn a_merged_cell_renders_once_however_many_rows_it_covers() {
    let mut rows = vec![Row {
        cells: vec![text_cell("North", 2001), text_cell("a", 1)],
    }];
    rows.extend((0..2000).map(|_| Row {
        cells: vec![text_cell("b", 1)],
    }));
    let (placements, contents) = placements(&Table { rows });
    assert_eq!(contents.len(), 2002);
    assert_eq!(placements.len(), 4002);
    assert_eq!(
        placements
            .iter()
            .filter(|placement| placement.content == 0)
            .count(),
        2001
    );
}
