use super::*;
use crate::fixture::docx;
use crate::fixture::docx_with;

fn read_docx(bytes: &[u8]) -> Document {
    crate::read(bytes).unwrap()
}

fn markdown(body: &str) -> String {
    read_docx(&docx(body)).to_markdown()
}

fn markdown_with(body: &str, parts: &[(&str, &str)]) -> String {
    read_docx(&docx_with(body, parts)).to_markdown()
}

fn p(text: &str) -> String {
    format!("<w:p><w:r><w:t>{text}</w:t></w:r></w:p>")
}

const STYLES: &str = r#"<w:style w:type="paragraph" w:styleId="Heading1"><w:name w:val="heading 1"/></w:style><w:style w:type="paragraph" w:styleId="Heading2"><w:name w:val="heading 2"/><w:basedOn w:val="Heading1"/></w:style><w:style w:type="paragraph" w:styleId="ListBullet"><w:name w:val="List Bullet"/><w:pPr><w:numPr><w:numId w:val="1"/></w:numPr></w:pPr></w:style><w:style w:type="character" w:styleId="Strong"><w:name w:val="Strong"/><w:rPr><w:b/></w:rPr></w:style>"#;

const NUMBERING: &str = r#"<w:abstractNum w:abstractNumId="0"><w:lvl w:ilvl="0"><w:numFmt w:val="bullet"/><w:lvlText w:val="•"/></w:lvl></w:abstractNum><w:abstractNum w:abstractNumId="1"><w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="decimal"/><w:lvlText w:val="%1."/></w:lvl><w:lvl w:ilvl="1"><w:start w:val="1"/><w:numFmt w:val="lowerLetter"/><w:lvlText w:val="(%2)"/></w:lvl></w:abstractNum><w:num w:numId="1"><w:abstractNumId w:val="0"/></w:num><w:num w:numId="2"><w:abstractNumId w:val="1"/></w:num>"#;

fn numbered(num_id: u32, level: u8, text: &str) -> String {
    format!(
        r#"<w:p><w:pPr><w:numPr><w:ilvl w:val="{level}"/><w:numId w:val="{num_id}"/></w:numPr></w:pPr><w:r><w:t>{text}</w:t></w:r></w:p>"#
    )
}

#[test]
fn reads_plain_paragraphs() {
    assert_eq!(markdown(&(p("one") + &p("two"))), "one\n\ntwo\n");
}

#[test]
fn headings_come_from_styles() {
    let body = r#"<w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>Top</w:t></w:r></w:p><w:p><w:pPr><w:pStyle w:val="Heading2"/></w:pPr><w:r><w:t>Next</w:t></w:r></w:p>"#;

    assert_eq!(
        markdown_with(body, &[("styles", STYLES)]),
        "# Top\n\n## Next\n"
    );
}

#[test]
fn a_direct_outline_level_makes_a_heading() {
    let body = r#"<w:p><w:pPr><w:outlineLvl w:val="2"/></w:pPr><w:r><w:t>Deep</w:t></w:r></w:p>"#;

    assert_eq!(markdown(body), "### Deep\n");
}

#[test]
fn lists_come_from_direct_and_style_numbering() {
    let body = [
        numbered(2, 0, "first"),
        numbered(2, 1, "sub"),
        numbered(2, 0, "second"),
        r#"<w:p><w:pPr><w:pStyle w:val="ListBullet"/></w:pPr><w:r><w:t>dot</w:t></w:r></w:p>"#
            .into(),
    ]
    .concat();

    assert_eq!(
        markdown_with(&body, &[("styles", STYLES), ("numbering", NUMBERING)]),
        "1. first\n   - (a) sub\n2. second\n- dot\n"
    );
}

#[test]
fn num_id_zero_removes_style_numbering() {
    let body = r#"<w:p><w:pPr><w:pStyle w:val="ListBullet"/><w:numPr><w:numId w:val="0"/></w:numPr></w:pPr><w:r><w:t>plain</w:t></w:r></w:p>"#;

    assert_eq!(
        markdown_with(body, &[("styles", STYLES), ("numbering", NUMBERING)]),
        "plain\n"
    );
}

#[test]
fn run_emphasis_comes_from_direct_properties_and_character_styles() {
    let body = r#"<w:p><w:r><w:rPr><w:i/></w:rPr><w:t>it</w:t></w:r><w:r><w:t xml:space="preserve"> and </w:t></w:r><w:r><w:rPr><w:rStyle w:val="Strong"/></w:rPr><w:t>bold</w:t></w:r><w:r><w:rPr><w:rStyle w:val="Strong"/><w:b w:val="0"/></w:rPr><w:t> off</w:t></w:r></w:p>"#;

    assert_eq!(
        markdown_with(body, &[("styles", STYLES)]),
        "*it* and **bold** off\n"
    );
}

