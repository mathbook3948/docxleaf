use crate::body::tests::STYLES;
use crate::body::tests::final_section;
use crate::body::tests::footer_reference;
use crate::body::tests::paragraph_style_rpr;
use crate::body::tests::running_text;
use crate::body::tests::styled;
use crate::fields::page_field;
use crate::fixture::docx_with;
use crate::fixture::markdown;
use crate::fixture::markdown_with;
use crate::fixture::p;
use crate::fixture::read_docx;
use crate::model::Block;
use crate::model::Inline;
use crate::model::PageField;
use crate::model::PageFormat;
use crate::model::PageValue;
use crate::work::Work;

#[test]
fn hyperlinks_resolve_through_relationships_anchors_and_fields() {
    let rels = r#"<Relationship Id="rIdLink" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink" Target="https://example.com/a" TargetMode="External"/>"#;
    let body = r#"<w:p><w:hyperlink r:id="rIdLink"><w:r><w:t>site</w:t></w:r></w:hyperlink><w:r><w:t xml:space="preserve"> </w:t></w:r><w:hyperlink w:anchor="intro"><w:r><w:t>back</w:t></w:r></w:hyperlink><w:r><w:t xml:space="preserve"> </w:t></w:r><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> HYPERLINK "https://example.org" \o "tip" </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>field</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r></w:p><w:p><w:bookmarkStart w:id="0" w:name="intro"/><w:r><w:t>Intro</w:t></w:r><w:bookmarkEnd w:id="0"/></w:p>"#;

    assert_eq!(
        markdown_with(body, &[("rels", rels)]),
        "[site](https://example.com/a) [back](#intro) [field](https://example.org)\n\n<a id=\"intro\"></a>Intro\n"
    );
}

#[test]
fn page_fields_become_live_values_in_simple_and_complex_fields() {
    let footer = r#"<w:p><w:r><w:t xml:space="preserve">Page </w:t></w:r><w:fldSimple w:instr=" PAGE \* MERGEFORMAT "><w:r><w:t>9</w:t></w:r></w:fldSimple><w:r><w:t xml:space="preserve"> of </w:t></w:r><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText> numpages </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>88</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r></w:p>"#;
    let body = p("a") + &final_section(&footer_reference("default", "footer1"));

    let document = read_docx(&docx_with(&body, &[("footer1", footer)]));

    assert_eq!(running_text(&document, 0), "Page <PAGE> of <NUMPAGES>");
}

#[test]
fn a_complex_page_field_drops_its_cached_result() {
    let body = r#"<w:p><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText>PAGE</w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>cached</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r></w:p>"#;

    assert_eq!(markdown(body), "1\n");
}

#[test]
fn section_pages_is_recognized_in_simple_and_complex_fields() {
    let footer = r#"<w:p><w:fldSimple w:instr=" SECTIONPAGES "><w:r><w:t>9</w:t></w:r></w:fldSimple><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText> sectionpages \* roman </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>88</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r></w:p>"#;
    let body = p("a") + &final_section(&footer_reference("default", "footer1"));

    let document = read_docx(&docx_with(&body, &[("footer1", footer)]));

    let fields: Vec<PageField> = document
        .running
        .first()
        .into_iter()
        .flatten()
        .filter_map(|block| match block {
            Block::Paragraph(paragraph) => Some(&paragraph.inlines),
            _ => None,
        })
        .flatten()
        .filter_map(|inline| match inline {
            Inline::Page(field) => Some(*field),
            _ => None,
        })
        .collect();
    assert_eq!(
        fields,
        [
            PageField {
                value: PageValue::SectionPages,
                format: PageFormat::Decimal
            },
            PageField {
                value: PageValue::SectionPages,
                format: PageFormat::LowerRoman
            },
        ]
    );
}

