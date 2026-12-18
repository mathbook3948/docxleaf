use crate::error::ErrorKind;
use crate::fixture::docx;
use crate::fixture::markdown;
use crate::fixture::p;
use crate::fixture::read_docx;
use crate::model::Block;
use crate::model::Table;

#[test]
fn tables_keep_spans_and_vertical_merges() {
    let body = r#"<w:tbl><w:tr><w:tc><w:p><w:r><w:t>A</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>B</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>C</w:t></w:r></w:p></w:tc></w:tr><w:tr><w:tc><w:tcPr><w:gridSpan w:val="2"/><w:vMerge w:val="restart"/></w:tcPr><w:p><w:r><w:t>wide</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>x</w:t></w:r></w:p><w:p><w:r><w:t>y</w:t></w:r></w:p></w:tc></w:tr><w:tr><w:tc><w:tcPr><w:gridSpan w:val="2"/><w:vMerge/></w:tcPr><w:p/></w:tc><w:tc><w:p><w:r><w:t>z</w:t></w:r></w:p></w:tc></w:tr></w:tbl>"#;

    assert_eq!(
        markdown(body),
        "| A | B | C |\n| --- | --- | --- |\n| wide |  | x<br>y |\n| wide |  | z |\n"
    );
}

#[test]
fn deeply_nested_tables_stop_at_the_depth_limit_without_overflowing() {
    let depth = 200;
    let body = format!(
        "{}{}",
        "<w:tbl><w:tr><w:tc>".repeat(depth),
        "</w:tc></w:tr></w:tbl>".repeat(depth)
    );
    let error = crate::fixture::read(&docx(&body)).unwrap_err();

    assert_eq!(error.kind(), ErrorKind::LimitExceeded);
}

#[test]
fn nested_tables_within_the_limit_read() {
    let depth = 60;
    let body = format!(
        "{}<w:p><w:r><w:t>core</w:t></w:r></w:p>{}",
        "<w:tbl><w:tr><w:tc>".repeat(depth),
        "</w:tc></w:tr></w:tbl>".repeat(depth)
    );

    assert!(crate::fixture::read(&docx(&body)).is_ok());
}

fn tc(properties: &str, text: &str) -> String {
    format!("<w:tc><w:tcPr>{properties}</w:tcPr>{}</w:tc>", p(text))
}

fn tr(cells: &[String]) -> String {
    format!("<w:tr>{}</w:tr>", cells.concat())
}

fn first_table(body: &str) -> Table {
    let document = read_docx(&docx(body));
    match document.blocks.first() {
        Some(Block::Table(table)) => table.clone(),
        other => panic!("not a table: {other:?}"),
    }
}

fn shape(table: &Table) -> Vec<Vec<(u32, u32)>> {
    table
        .rows
        .iter()
        .map(|row| {
            row.cells
                .iter()
                .map(|cell| (cell.columns, cell.rows))
                .collect()
        })
        .collect()
}

const RESTART: &str = r#"<w:vMerge w:val="restart"/>"#;

const CONTINUE: &str = "<w:vMerge/>";

