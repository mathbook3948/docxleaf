use crate::body::tests::LINK_TYPE;
use crate::body::tests::NUMBERING;
use crate::body::tests::STYLES;
use crate::body::tests::chapter_heading;
use crate::body::tests::final_section;
use crate::body::tests::footer_reference;
use crate::body::tests::header_reference;
use crate::body::tests::running_text;
use crate::fixture::docx;
use crate::fixture::docx_with;
use crate::fixture::markdown;
use crate::fixture::markdown_with;
use crate::fixture::p;
use crate::fixture::read_docx;
use crate::model::Block;
use crate::model::SectionStart;
use crate::work::Work;

fn section_end(properties: &str) -> String {
    format!(r#"<w:p><w:pPr><w:sectPr>{properties}</w:sectPr></w:pPr></w:p>"#)
}

fn header_part(text: &str) -> String {
    p(text)
}

#[test]
fn a_section_ends_at_a_paragraph_with_section_properties() {
    let body = p("one") + &section_end("") + &p("two") + &final_section("");

    let document = read_docx(&docx(&body));

    assert_eq!(document.sections.len(), 2);
    assert_eq!(
        document
            .blocks
            .iter()
            .filter(|block| matches!(block, Block::SectionEnd))
            .count(),
        1
    );
}

#[test]
fn sections_inherit_each_kind_of_header_and_footer_from_the_section_before() {
    let first = header_reference("default", "header1")
        + &header_reference("first", "header2")
        + &footer_reference("default", "footer1");
    let second = header_reference("default", "header3");
    let body = p("a")
        + &section_end(&first)
        + &p("b")
        + &section_end(&second)
        + &p("c")
        + &final_section("");
    let parts = [
        ("header1", "H1"),
        ("header2", "H2"),
        ("header3", "H3"),
        ("footer1", "F1"),
    ];
    let parts: Vec<(&str, String)> = parts
        .iter()
        .map(|(name, text)| (*name, header_part(text)))
        .collect();
    let parts: Vec<(&str, &str)> = parts
        .iter()
        .map(|(name, xml)| (*name, xml.as_str()))
        .collect();

    let document = read_docx(&docx_with(&body, &parts));

    assert_eq!(document.sections.len(), 3);
    let texts: Vec<String> = (0..document.running.len())
        .map(|index| running_text(&document, index))
        .collect();
    assert_eq!(texts, ["H1", "H2", "F1", "H3"]);
    let by_section: Vec<_> = document
        .sections
        .iter()
        .map(|section| {
            (
                section.headers.default,
                section.headers.first,
                section.headers.even,
                section.footers.default,
            )
        })
        .collect();
    assert_eq!(
        by_section,
        [
            (Some(0), Some(1), None, Some(2)),
            (Some(3), Some(1), None, Some(2)),
            (Some(3), Some(1), None, Some(2)),
        ]
    );
}

#[test]
fn the_first_section_inherits_nothing() {
    let body = p("a")
        + &section_end("")
        + &p("b")
        + &final_section(&header_reference("default", "header1"));

    let document = read_docx(&docx_with(&body, &[("header1", &header_part("H"))]));

    assert_eq!(
        document.sections.first().and_then(|s| s.headers.default),
        None
    );
    assert_eq!(
        document.sections.get(1).and_then(|s| s.headers.default),
        Some(0)
    );
}

#[test]
fn a_missing_type_means_default() {
    let body = p("a") + &final_section(r#"<w:headerReference r:id="rId-header1"/>"#);

    let document = read_docx(&docx_with(&body, &[("header1", &header_part("H"))]));

    assert_eq!(
        document.sections.first().and_then(|s| s.headers.default),
        Some(0)
    );
}

#[test]
fn title_page_is_a_toggle_of_the_section() {
    let body = p("a")
        + &section_end("<w:titlePg/>")
        + &p("b")
        + &section_end(r#"<w:titlePg w:val="0"/>"#)
        + &p("c")
        + &final_section("");

    let document = read_docx(&docx(&body));

    let flags: Vec<bool> = document.sections.iter().map(|s| s.title_page).collect();
    assert_eq!(flags, [true, false, false]);
}

#[test]
fn even_and_odd_headers_come_from_the_settings_part() {
    let on = read_docx(&docx_with(
        &p("a"),
        &[("settings", "<w:evenAndOddHeaders/>")],
    ));
    let off = read_docx(&docx_with(
        &p("a"),
        &[("settings", r#"<w:evenAndOddHeaders w:val="false"/>"#)],
    ));
    let absent = read_docx(&docx(&p("a")));

    assert_eq!(
        [
            on.even_and_odd_headers,
            off.even_and_odd_headers,
            absent.even_and_odd_headers
        ],
        [true, false, false]
    );
}

#[test]
fn a_part_that_two_sections_share_is_read_once() {
    let references = header_reference("default", "header1");
    let body = p("a") + &section_end(&references) + &p("b") + &final_section(&references);

    let document = read_docx(&docx_with(&body, &[("header1", &header_part("Shared"))]));

    assert_eq!(document.running.len(), 1);
    assert_eq!(running_text(&document, 0), "Shared");
}

#[test]
fn a_reference_to_a_missing_part_is_ignored() {
    let body = p("a") + &final_section(&header_reference("default", "header1"));

    let document = read_docx(&docx(&body));

    assert!(document.running.is_empty());
}

#[test]
fn header_relationships_resolve_against_the_header_part() {
    let header =
        r#"<w:p><w:hyperlink r:id="rIdLink"><w:r><w:t>site</w:t></w:r></w:hyperlink></w:p>"#;
    let rels = r#"<Relationship Id="rIdLink" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink" Target="https://header.example" TargetMode="External"/>"#;
    let body = p("body") + &final_section(&header_reference("default", "header1"));

    let text = markdown_with(&body, &[("header1", header), ("header1-rels", rels)]);

    assert_eq!(
        text,
        "<!-- header -->\n\n[site](https://header.example)\n\n<!-- /header -->\n\nbody\n"
    );
}

#[test]
fn section_properties_inside_a_table_cell_end_no_section() {
    let cell = format!(
        "<w:tbl><w:tr><w:tc>{}</w:tc></w:tr></w:tbl>",
        section_end("")
    );

    let document = read_docx(&docx(&(cell + &final_section(""))));

    assert_eq!(document.sections.len(), 1);
    assert!(
        !document
            .blocks
            .iter()
            .any(|block| matches!(block, Block::SectionEnd))
    );
}

#[test]
fn a_large_header_on_many_tiny_pages_stays_linear() {
    let header = format!(
        "<w:p><w:r><w:t>{}</w:t></w:r></w:p>",
        "h".repeat(100 * 1024)
    );
    let page = r#"<w:p><w:r><w:br w:type="page"/><w:t>x</w:t></w:r></w:p>"#;
    let body = page.repeat(10_000) + &final_section(&header_reference("default", "header1"));
    let footer_reference = footer_reference("default", "footer1");
    let footer = header.clone();
    let body = body.replace("</w:sectPr>", &format!("{footer_reference}</w:sectPr>"));
    let xml_bytes = header.len() + footer.len() + body.len();

    let text = markdown_with(&body, &[("header1", &header), ("footer1", &footer)]);

    assert!(
        text.len() <= xml_bytes * 3,
        "{} > {}",
        text.len(),
        xml_bytes * 3
    );
    assert_eq!(text.matches("<!-- header -->").count(), 1);
    assert_eq!(text.matches("<!-- page ").count(), 10_000);
}

#[test]
fn relationship_lookups_stay_one_per_reference_however_many_relationships_there_are() {
    let many = 2000;
    let rels: String = (0..many)
        .map(|index| {
            format!(r#"<Relationship Id="rIdLink{index}" Type="{LINK_TYPE}" Target="https://x.y/{index}" TargetMode="External"/>"#)
        })
        .collect();
    let links: String = (0..many)
        .map(|index| {
            format!(r#"<w:hyperlink r:id="rIdLink{index}"><w:r><w:t>l</w:t></w:r></w:hyperlink>"#)
        })
        .collect();
    let references: String = std::iter::repeat_n(
        r#"<w:headerReference w:type="default" r:id="rId-header1"/>"#,
        many,
    )
    .collect();
    let body = format!("<w:p>{links}</w:p>") + &final_section(&references);
    let bytes = docx_with(&body, &[("rels", &rels), ("header1", &header_part("H"))]);

    let before = Work::RelationshipLookup.count();
    let document = read_docx(&bytes);
    let lookups = Work::RelationshipLookup.count() - before;

    assert_eq!(document.running.len(), 1);
    assert_eq!(lookups, many + 1);
}

#[test]
fn page_number_properties_are_read_with_and_without_format_and_start() {
    let body = p("a")
        + &section_end(r#"<w:pgNumType w:fmt="lowerRoman" w:start="3"/>"#)
        + &p("b")
        + &section_end(r#"<w:pgNumType w:start="1"/>"#)
        + &p("c")
        + &section_end(r#"<w:pgNumType w:fmt="upperLetter"/>"#)
        + &p("d")
        + &final_section("");

    let document = read_docx(&docx(&body));

    let numbering: Vec<(Option<&str>, Option<u32>)> = document
        .sections
        .iter()
        .map(|section| (section.number_format.as_deref(), section.number_start))
        .collect();
    assert_eq!(
        numbering,
        [
            (Some("lowerRoman"), Some(3)),
            (None, Some(1)),
            (Some("upperLetter"), None),
            (None, None),
        ]
    );
}

#[test]
fn page_numbering_is_not_inherited_between_sections() {
    let body = p("a")
        + &section_end(r#"<w:pgNumType w:fmt="upperRoman" w:start="5"/>"#)
        + &p("b")
        + &final_section("");

    let document = read_docx(&docx(&body));

    let second = document.sections.get(1).unwrap();
    assert_eq!(
        (second.number_format.as_deref(), second.number_start),
        (None, None)
    );
}

#[test]
fn a_rendered_page_break_after_a_manual_one_is_the_same_page() {
    let body = r#"<w:p><w:r><w:t>one</w:t><w:br w:type="page"/></w:r></w:p><w:p><w:r><w:lastRenderedPageBreak/><w:br w:type="page"/></w:r></w:p><w:p><w:r><w:lastRenderedPageBreak/><w:t>three</w:t></w:r></w:p>"#;

    assert_eq!(
        markdown(body),
        "<!-- page 1 -->\n\none\n\n<!-- page 3 -->\n\nthree\n"
    );
}

fn paged(text: &str) -> String {
    format!(
        r#"<w:p><w:r><w:t xml:space="preserve">{text} </w:t></w:r><w:fldSimple w:instr=" PAGE "><w:r><w:t>0</w:t></w:r></w:fldSimple></w:p>"#
    )
}

fn page_break() -> &'static str {
    r#"<w:p><w:r><w:br w:type="page"/></w:r></w:p>"#
}

#[test]
fn a_section_reads_its_start_from_its_own_type() {
    let body = p("a")
        + &section_end("")
        + &p("b")
        + &section_end(r#"<w:type w:val="continuous"/>"#)
        + &p("c")
        + &section_end(r#"<w:type w:val="oddPage"/>"#)
        + &p("d")
        + &final_section(r#"<w:type w:val="evenPage"/>"#);

    let document = read_docx(&docx(&body));

    let starts: Vec<SectionStart> = document
        .sections
        .iter()
        .map(|section| section.start)
        .collect();
    assert_eq!(
        starts,
        vec![
            SectionStart::NextPage,
            SectionStart::Continuous,
            SectionStart::OddPage,
            SectionStart::EvenPage
        ]
    );
}

#[test]
fn an_odd_page_section_break_skips_a_page_to_reach_an_odd_number() {
    let body = paged("a")
        + &section_end("")
        + &paged("b")
        + &final_section(r#"<w:type w:val="oddPage"/>"#);

    assert_eq!(
        markdown(&body),
        "<!-- page 1 -->\n\na 1\n\n<!-- page 3 -->\n\nb 3\n"
    );
}

#[test]
fn an_odd_page_section_break_after_an_even_page_adds_no_blank_page() {
    let body = paged("a")
        + page_break()
        + &paged("b")
        + &section_end("")
        + &paged("c")
        + &final_section(r#"<w:type w:val="oddPage"/>"#);

    assert_eq!(
        markdown(&body),
        "<!-- page 1 -->\n\na 1\n\n<!-- page 2 -->\n\nb 2\n\n<!-- page 3 -->\n\nc 3\n"
    );
}

#[test]
fn an_even_page_section_break_follows_the_page_after_the_last_odd_one() {
    let body = paged("a")
        + &section_end("")
        + &paged("b")
        + &section_end(r#"<w:type w:val="evenPage"/>"#)
        + &paged("c")
        + &final_section(r#"<w:type w:val="evenPage"/>"#);

    assert_eq!(
        markdown(&body),
        "<!-- page 1 -->\n\na 1\n\n<!-- page 2 -->\n\nb 2\n\n<!-- page 4 -->\n\nc 4\n"
    );
}

#[test]
fn a_page_number_restart_decides_the_parity_of_an_odd_page_break() {
    let kept = paged("a")
        + &section_end("")
        + &paged("b")
        + &final_section(r#"<w:type w:val="oddPage"/><w:pgNumType w:start="5"/>"#);
    let skipped = paged("a")
        + &section_end("")
        + &paged("b")
        + &final_section(r#"<w:type w:val="oddPage"/><w:pgNumType w:start="2"/>"#);

    assert_eq!(
        markdown(&kept),
        "<!-- page 1 -->\n\na 1\n\n<!-- page 2 -->\n\nb 5\n"
    );
    assert_eq!(
        markdown(&skipped),
        "<!-- page 1 -->\n\na 1\n\n<!-- page 3 -->\n\nb 2\n"
    );
}

fn counted(text: &str) -> String {
    format!(
        r#"<w:p><w:r><w:t xml:space="preserve">{text} </w:t></w:r><w:fldSimple w:instr=" PAGE "><w:r><w:t>0</w:t></w:r></w:fldSimple><w:r><w:t xml:space="preserve"> </w:t></w:r><w:fldSimple w:instr=" SECTIONPAGES "><w:r><w:t>0</w:t></w:r></w:fldSimple><w:r><w:t xml:space="preserve"> </w:t></w:r><w:fldSimple w:instr=" NUMPAGES "><w:r><w:t>0</w:t></w:r></w:fldSimple></w:p>"#
    )
}

#[test]
fn the_parity_blank_page_counts_in_the_previous_section() {
    let body = counted("a")
        + &section_end("")
        + &counted("b")
        + &final_section(r#"<w:type w:val="oddPage"/>"#);

    assert_eq!(
        markdown(&body),
        "<!-- page 1 -->\n\na 1 2 3\n\n<!-- page 3 -->\n\nb 3 1 3\n"
    );
}

#[test]
fn a_restart_applies_to_the_first_real_page_after_the_parity_blank_page() {
    let body = counted("a")
        + page_break()
        + &counted("b")
        + &section_end("")
        + &counted("c")
        + &final_section(r#"<w:type w:val="oddPage"/><w:pgNumType w:start="3"/>"#);
    let skipped = counted("a")
        + page_break()
        + &counted("b")
        + &section_end("")
        + &counted("c")
        + &final_section(r#"<w:type w:val="oddPage"/><w:pgNumType w:start="2"/>"#);

    assert_eq!(
        markdown(&body),
        "<!-- page 1 -->\n\na 1 2 3\n\n<!-- page 2 -->\n\nb 2 2 3\n\n<!-- page 3 -->\n\nc 3 1 3\n"
    );
    assert_eq!(
        markdown(&skipped),
        "<!-- page 1 -->\n\na 1 3 4\n\n<!-- page 2 -->\n\nb 2 3 4\n\n<!-- page 4 -->\n\nc 2 1 4\n"
    );
}

#[test]
fn a_continuous_section_adds_no_page_and_no_parity_page() {
    let body = paged("a")
        + &section_end("")
        + &paged("b")
        + &final_section(r#"<w:type w:val="continuous"/>"#);

    assert_eq!(markdown(&body), "a 1\n\nb 1\n");
}

#[test]
fn a_page_number_shows_the_chapter_of_the_latest_numbered_heading() {
    let body = chapter_heading("One")
        + &paged("a")
        + page_break()
        + &paged("b")
        + &chapter_heading("Two")
        + &paged("c")
        + page_break()
        + &paged("d")
        + &final_section(r#"<w:pgNumType w:chapStyle="1" w:chapSep="colon"/>"#);

    assert_eq!(
        markdown_with(&body, &[("styles", STYLES), ("numbering", NUMBERING)]),
        "<!-- page 1 -->\n\n# 1. One\n\na 1:1\n\n<!-- page 2 -->\n\nb 2:2\n\n# 2. Two\n\nc 2:2\n\n<!-- page 3 -->\n\nd 2:3\n"
    );
}

#[test]
fn a_chapter_separator_defaults_to_a_hyphen_and_has_four_other_forms() {
    let separators = [
        ("", "1-1"),
        ("hyphen", "1-1"),
        ("period", "1.1"),
        ("colon", "1:1"),
        ("emDash", "1\u{2014}1"),
        ("enDash", "1\u{2013}1"),
        ("other", "1-1"),
    ];
    for (name, expected) in separators {
        let attribute = if name.is_empty() {
            String::new()
        } else {
            format!(r#" w:chapSep="{name}""#)
        };
        let body = chapter_heading("One")
            + &paged("a")
            + &final_section(&format!(r#"<w:pgNumType w:chapStyle="1"{attribute}/>"#));

        assert_eq!(
            markdown_with(&body, &[("styles", STYLES), ("numbering", NUMBERING)]),
            format!("# 1. One\n\na {expected}\n")
        );
    }
}

#[test]
fn a_page_number_without_a_chapter_style_or_heading_shows_only_the_page() {
    let plain = chapter_heading("One") + &paged("a") + &final_section("");
    let before = paged("a") + &final_section(r#"<w:pgNumType w:chapStyle="1"/>"#);
    let past =
        chapter_heading("One") + &paged("a") + &final_section(r#"<w:pgNumType w:chapStyle="7"/>"#);
    let parts = [("styles", STYLES), ("numbering", NUMBERING)];

    assert_eq!(markdown_with(&plain, &parts), "# 1. One\n\na 1\n");
    assert_eq!(markdown_with(&before, &parts), "a 1\n");
    assert_eq!(markdown_with(&past, &parts), "# 1. One\n\na 1\n");
}

#[test]
fn a_chapter_label_is_cut_to_a_bounded_length() {
    let numbering = r#"<w:abstractNum w:abstractNumId="1"><w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="decimal"/><w:lvlText w:val="Chapter %1: LONGLONGLONGLONGLONGLONGLONGLONGLONGLONGLONGLONGLONGLONGLONGLONGLONGLONG."/></w:lvl></w:abstractNum><w:num w:numId="2"><w:abstractNumId w:val="1"/></w:num>"#;
    let body =
        chapter_heading("One") + &paged("a") + &final_section(r#"<w:pgNumType w:chapStyle="1"/>"#);

    let text = markdown_with(&body, &[("styles", STYLES), ("numbering", numbering)]);

    let shown = text.split("a ").nth(1).unwrap().trim_end();
    assert!(shown.chars().count() <= 64 + "-1".len());
}

#[test]
fn many_parity_sections_and_long_chapter_labels_keep_the_output_linear() {
    let label = "L".repeat(200_000);
    let numbering = format!(
        r#"<w:abstractNum w:abstractNumId="1"><w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="decimal"/><w:lvlText w:val="{label}%1"/></w:lvl></w:abstractNum><w:num w:numId="2"><w:abstractNumId w:val="1"/></w:num>"#
    );
    let sections = 3000;
    let mut body = chapter_heading("One");
    for _ in 0..sections {
        body += &paged("x");
        body += &section_end(r#"<w:type w:val="oddPage"/>"#);
    }
    body += &final_section(r#"<w:type w:val="oddPage"/><w:pgNumType w:chapStyle="1"/>"#);
    let input = body.len() + numbering.len();

    let text = markdown_with(&body, &[("styles", STYLES), ("numbering", &numbering)]);

    assert!(text.len() < input);
    assert!(text.len() < sections * 140);
    assert!(text.contains("<!-- page 5999 -->"));
    assert!(!text.contains(&"L".repeat(65)));
}
