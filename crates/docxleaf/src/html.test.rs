use super::*;

fn read(markup: &str) -> Vec<Block> {
    read_chunk(
        markup.as_bytes(),
        "text/html; charset=utf-8",
        &Limits::default(),
    )
}

#[test]
fn spans_are_bounded() {
    let blocks = read("<table><tr><td colspan=\"99999999\" rowspan=\"0\">x</td></tr></table>");
    let Some(Block::Table(table)) = blocks.first() else {
        panic!("{blocks:?}");
    };
    let cell = table.rows.first().and_then(|row| row.cells.first());
    assert_eq!(
        cell.map(|cell| (cell.columns, cell.rows)),
        Some((MAX_SPAN, 1))
    );
}

#[test]
fn unknown_media_types_read_nothing() {
    let blocks = read_chunk(b"<p>x</p>", "application/rtf", &Limits::default());
    assert!(blocks.is_empty());
}

#[test]
fn whitespace_collapses_between_inline_elements() {
    let blocks = read("<p>  a \n <b> b </b>\tc  </p>");
    let Some(Block::Paragraph(paragraph)) = blocks.first() else {
        panic!("{blocks:?}");
    };
    let text: String = paragraph
        .inlines
        .iter()
        .filter_map(|inline| match inline {
            Inline::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(text, "a b c ");
}

#[test]
fn a_cell_outside_a_table_reads_as_a_block() {
    let blocks = read("<td>loose</td><p>next</p>");
    assert_eq!(blocks.len(), 2);
}