#[test]
fn skips_deleted_hidden_and_field_code_text() {
    let body = r#"<w:p><w:del><w:r><w:delText>gone</w:delText></w:r></w:del><w:ins><w:r><w:t>kept</w:t></w:r></w:ins><w:r><w:rPr><w:vanish/></w:rPr><w:t>hidden</w:t></w:r><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText> PAGE </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>7</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r></w:p>"#;

    assert_eq!(markdown(body), "kept7\n");
}

#[test]
fn hyperlinks_resolve_through_relationships_anchors_and_fields() {
    let rels = r#"<Relationship Id="rIdLink" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink" Target="https://example.com/a" TargetMode="External"/>"#;
    let body = r#"<w:p><w:hyperlink r:id="rIdLink"><w:r><w:t>site</w:t></w:r></w:hyperlink><w:r><w:t xml:space="preserve"> </w:t></w:r><w:hyperlink w:anchor="intro"><w:r><w:t>back</w:t></w:r></w:hyperlink><w:r><w:t xml:space="preserve"> </w:t></w:r><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> HYPERLINK "https://example.org" \o "tip" </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>field</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r></w:p>"#;

    assert_eq!(
        markdown_with(body, &[("rels", rels)]),
        "[site](https://example.com/a) [back](#intro) [field](https://example.org)\n"
    );
}

#[test]
fn breaks_tabs_and_symbols() {
    let body = r#"<w:p><w:r><w:t>a</w:t><w:tab/><w:t>b</w:t><w:br/><w:t>c</w:t><w:noBreakHyphen/><w:sym w:font="Symbol" w:char="F0B7"/><w:sym w:char="2192"/></w:r></w:p>"#;

    assert_eq!(markdown(body), "a\tb\\\nc-\u{2192}\n");
}

#[test]
fn page_breaks_become_page_markers() {
    let body = [
        p("one"),
        r#"<w:p><w:r><w:t>two</w:t><w:br w:type="page"/><w:t>three</w:t></w:r></w:p>"#.into(),
        r#"<w:p><w:r><w:lastRenderedPageBreak/><w:t>four</w:t></w:r></w:p>"#.into(),
        r#"<w:p><w:pPr><w:pageBreakBefore/></w:pPr><w:r><w:t>five</w:t></w:r></w:p>"#.into(),
        r#"<w:p><w:pPr><w:sectPr><w:type w:val="continuous"/></w:sectPr></w:pPr><w:r><w:t>six</w:t></w:r></w:p>"#.into(),
        r#"<w:p><w:pPr><w:sectPr/></w:pPr><w:r><w:t>seven</w:t></w:r></w:p>"#.into(),
        p("eight"),
    ]
    .concat();

    assert_eq!(
        markdown(&body),
        "<!-- page 1 -->\n\none\n\ntwo\n\n<!-- page 2 -->\n\nthree\n\n<!-- page 3 -->\n\nfour\n\n<!-- page 4 -->\n\nfive\n\nsix\n\nseven\n\n<!-- page 5 -->\n\neight\n"
    );
}

#[test]
fn a_page_break_before_any_text_keeps_the_heading() {
    let body = r#"<w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:lastRenderedPageBreak/><w:t>Chapter</w:t></w:r></w:p>"#;
    let document = read_docx(&docx_with(&(p("intro") + body), &[("styles", STYLES)]));

    assert_eq!(
        document.to_markdown(),
        "<!-- page 1 -->\n\nintro\n\n<!-- page 2 -->\n\n# Chapter\n"
    );
}

#[test]
fn tables_keep_spans_and_vertical_merges() {
    let body = r#"<w:tbl><w:tr><w:tc><w:p><w:r><w:t>A</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>B</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>C</w:t></w:r></w:p></w:tc></w:tr><w:tr><w:tc><w:tcPr><w:gridSpan w:val="2"/><w:vMerge w:val="restart"/></w:tcPr><w:p><w:r><w:t>wide</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>x</w:t></w:r></w:p><w:p><w:r><w:t>y</w:t></w:r></w:p></w:tc></w:tr><w:tr><w:tc><w:tcPr><w:gridSpan w:val="2"/><w:vMerge/></w:tcPr><w:p/></w:tc><w:tc><w:p><w:r><w:t>z</w:t></w:r></w:p></w:tc></w:tr></w:tbl>"#;

    assert_eq!(
        markdown(body),
        "| A | B | C |\n| --- | --- | --- |\n| wide |  | x<br>y |\n| wide |  | z |\n"
    );
}