#[test]
fn format_switches_are_parsed_and_other_switches_are_ignored() {
    let field = |instruction: &str| match page_field(instruction) {
        Some(Inline::Page(field)) => Some((field.value, field.format)),
        _ => None,
    };

    assert_eq!(
        [
            field(r"PAGE \* Arabic"),
            field(r"PAGE \* roman"),
            field(r"PAGE \* ROMAN"),
            field(r"PAGE \* Roman"),
            field(r"PAGE \* alphabetic"),
            field(r"PAGE \* ALPHABETIC"),
            field(r"PAGE \* Alphabetic"),
            field(r"PAGE \* MERGEFORMAT"),
            field(r"PAGE \# 0 \* CHARFORMAT"),
            field(r"NUMPAGES \* ROMAN"),
            field("PAGE"),
            field("PAGES"),
        ],
        [
            Some((PageValue::Page, PageFormat::Decimal)),
            Some((PageValue::Page, PageFormat::LowerRoman)),
            Some((PageValue::Page, PageFormat::UpperRoman)),
            Some((PageValue::Page, PageFormat::UpperRoman)),
            Some((PageValue::Page, PageFormat::LowerLetter)),
            Some((PageValue::Page, PageFormat::UpperLetter)),
            Some((PageValue::Page, PageFormat::UpperLetter)),
            Some((PageValue::Page, PageFormat::Section)),
            Some((PageValue::Page, PageFormat::Section)),
            Some((PageValue::Count, PageFormat::UpperRoman)),
            Some((PageValue::Page, PageFormat::Section)),
            None,
        ]
    );
}

#[test]
fn a_link_to_a_bookmark_lands_on_its_anchor() {
    let body = r#"<w:p><w:hyperlink w:anchor="_Toc1"><w:r><w:t>Target</w:t></w:r></w:hyperlink><w:r><w:t xml:space="preserve"> and </w:t></w:r><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> HYPERLINK \l "Note" </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>note</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r><w:r><w:t xml:space="preserve"> and </w:t></w:r><w:hyperlink w:anchor="missing"><w:r><w:t>nowhere</w:t></w:r></w:hyperlink></w:p><w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:bookmarkStart w:id="1" w:name="_Toc1"/><w:r><w:t>Target</w:t></w:r><w:bookmarkEnd w:id="1"/></w:p><w:p><w:bookmarkStart w:id="2" w:name="_GoBack"/><w:bookmarkStart w:id="3" w:name="Note"/><w:r><w:t>Body</w:t></w:r></w:p>"#;

    assert_eq!(
        markdown_with(body, &[("styles", STYLES)]),
        "[Target](#_Toc1) and [note](#Note) and nowhere\n\n# <a id=\"_Toc1\"></a>Target\n\n<a id=\"Note\"></a>Body\n"
    );
}

#[test]
fn bookmarks_around_tables_and_cross_references_link_up() {
    let body = r#"<w:p><w:r><w:t xml:space="preserve">See </w:t></w:r><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> REF _Ref200 \h </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>Table 1</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r><w:r><w:t xml:space="preserve"> and </w:t></w:r><w:hyperlink w:anchor="본문"><w:r><w:t>본문</w:t></w:r></w:hyperlink><w:r><w:t xml:space="preserve"> and </w:t></w:r><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> REF _Ref300 </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>plain</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r></w:p><w:bookmarkStart w:id="1" w:name="_Ref200"/><w:tbl><w:tr><w:tc><w:p><w:r><w:t>cell</w:t></w:r></w:p></w:tc></w:tr></w:tbl><w:bookmarkEnd w:id="1"/><w:p><w:bookmarkStart w:id="2" w:name="본문"/><w:r><w:t>Body</w:t></w:r></w:p>"#;

    assert_eq!(
        markdown(body),
        "See [Table 1](#_Ref200) and [본문](#본문) and plain\n\n<a id=\"_Ref200\"></a>\n\n| cell |\n| --- |\n\n<a id=\"본문\"></a>Body\n"
    );
}