#[test]
fn vertical_merge_over_three_rows_is_one_cell_with_three_rows() {
    let body = format!(
        "<w:tbl>{}{}{}</w:tbl>",
        tr(&[tc(RESTART, "North"), tc("", "a")]),
        tr(&[tc(CONTINUE, ""), tc("", "b")]),
        tr(&[tc(r#"<w:vMerge w:val="continue"/>"#, ""), tc("", "c")]),
    );
    let table = first_table(&body);
    assert_eq!(
        shape(&table),
        vec![vec![(1, 3), (1, 1)], vec![(1, 1)], vec![(1, 1)]]
    );
    assert_eq!(
        markdown(&body),
        "| North | a |\n| --- | --- |\n| North | b |\n| North | c |\n"
    );
}

#[test]
fn grid_span_and_vertical_merge_combine() {
    let two = r#"<w:gridSpan w:val="2"/>"#;
    let body = format!(
        "<w:tbl>{}{}</w:tbl>",
        tr(&[tc(&format!("{two}{RESTART}"), "wide"), tc("", "x")]),
        tr(&[tc(&format!("{two}{CONTINUE}"), ""), tc("", "y")]),
    );
    assert_eq!(
        shape(&first_table(&body)),
        vec![vec![(2, 2), (1, 1)], vec![(1, 1)]]
    );
    assert_eq!(
        markdown(&body),
        "| wide | x |\n| --- | --- |\n| wide | y |\n"
    );
}

#[test]
fn continuation_without_an_origin_stays_an_empty_cell() {
    let body = format!(
        "<w:tbl>{}{}</w:tbl>",
        tr(&[tc(CONTINUE, ""), tc("", "a")]),
        tr(&[tc(CONTINUE, ""), tc("", "b")]),
    );
    assert_eq!(
        shape(&first_table(&body)),
        vec![vec![(1, 2), (1, 1)], vec![(1, 1)]]
    );
}

#[test]
fn grid_before_shifts_the_merge_column() {
    let before = r#"<w:trPr><w:gridBefore w:val="1"/></w:trPr>"#;
    let body = format!(
        "<w:tbl>{}<w:tr>{before}{}</w:tr></w:tbl>",
        tr(&[tc("", "a"), tc(RESTART, "m")]),
        tc(CONTINUE, ""),
    );
    assert_eq!(
        shape(&first_table(&body)),
        vec![vec![(1, 1), (1, 2)], vec![(1, 1)]]
    );
    assert_eq!(markdown(&body), "| a | m |\n| --- | --- |\n|  | m |\n");
}

#[test]
fn merge_under_a_short_row_has_no_origin() {
    let body = format!(
        "<w:tbl>{}{}</w:tbl>",
        tr(&[tc("", "a")]),
        tr(&[tc("", "b"), tc(CONTINUE, "")]),
    );
    assert_eq!(
        shape(&first_table(&body)),
        vec![vec![(1, 1)], vec![(1, 1), (1, 1)]]
    );
}

#[test]
fn huge_grid_spans_neither_allocate_nor_loop() {
    let huge = r#"<w:gridSpan w:val="4000000000"/>"#;
    let mut rows = String::new();
    for _ in 0..50 {
        rows.push_str(&tr(&[
            tc(&format!("{huge}{CONTINUE}"), ""),
            tc(huge, "x"),
            tc(CONTINUE, ""),
        ]));
    }
    let table = first_table(&format!("<w:tbl>{rows}</w:tbl>"));
    assert_eq!(table.rows.len(), 50);
    assert_eq!(table.rows.first().map(|row| row.cells.len()), Some(3));
    assert_eq!(
        table
            .rows
            .first()
            .and_then(|row| row.cells.first())
            .map(|cell| cell.rows),
        Some(50)
    );
}

#[test]
fn merged_region_reads_as_repeated_values() {
    let body = format!(
        "<w:tbl>{}{}{}{}</w:tbl>",
        tr(&[tc("", "Region"), tc("", "Q1"), tc("", "Q2")]),
        tr(&[tc(RESTART, "North"), tc("", "1"), tc("", "2")]),
        tr(&[tc(CONTINUE, ""), tc(r#"<w:gridSpan w:val="2"/>"#, "3")]),
        tr(&[tc("", "South"), tc("", "4"), tc("", "5")]),
    );
    assert_eq!(
        markdown(&body),
        "| Region | Q1 | Q2 |\n| --- | --- | --- |\n| North | 1 | 2 |\n| North | 3 |\n| South | 4 | 5 |\n"
    );
}

fn span_cell(columns: usize, merge: &str, text: &str) -> String {
    format!(
        r#"<w:tc><w:tcPr><w:gridSpan w:val="{columns}"/>{merge}</w:tcPr><w:p><w:r><w:t>{text}</w:t></w:r></w:p></w:tc>"#
    )
}

fn table_of(rows: &[String]) -> String {
    let rows: String = rows
        .iter()
        .map(|row| format!("<w:tr>{row}</w:tr>"))
        .collect();
    format!("<w:tbl>{rows}</w:tbl>")
}

#[test]
fn table_output_stays_within_a_fixed_ratio_of_its_xml() {
    let label = "L".repeat(64);
    let wide_header: String = (0..1024).map(|_| span_cell(1, "", "h")).collect();
    let many = 2000;
    let shapes = [
        (
            "vertical merge",
            std::iter::once(span_cell(1024, r#"<w:vMerge w:val="restart"/>"#, &label))
                .chain(std::iter::repeat_n(
                    span_cell(1024, "<w:vMerge/>", ""),
                    many,
                ))
                .collect::<Vec<_>>(),
        ),
        ("column span", vec![span_cell(1024, "", &label); many]),
        (
            "padding",
            std::iter::once(span_cell(1024, "", ""))
                .chain(std::iter::repeat_n(span_cell(1, "", ""), many))
                .collect(),
        ),
        (
            "spans across a wide header",
            std::iter::once(wide_header.clone())
                .chain(std::iter::repeat_n(
                    format!("{}{}", span_cell(1023, "", ""), span_cell(1, "", "x")),
                    many,
                ))
                .collect(),
        ),
        (
            "labels merged under a wide header",
            std::iter::once(
                (0..1024)
                    .map(|_| span_cell(1, r#"<w:vMerge w:val="restart"/>"#, &label))
                    .collect(),
            )
            .chain(std::iter::repeat_n(
                std::iter::repeat_n(span_cell(1, "<w:vMerge/>", ""), 1024).collect(),
                20,
            ))
            .collect(),
        ),
    ];
    for (name, rows) in shapes {
        let body = table_of(&rows);
        let output = markdown(&body);
        assert!(
            output.len() <= body.len(),
            "{name}: {} bytes of XML gave {} bytes",
            body.len(),
            output.len()
        );
    }
}

#[test]
fn a_table_in_a_cell_with_merges_reads_as_inline_html() {
    let inner = r#"<w:tbl><w:tr><w:tc><w:tcPr><w:gridSpan w:val="2"/></w:tcPr><w:p><w:r><w:t>head</w:t></w:r></w:p></w:tc></w:tr><w:tr><w:tc><w:tcPr><w:vMerge w:val="restart"/></w:tcPr><w:p><w:r><w:t>a</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>b|c</w:t></w:r></w:p></w:tc></w:tr><w:tr><w:tc><w:tcPr><w:vMerge/></w:tcPr><w:p/></w:tc><w:tc><w:p><w:r><w:t>d</w:t></w:r></w:p><w:p><w:r><w:t>e</w:t></w:r></w:p></w:tc></w:tr></w:tbl><w:p/>"#;
    let body = format!(
        "<w:tbl><w:tr><w:tc><w:p><w:r><w:t>outer</w:t></w:r></w:p>{inner}</w:tc></w:tr></w:tbl>"
    );

    assert_eq!(
        markdown(&body),
        "| outer<br><table><tr><th colspan=\"2\">head</th></tr><tr><td rowspan=\"2\">a</td><td>b\\|c</td></tr><tr><td>d<br>e</td></tr></table> |\n| --- |\n"
    );
}