#[test]
fn footnotes_and_endnotes_are_numbered_by_first_reference() {
    let footnotes = r#"<w:footnote w:type="separator" w:id="-1"><w:p><w:r><w:separator/></w:r></w:p></w:footnote><w:footnote w:id="1"><w:p><w:r><w:footnoteRef/></w:r><w:r><w:t xml:space="preserve"> Foot.</w:t></w:r></w:p></w:footnote>"#;
    let endnotes = r#"<w:endnote w:id="1"><w:p><w:r><w:endnoteRef/></w:r><w:r><w:t>End.</w:t></w:r></w:p></w:endnote>"#;
    let body = r#"<w:p><w:r><w:t>a</w:t></w:r><w:r><w:endnoteReference w:id="1"/></w:r><w:r><w:t>b</w:t></w:r><w:r><w:footnoteReference w:id="1"/></w:r><w:r><w:footnoteReference w:id="1"/></w:r></w:p>"#;
    let document = read_docx(&docx_with(
        body,
        &[("footnotes", footnotes), ("endnotes", endnotes)],
    ));

    assert_eq!(document.notes.len(), 2);
    assert_eq!(document.notes[0].kind, NoteKind::Endnote);
    assert_eq!(
        document.to_markdown(),
        "a[^1]b[^2][^2]\n\n[^1]: End.\n[^2]: Foot.\n"
    );
}

#[test]
fn text_boxes_and_content_controls_are_read() {
    let body = r#"<w:sdt><w:sdtContent><w:p><w:r><w:t>in control</w:t></w:r><w:r><w:drawing><wp:anchor xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing"><w:txbxContent><w:p><w:r><w:t>boxed</w:t></w:r></w:p></w:txbxContent></wp:anchor></w:drawing></w:r></w:p></w:sdtContent></w:sdt>"#;

    assert_eq!(markdown(body), "in control\n\nboxed\n");
}

#[test]
fn math_reads_as_its_text() {
    let body = r#"<w:p><m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r><m:t>x=1</m:t></m:r></m:oMath></w:p>"#;

    assert_eq!(markdown(body), "x=1\n");
}

#[test]
fn a_document_without_a_body_is_a_missing_part() {
    let bytes = crate::fixture::zip(&[
        (
            "_rels/.rels",
            br#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="r" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#,
        ),
        (
            "word/document.xml",
            br#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"/>"#,
        ),
    ]);

    assert_eq!(
        crate::read(&bytes).unwrap_err().kind(),
        ErrorKind::MissingPart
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
    let error = crate::read(&docx(&body)).unwrap_err();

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

    assert!(crate::read(&docx(&body)).is_ok());
}

#[test]
fn list_depth_follows_indentation_when_single_level_lists_nest() {
    let numbering = r#"<w:abstractNum w:abstractNumId="0"><w:lvl w:ilvl="0"><w:numFmt w:val="bullet"/><w:lvlText w:val="o"/><w:pPr><w:ind w:left="360"/></w:pPr></w:lvl></w:abstractNum><w:abstractNum w:abstractNumId="1"><w:lvl w:ilvl="0"><w:numFmt w:val="bullet"/><w:lvlText w:val="o"/><w:pPr><w:ind w:left="720"/></w:pPr></w:lvl></w:abstractNum><w:num w:numId="1"><w:abstractNumId w:val="0"/></w:num><w:num w:numId="2"><w:abstractNumId w:val="1"/></w:num>"#;
    let body = [
        numbered(1, 0, "outer"),
        numbered(2, 0, "inner"),
        r#"<w:p><w:pPr><w:numPr><w:ilvl w:val="0"/><w:numId w:val="1"/></w:numPr><w:ind w:left="1080"/></w:pPr><w:r><w:t>direct</w:t></w:r></w:p>"#.into(),
        numbered(1, 0, "back"),
    ]
    .concat();

    assert_eq!(
        markdown_with(&body, &[("numbering", numbering)]),
        "- outer\n  - inner\n    - direct\n- back\n"
    );
}

#[test]
fn a_title_sits_above_heading_one() {
    let styles = format!(
        r#"{STYLES}<w:style w:type="paragraph" w:styleId="Title"><w:name w:val="Title"/></w:style>"#
    );
    let body = r#"<w:p><w:pPr><w:pStyle w:val="Title"/></w:pPr><w:r><w:t>Report</w:t></w:r></w:p><w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>Part</w:t></w:r></w:p>"#;

    assert_eq!(
        markdown_with(body, &[("styles", &styles)]),
        "# Report\n\n## Part\n"
    );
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