#[test]
fn a_table_of_contents_entry_drops_its_page_number() {
    let body = r#"<w:p><w:hyperlink w:anchor="_Toc1"><w:r><w:t>Intro</w:t></w:r><w:r><w:tab/></w:r><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> PAGEREF _Toc1 \h </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>3</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r></w:hyperlink></w:p><w:p><w:hyperlink w:anchor="_Toc1"><w:r><w:t xml:space="preserve">Step	two</w:t></w:r></w:hyperlink></w:p><w:p><w:bookmarkStart w:id="1" w:name="_Toc1"/><w:r><w:t>Intro</w:t></w:r></w:p>"#;

    assert_eq!(
        markdown(body),
        "[Intro](#_Toc1)\n\n[Step\ttwo](#_Toc1)\n\n<a id=\"_Toc1\"></a>Intro\n"
    );
}

#[test]
fn a_table_of_contents_nests_its_entries_by_their_toc_level() {
    let styles: String = (1..=3)
        .map(|level| paragraph_style_rpr(&format!("TOC{level}"), &format!("toc {level}"), "", ""))
        .collect();
    let entry = |level: u8, before: &str, text: &str, after: &str| {
        format!(
            r#"<w:p><w:pPr><w:pStyle w:val="TOC{level}"/><w:ind w:left="567" w:hanging="567"/></w:pPr>{before}<w:r><w:t>{text}</w:t></w:r>{after}</w:p>"#
        )
    };
    let begin = r#"<w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> TOC \o "1-3" \h </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r>"#;
    let end = r#"<w:r><w:fldChar w:fldCharType="end"/></w:r>"#;
    let body = [
        entry(1, begin, "One", ""),
        entry(2, "", "Two", ""),
        entry(3, "", "Three", ""),
        entry(1, "", "Four", end),
        entry(2, "", "Styled like an entry", ""),
    ]
    .concat();

    assert_eq!(
        styled(&styles, &body),
        "- One\n  - Two\n    - Three\n- Four\n\nStyled like an entry\n"
    );
}

#[test]
fn a_table_of_figures_lists_its_entries_like_a_table_of_contents() {
    let styles = paragraph_style_rpr("TableofFigures", "table of figures", "", "");
    let entry = |before: &str, text: &str, after: &str| {
        format!(
            r#"<w:p><w:pPr><w:pStyle w:val="TableofFigures"/></w:pPr>{before}<w:r><w:t xml:space="preserve">{text}</w:t></w:r><w:r><w:tab/></w:r><w:r><w:t>4</w:t></w:r>{after}</w:p>"#
        )
    };
    let begin = r#"<w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> TOC \h \c "Figure" </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r>"#;
    let end = r#"<w:r><w:fldChar w:fldCharType="end"/></w:r>"#;
    let body = [
        entry(begin, "Figure 1 Layout", ""),
        entry("", "Figure 2 Flow", end),
    ]
    .concat();

    assert_eq!(
        styled(&styles, &body),
        "- Figure 1 Layout\n- Figure 2 Flow\n"
    );
}

#[test]
fn an_index_nests_its_entries_by_their_index_level() {
    let styles: String = (1..=2)
        .map(|level| {
            paragraph_style_rpr(&format!("Index{level}"), &format!("index {level}"), "", "")
        })
        .collect();
    let entry = |level: u8, before: &str, text: &str, after: &str| {
        format!(
            r#"<w:p><w:pPr><w:pStyle w:val="Index{level}"/></w:pPr>{before}<w:r><w:t xml:space="preserve">{text}</w:t></w:r>{after}</w:p>"#
        )
    };
    let begin = r#"<w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> INDEX \e "	" </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r>"#;
    let end = r#"<w:r><w:fldChar w:fldCharType="end"/></w:r>"#;
    let body = [
        entry(1, begin, "Banana\t2", ""),
        entry(2, "", "Green, 2", ""),
        entry(1, "", "Cherry, 1", end),
        entry(2, "", "Styled like an entry", ""),
    ]
    .concat();

    assert_eq!(
        styled(&styles, &body),
        "- Banana\t2\n  - Green, 2\n- Cherry, 1\n\nStyled like an entry\n"
    );
}

