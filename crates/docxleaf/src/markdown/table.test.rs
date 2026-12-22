use super::*;
use crate::fixture::cases;
use crate::markdown::tests::body;
use crate::markdown::tests::body_of;
use crate::markdown::tests::cell;
use crate::markdown::tests::heading;
use crate::markdown::tests::item;
use crate::markdown::tests::link;
use crate::markdown::tests::note;
use crate::markdown::tests::paragraph;
use crate::markdown::tests::plain;
use crate::markdown::tests::render;
use crate::markdown::tests::render_blocks;
use crate::markdown::tests::row;
use crate::markdown::tests::styled;
use crate::markdown::tests::table;
use crate::markdown::tests::text_cell;
use crate::model::Block;
use crate::model::Document;
use crate::model::Inline;
use crate::model::Role;
use crate::model::Row;
use crate::model::TextStyle;

fn spanning(text: &str, columns: u32, rows: u32) -> Cell {
    Cell {
        blocks: vec![body(text)],
        columns,
        rows,
    }
}

#[test]
fn a_merged_cell_renders_once_however_many_rows_it_covers() {
    let mut rows = vec![Row {
        cells: vec![spanning("North", 1, 2001), text_cell("a")],
    }];
    rows.extend((0..2000).map(|_| Row {
        cells: vec![text_cell("b")],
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

cases! {
    render_blocks;
    table_body_rows_end_at_their_last_cell:
        vec![Block::Table(table(vec![row(vec![text_cell("a"), text_cell("b"), text_cell("c")]), row(vec![text_cell("d")]), row(Vec::new())]))]
        => "| a | b | c |\n| --- | --- | --- |\n| d |\n|  |\n";
    a_column_span_shows_once_and_zero_counts_as_one:
        vec![Block::Table(table(vec![
            row(vec![cell(vec![body("wide")], 2), text_cell("x")]),
            row(vec![
                cell(vec![body("z")], 0),
                text_cell("y"),
                text_cell("w"),
            ]),
        ]))]
        => "| wide |  | x |\n| --- | --- | --- |\n| z | y | w |\n";
    table_without_rows_or_columns_renders_nothing:
        vec![body("a"), Block::Table(Table::default()), Block::Table(table(vec![row(Vec::new())])), body("b")]
        => "a\n\nb\n";
    huge_span_is_one_column:
        vec![Block::Table(table(vec![row(vec![cell(vec![body("a")], u32::MAX)])]))]
        => "| a |\n| --- |\n";
    table_cell_joins_paragraphs_and_breaks_and_renders_lists_as_html:
        vec![Block::Table(table(vec![row(vec![cell(vec![
            body("one"),
            body(" "),
            paragraph(
                Role::ListItem {
                    depth: 2,
                    marker: Marker::Bullet,
                },
                vec![plain("item")],
            ),
            item(0, Marker::Number(2), "second"),
            body_of(vec![plain("x"), Inline::LineBreak, plain("y")]),
            Block::PageBreak,
            heading(2, "head"),
        ], 1)])]))]
        => "| one<ul><li>item</li></ul><ol start=\"2\"><li>second</li></ol>x<br>y<br>head |\n| --- |\n";
    table_cell_does_not_escape_line_start_patterns: vec![Block::Table(table(vec![row(vec![text_cell("- a")])]))] => "| - a |\n| --- |\n";
    a_nested_table_renders_as_inline_html_in_its_cell:
        vec![Block::Table(table(vec![row(vec![
            cell(vec![body("top"), Block::Table(table(vec![
            row(vec![text_cell("a"), text_cell("b")]),
            row(vec![text_cell("c"), text_cell("d")]),
        ]))], 1),
            text_cell("side"),
        ])]))]
        => "| top<br><table><tr><th>a</th><th>b</th></tr><tr><td>c</td><td>d</td></tr></table> | side |\n| --- | --- |\n";
    row_span_repeats_in_every_covered_row:
        vec![Block::Table(table(vec![
            row(vec![text_cell("h1"), text_cell("h2")]),
            row(vec![spanning("North", 1, 3), text_cell("a")]),
            row(vec![text_cell("b")]),
            row(vec![text_cell("c")]),
        ]))]
        => "| h1 | h2 |\n| --- | --- |\n| North | a |\n| North | b |\n| North | c |\n";
    a_row_and_column_span_repeats_once_per_row:
        vec![Block::Table(table(vec![
            row(vec![spanning("big", 2, 2), text_cell("r")]),
            row(vec![text_cell("s")]),
            row(vec![text_cell("a"), text_cell("b"), text_cell("c")]),
        ]))]
        => "| big |  | r |\n| --- | --- | --- |\n| big |  | s |\n| a | b | c |\n";
    row_covered_from_above_is_filled_without_cells:
        vec![Block::Table(table(vec![row(vec![spanning("x", 1, 2), spanning("y", 1, 2)]), row(Vec::new()), row(vec![text_cell("z")])]))]
        => "| x | y |\n| --- | --- |\n| x | y |\n| z |\n";
    covered_slot_in_the_middle_pushes_cells_right:
        vec![Block::Table(table(vec![
            row(vec![text_cell("a"), spanning("m", 1, 2), text_cell("c")]),
            row(vec![text_cell("d"), text_cell("f")]),
        ]))]
        => "| a | m | c |\n| --- | --- | --- |\n| d | m | f |\n";
    columns_no_cell_starts_in_are_dropped:
        vec![Block::Table(table(vec![row(vec![spanning("w", 3, 1)]), row(vec![text_cell("a")])]))]
        => "| w |\n| --- |\n| a |\n";
    rows_span_beyond_the_table_is_harmless:
        vec![Block::Table(table(vec![row(vec![spanning("a", 1, u32::MAX)])]))]
        => "| a |\n| --- |\n";
    a_nested_table_keeps_its_merges_as_colspan_and_rowspan:
        vec![Block::Table(table(vec![row(vec![cell(
            vec![Block::Table(table(vec![
            row(vec![spanning("w", 2, 1)]),
            row(vec![spanning("t", 1, 2), text_cell("u")]),
            row(vec![text_cell("v")]),
        ]))],
            1,
        )])]))]
        => "| <table><tr><th colspan=\"2\">w</th></tr><tr><td rowspan=\"2\">t</td><td>u</td></tr><tr><td>v</td></tr></table> |\n| --- |\n";
    a_top_level_table_stays_a_github_table:
        vec![nested(vec![row(vec![text_cell("h")]), row(vec![text_cell("v")])])]
        => "| h |\n| --- |\n| v |\n";
    a_cell_with_a_list_is_not_repeated_as_a_label:
        vec![nested(vec![
            row(vec![Cell {
            blocks: vec![bullet(0, "x")],
            columns: 1,
            rows: 2,
        }, text_cell("a")]),
            row(vec![text_cell("b")]),
            row(vec![text_cell("c"), text_cell("d")]),
        ])]
        => "| <ul><li>x</li></ul> | a |\n| --- | --- |\n|  | b |\n| c | d |\n";
}

#[test]
fn columns_past_the_cap_fold_into_the_last() {
    let cells = (0..MAX_COLUMNS + 2)
        .map(|index| text_cell(&index.to_string()))
        .collect();
    let output = render_blocks(vec![Block::Table(table(vec![row(cells)]))]);
    let header = output.lines().next().unwrap_or_default();
    assert_eq!(header.matches(" | ").count(), MAX_COLUMNS - 1);
    assert!(header.ends_with(" | 63<br>64<br>65 |"));
}

#[test]
fn a_span_longer_than_a_label_shows_once() {
    let long = "x".repeat(MAX_LABEL_CHARS + 1);
    let label = "y".repeat(MAX_LABEL_CHARS);
    let blocks = vec![Block::Table(table(vec![
        row(vec![spanning(&long, 2, 2), spanning(&label, 1, 2)]),
        row(Vec::new()),
    ]))];
    assert_eq!(
        render_blocks(blocks),
        format!("| {long} | {label} |\n| --- | --- |\n|  | {label} |\n")
    );
}

#[test]
fn a_span_with_several_lines_or_a_table_shows_once() {
    let lines = Cell {
        blocks: vec![body("a"), body("b")],
        columns: 2,
        rows: 1,
    };
    let nested = Cell {
        blocks: vec![Block::Table(table(vec![row(vec![text_cell("t")])]))],
        columns: 1,
        rows: 2,
    };
    let blocks = vec![Block::Table(table(vec![
        row(vec![lines, nested]),
        row(vec![text_cell("c"), text_cell("d")]),
    ]))];
    assert_eq!(
        render_blocks(blocks),
        "| a<br>b |  | <table><tr><th>t</th></tr></table> |\n| --- | --- | --- |\n| c | d |\n"
    );
}

#[test]
fn a_long_span_over_the_whole_grid_stays_linear() {
    let text = "z".repeat(1000);
    let mut rows = vec![row(vec![spanning(&text, u32::MAX, u32::MAX)])];
    rows.extend((0..1000).map(|_| row(Vec::new())));
    let output = render_blocks(vec![Block::Table(table(rows))]);
    assert_eq!(output.matches(&text).count(), 1);
    assert!(output.len() < 4 * MAX_COLUMNS * 1002);
}

fn nested(rows: Vec<Row>) -> Block {
    Block::Table(table(rows))
}

fn in_a_cell(blocks: Vec<Block>) -> String {
    render_blocks(vec![Block::Table(table(vec![row(vec![cell(blocks, 1)])]))])
}

cases! {
    in_a_cell;
    nested_cells_join_paragraphs_with_br_and_escape_html_and_pipes:
        vec![nested(vec![row(vec![cell(vec![body("a|b"), body("<i> & c")], 1)])])]
        => "| <table><tr><th>a\\|b<br>\\<i\\> & c</th></tr></table> |\n| --- |\n";
    a_table_nested_two_levels_deep_recurses_the_same_way:
        vec![nested(vec![row(vec![text_cell("m"), cell(vec![nested(vec![row(vec![text_cell("deep")])])], 1)])])]
        => "| <table><tr><th>m</th><th><table><tr><th>deep</th></tr></table></th></tr></table> |\n| --- |\n";
    a_nested_rowspan_past_the_last_row_is_cut_to_the_table:
        vec![nested(vec![row(vec![spanning("t", 1, u32::MAX)])])]
        => "| <table><tr><th>t</th></tr></table> |\n| --- |\n";
    a_nested_table_with_no_text_renders_nothing:
        vec![body("x"), nested(vec![row(vec![text_cell(""), text_cell("")])])]
        => "| x |\n| --- |\n";
    a_cell_list_is_inline_html_between_paragraphs_without_br:
        vec![body("Intro"), bullet(0, "one"), bullet(0, "two"), body("Outro"), body("End")]
        => "| Intro<ul><li>one</li><li>two</li></ul>Outro<br>End |\n| --- |\n";
    a_cell_list_nests_numbered_levels_and_keeps_their_start:
        vec![item(0, Marker::Number(3), "three"), item(1, Marker::Bullet, "sub"), item(0, Marker::Number(4), "four")]
        => "| <ol start=\"3\"><li>three<ul><li>sub</li></ul></li><li>four</li></ol> |\n| --- |\n";
    a_cell_list_item_keeps_a_computed_label_as_text:
        vec![
            item(0, Marker::Label("(a)".to_string()), "first"),
            item(0, Marker::Label("iv.".to_string()), "second"),
            item(0, Marker::Label("1.2.".to_string()), "a|b"),
        ]
        => "| <ul><li>(a) first</li><li>iv. second</li><li>1.2. a\\|b</li></ul> |\n| --- |\n";
    a_nested_table_cell_renders_its_lists_as_html:
        vec![nested(vec![row(vec![cell(vec![bullet(0, "x"), bullet(0, "y")], 1)])])]
        => "| <table><tr><th><ul><li>x</li><li>y</li></ul></th></tr></table> |\n| --- |\n";
}

#[test]
fn nested_cells_keep_their_inline_markup() {
    let bold = TextStyle {
        bold: true,
        ..TextStyle::default()
    };
    let inner = cell(
        vec![body_of(vec![
            styled("x", bold),
            Inline::LineBreak,
            plain("y"),
        ])],
        1,
    );

    assert_eq!(
        in_a_cell(vec![nested(vec![row(vec![inner])])]),
        "| <table><tr><th>**x**<br>y</th></tr></table> |\n| --- |\n"
    );
}

#[test]
fn a_nested_table_in_a_note_is_inline_html() {
    let document = Document {
        blocks: vec![body_of(vec![plain("x"), Inline::NoteRef(0)])],
        notes: vec![note(vec![Block::Table(table(vec![row(vec![cell(
            vec![nested(vec![row(vec![text_cell("n")])])],
            1,
        )])]))])],
        ..Document::default()
    };

    assert!(render(&document).contains("<table><tr><th>n</th></tr></table>"));
}

#[test]
fn nested_tables_render_each_cell_once() {
    let width = 2000;
    let cells: Vec<Cell> = (0..width).map(|_| text_cell("c")).collect();
    let inner = nested(vec![row(cells)]);
    let text = in_a_cell(vec![inner]);

    assert_eq!(text.matches("<th>c</th>").count(), width);
    assert!(text.len() < width * "<th>c</th>".len() + 100);
}

fn bullet(depth: u8, text: &str) -> Block {
    item(depth, Marker::Bullet, text)
}

#[test]
fn a_cell_list_item_keeps_inline_markup_and_escapes_html() {
    let bold = TextStyle {
        bold: true,
        ..TextStyle::default()
    };
    let text = in_a_cell(vec![paragraph(
        Role::ListItem {
            depth: 0,
            marker: Marker::Bullet,
        },
        vec![
            styled("b", bold),
            plain(" <i> "),
            link("http://x.test/", vec![plain("l")]),
        ],
    )]);

    assert_eq!(
        text,
        "| <ul><li>**b** \\<i\\> [l](http://x.test/)</li></ul> |\n| --- |\n"
    );
}

#[test]
fn a_cell_with_very_many_list_items_and_levels_renders_linearly() {
    let count = 20_000usize;
    let flat: Vec<Block> = (0..count).map(|_| bullet(0, "x")).collect();
    let flat_text = in_a_cell(flat);
    assert_eq!(flat_text.matches("<li>x</li>").count(), count);
    assert!(flat_text.len() < count * "<li>x</li>".len() + 100);

    let deep: Vec<Block> = (0..count)
        .map(|index| bullet(u8::try_from(index % 256).unwrap_or(0), "x"))
        .collect();
    let deep_text = in_a_cell(deep);
    assert_eq!(deep_text.matches("<li>").count(), count);
    assert!(deep_text.len() < count * "<ul><li>x</li></ul></li>".len() + 100);
}