#[test]
fn a_table_of_contents_entry_links_its_title_and_drops_its_page_number() {
    let styles = paragraph_style_rpr("TOC1", "toc 1", "", "");
    let entry = |before: &str, title: &str, page: &str, after: &str| {
        format!(
            r#"<w:p><w:pPr><w:pStyle w:val="TOC1"/></w:pPr>{before}<w:r><w:t xml:space="preserve">{title}</w:t></w:r><w:r><w:tab/></w:r>{page}{after}</w:p>"#
        )
    };
    let begin = r#"<w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> TOC \o </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r>"#;
    let end = r#"<w:r><w:fldChar w:fldCharType="end"/></w:r>"#;
    let linked = r#"<w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> PAGEREF _Toc1 \h </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>4</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r>"#;
    let body = [
        entry(begin, "1\tScope", linked, ""),
        entry("", "Annex", "<w:r><w:t>12</w:t></w:r>", ""),
        entry("", "Notes", "<w:r><w:t>see below</w:t></w:r>", end),
        r#"<w:p><w:bookmarkStart w:id="1" w:name="_Toc1"/><w:r><w:t>Scope</w:t></w:r></w:p>"#
            .to_string(),
    ]
    .concat();

    assert_eq!(
        styled(&styles, &body),
        "- [1\tScope](#_Toc1)\n- Annex\n- Notes\tsee below\n\n<a id=\"_Toc1\"></a>Scope\n"
    );
}

#[test]
fn a_table_of_contents_entry_keeps_tail_anchors_and_moves_page_breaks_before_it() {
    let styles = paragraph_style_rpr("TOC1", "toc 1", "", "");
    let begin = r#"<w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> TOC \o </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r>"#;
    let body = [
        r#"<w:p><w:pPr><w:pStyle w:val="TOC1"/></w:pPr>"#,
        begin,
        r#"<w:r><w:t>Marked</w:t></w:r><w:r><w:tab/></w:r><w:bookmarkStart w:id="1" w:name="mark"/><w:r><w:t>3</w:t></w:r></w:p>"#,
        r#"<w:p><w:pPr><w:pStyle w:val="TOC1"/></w:pPr><w:r><w:t>Turned</w:t></w:r><w:r><w:tab/><w:lastRenderedPageBreak/><w:t>6</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r></w:p>"#,
        r#"<w:p><w:hyperlink w:anchor="mark"><w:r><w:t>back</w:t></w:r></w:hyperlink></w:p>"#,
    ]
    .concat();

    assert_eq!(
        styled(&styles, &body),
        "<!-- page 1 -->\n\n- Marked<a id=\"mark\"></a>\n\n<!-- page 2 -->\n\n- Turned\n\n[back](#mark)\n"
    );
}

#[test]
fn a_table_of_contents_begun_inside_an_insertion_or_control_lists_its_first_entry() {
    let styles: String = (1..=2)
        .map(|level| paragraph_style_rpr(&format!("TOC{level}"), &format!("toc {level}"), "", ""))
        .collect();
    let begin = r#"<w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> TOC \o </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>One</w:t></w:r>"#;
    let rest = r#"<w:p><w:pPr><w:pStyle w:val="TOC2"/></w:pPr><w:r><w:t>Two</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r></w:p>"#;
    for wrapper in [
        ("<w:ins w:id=\"1\" w:author=\"a\">", "</w:ins>"),
        ("<w:sdt><w:sdtContent>", "</w:sdtContent></w:sdt>"),
    ] {
        let body = format!(
            r#"<w:p><w:pPr><w:pStyle w:val="TOC1"/></w:pPr>{}{begin}{}</w:p>{rest}"#,
            wrapper.0, wrapper.1
        );
        assert_eq!(styled(&styles, &body), "- One\n  - Two\n", "{}", wrapper.0);
    }
}

#[test]
fn paragraphs_under_many_open_fields_cost_work_in_proportion() {
    let styles = paragraph_style_rpr("TOC1", "toc 1", "", "");
    let work_for = |count: usize| {
        let open = r#"<w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> QUOTE x </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r>"#;
        let mut body = format!("<w:p>{}</w:p>", open.repeat(count));
        for index in 0..count {
            body.push_str(&format!(
                r#"<w:p><w:pPr><w:pStyle w:val="TOC1"/></w:pPr><w:r><w:t>entry {index}</w:t></w:r></w:p>"#
            ));
        }
        let before = Work::Binding.count();
        let _ = styled(&styles, &body);
        Work::Binding.count() - before
    };
    let small = work_for(200);
    let large = work_for(800);
    assert!(large <= 5 * small + 100, "{small} {large}");
}

fn form_field(data: &str, instruction: &str, result: &str) -> String {
    format!(
        r#"<w:p><w:r><w:t xml:space="preserve">a </w:t></w:r><w:r><w:fldChar w:fldCharType="begin"><w:ffData>{data}</w:ffData></w:fldChar></w:r><w:r><w:instrText xml:space="preserve"> {instruction} </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r>{result}<w:r><w:fldChar w:fldCharType="end"/></w:r><w:r><w:t xml:space="preserve"> b</w:t></w:r></w:p>"#
    )
}

#[test]
fn a_legacy_check_box_shows_its_state_as_a_box() {
    let cases = [
        ("<w:checkBox/>", "\u{2610}"),
        (
            r#"<w:checkBox><w:default w:val="1"/></w:checkBox>"#,
            "\u{2612}",
        ),
        (r#"<w:checkBox><w:default/></w:checkBox>"#, "\u{2612}"),
        (
            r#"<w:checkBox><w:default w:val="1"/><w:checked w:val="0"/></w:checkBox>"#,
            "\u{2610}",
        ),
        (
            r#"<w:checkBox><w:default w:val="0"/><w:checked/></w:checkBox>"#,
            "\u{2612}",
        ),
        (
            r#"<w:checkBox><w:checked w:val="false"/></w:checkBox>"#,
            "\u{2610}",
        ),
    ];
    for (data, shown) in cases {
        assert_eq!(
            markdown(&form_field(data, "FORMCHECKBOX", "")),
            format!("a {shown} b\n"),
            "{data}"
        );
    }
}

#[test]
fn a_legacy_drop_down_shows_its_chosen_entry() {
    let entries = r#"<w:listEntry w:val="first"/><w:listEntry w:val="second"/>"#;
    let cases = [
        (format!("<w:ddList>{entries}</w:ddList>"), "a first b\n"),
        (
            format!(r#"<w:ddList><w:result w:val="1"/>{entries}</w:ddList>"#),
            "a second b\n",
        ),
        (
            format!(r#"<w:ddList><w:default w:val="1"/>{entries}</w:ddList>"#),
            "a second b\n",
        ),
        (
            format!(r#"<w:ddList><w:result w:val="0"/><w:default w:val="1"/>{entries}</w:ddList>"#),
            "a first b\n",
        ),
        (
            format!(r#"<w:ddList><w:result w:val="7"/>{entries}</w:ddList>"#),
            "a  b\n",
        ),
        ("<w:ddList/>".to_string(), "a  b\n"),
    ];
    for (data, shown) in cases {
        assert_eq!(
            markdown(&form_field(&data, "FORMDROPDOWN", "")),
            shown,
            "{data}"
        );
    }
}

#[test]
fn a_form_field_value_replaces_its_stored_result() {
    let data = r#"<w:ddList><w:result w:val="1"/><w:listEntry w:val="first"/><w:listEntry w:val="second"/></w:ddList>"#;
    let result = r#"<w:r><w:t>stale</w:t></w:r>"#;

    assert_eq!(
        markdown(&form_field(data, "FORMDROPDOWN", result)),
        "a second b\n"
    );
}

#[test]
fn a_text_form_field_keeps_its_result() {
    let data = r#"<w:textInput><w:default w:val="typed"/></w:textInput>"#;
    let result = r#"<w:r><w:t>typed</w:t></w:r>"#;

    assert_eq!(
        markdown(&form_field(data, "FORMTEXT", result)),
        "a typed b\n"
    );
}

#[test]
fn form_data_under_another_field_shows_that_fields_result() {
    let data = r#"<w:checkBox><w:default w:val="1"/></w:checkBox>"#;
    let result = r#"<w:r><w:t>shown</w:t></w:r>"#;

    assert_eq!(markdown(&form_field(data, "QUOTE", result)), "a shown b\n");
}
