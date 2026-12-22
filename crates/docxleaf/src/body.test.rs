use super::*;
use crate::error::ErrorKind;
use crate::fixture::cases;
use crate::fixture::docx_with;
use crate::fixture::markdown;
use crate::fixture::markdown_with;
use crate::fixture::p;
use crate::fixture::read_docx;
use crate::model::PageField;
use crate::model::PageValue;

pub(super) const STYLES: &str = r#"<w:style w:type="paragraph" w:styleId="Heading1"><w:name w:val="heading 1"/></w:style><w:style w:type="paragraph" w:styleId="Heading2"><w:name w:val="heading 2"/><w:basedOn w:val="Heading1"/></w:style><w:style w:type="paragraph" w:styleId="ListBullet"><w:name w:val="List Bullet"/><w:pPr><w:numPr><w:numId w:val="1"/></w:numPr></w:pPr></w:style><w:style w:type="character" w:styleId="Strong"><w:name w:val="Strong"/><w:rPr><w:b/></w:rPr></w:style>"#;

pub(super) const NUMBERING: &str = r#"<w:abstractNum w:abstractNumId="0"><w:lvl w:ilvl="0"><w:numFmt w:val="bullet"/><w:lvlText w:val="•"/></w:lvl></w:abstractNum><w:abstractNum w:abstractNumId="1"><w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="decimal"/><w:lvlText w:val="%1."/></w:lvl><w:lvl w:ilvl="1"><w:start w:val="1"/><w:numFmt w:val="lowerLetter"/><w:lvlText w:val="(%2)"/></w:lvl></w:abstractNum><w:num w:numId="1"><w:abstractNumId w:val="0"/></w:num><w:num w:numId="2"><w:abstractNumId w:val="1"/></w:num>"#;

pub(super) fn paragraph_style_rpr(
    id: &str,
    name: &str,
    based_on: &str,
    properties: &str,
) -> String {
    format!(
        r#"<w:style w:type="paragraph" w:styleId="{id}"><w:name w:val="{name}"/>{based_on}<w:rPr>{properties}</w:rPr></w:style>"#
    )
}

pub(super) fn styled(styles: &str, body: &str) -> String {
    markdown_with(body, &[("styles", styles)])
}

pub(super) const LINK_TYPE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink";

pub(super) const IMAGE_TYPE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";

pub(super) const DRAWING_NS: &str = r#"xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main""#;

pub(super) fn drawing(kind: &str, properties: &str, inner: &str) -> String {
    format!(
        r#"<w:drawing {DRAWING_NS}><wp:{kind}><wp:docPr id="1" name="x"{properties}/>{inner}</wp:{kind}></w:drawing>"#
    )
}

pub(super) fn blip(attribute: &str) -> String {
    format!(r#"<a:graphic><a:graphicData><a:blip {attribute}/></a:graphicData></a:graphic>"#)
}

pub(super) fn run_of(content: &str) -> String {
    format!("<w:p><w:r>{content}</w:r></w:p>")
}

pub(super) fn final_section(properties: &str) -> String {
    format!("<w:sectPr>{properties}</w:sectPr>")
}

pub(super) fn header_reference(kind: &str, short: &str) -> String {
    format!(r#"<w:headerReference w:type="{kind}" r:id="rId-{short}"/>"#)
}

pub(super) fn footer_reference(kind: &str, short: &str) -> String {
    format!(r#"<w:footerReference w:type="{kind}" r:id="rId-{short}"/>"#)
}

pub(super) fn running_text(document: &Document, index: usize) -> String {
    document
        .running
        .get(index)
        .map(|blocks| {
            blocks
                .iter()
                .filter_map(|block| match block {
                    Block::Paragraph(paragraph) => Some(
                        paragraph
                            .inlines
                            .iter()
                            .map(|inline| match inline {
                                Inline::Text { text, .. } => text.clone(),
                                Inline::Page(PageField {
                                    value: PageValue::Page,
                                    ..
                                }) => "<PAGE>".to_string(),
                                Inline::Page(PageField {
                                    value: PageValue::Count,
                                    ..
                                }) => "<NUMPAGES>".to_string(),
                                _ => String::new(),
                            })
                            .collect::<String>(),
                    ),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join("|")
        })
        .unwrap_or_default()
}

pub(super) fn chapter_heading(text: &str) -> String {
    format!(
        r#"<w:p><w:pPr><w:pStyle w:val="Heading1"/><w:numPr><w:ilvl w:val="0"/><w:numId w:val="2"/></w:numPr></w:pPr><w:r><w:t>{text}</w:t></w:r></w:p>"#
    )
}

fn numbered(num_id: u32, level: u8, text: &str) -> String {
    format!(
        r#"<w:p><w:pPr><w:numPr><w:ilvl w:val="{level}"/><w:numId w:val="{num_id}"/></w:numPr></w:pPr><w:r><w:t>{text}</w:t></w:r></w:p>"#
    )
}

cases! {
    markdown;
    reads_plain_paragraphs: &(p("one") + &p("two")) => "one\n\ntwo\n";
    a_direct_outline_level_makes_a_heading:
        r#"<w:p><w:pPr><w:outlineLvl w:val="2"/></w:pPr><w:r><w:t>Deep</w:t></w:r></w:p>"#
        => "### Deep\n";
    skips_deleted_hidden_and_field_code_text:
        r#"<w:p><w:del><w:r><w:delText>gone</w:delText></w:r></w:del><w:ins><w:r><w:t>kept</w:t></w:r></w:ins><w:r><w:rPr><w:vanish/></w:rPr><w:t>hidden</w:t></w:r><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText> AUTHOR </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>7</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r></w:p>"#
        => "kept7\n";
    breaks_tabs_and_symbols:
        r#"<w:p><w:r><w:t>a</w:t><w:tab/><w:t>b</w:t><w:br/><w:t>c</w:t><w:noBreakHyphen/><w:sym w:font="Symbol" w:char="F0B7"/><w:sym w:char="2192"/></w:r></w:p>"#
        => "a\tb\\\nc-\u{2022}\u{2192}\n";
    page_breaks_become_page_markers:
        &([
            p("one"),
            r#"<w:p><w:r><w:t>two</w:t><w:br w:type="page"/><w:t>three</w:t></w:r></w:p>"#.into(),
            r#"<w:p><w:r><w:lastRenderedPageBreak/><w:t>four</w:t></w:r></w:p>"#.into(),
            r#"<w:p><w:pPr><w:pageBreakBefore/></w:pPr><w:r><w:t>five</w:t></w:r></w:p>"#.into(),
            r#"<w:p><w:pPr><w:sectPr/></w:pPr><w:r><w:t>six</w:t></w:r></w:p>"#.into(),
            r#"<w:p><w:pPr><w:sectPr><w:type w:val="continuous"/></w:sectPr></w:pPr><w:r><w:t>seven</w:t></w:r></w:p>"#.into(),
            p("eight"),
        ]
        .concat())
        => "<!-- page 1 -->\n\none\n\ntwo\n\n<!-- page 2 -->\n\nthree\n\n<!-- page 3 -->\n\nfour\n\n<!-- page 4 -->\n\nfive\n\nsix\n\nseven\n\n<!-- page 5 -->\n\neight\n";
    text_boxes_and_content_controls_are_read:
        r#"<w:sdt><w:sdtContent><w:p><w:r><w:t>in control</w:t></w:r><w:r><w:drawing><wp:anchor xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing"><w:txbxContent><w:p><w:r><w:t>boxed</w:t></w:r></w:p></w:txbxContent></wp:anchor></w:drawing></w:r></w:p></w:sdtContent></w:sdt>"#
        => "in control\n\nboxed\n";
    a_symbol_for_a_control_character_shows_nothing:
        r#"<w:p><w:r><w:t>a</w:t><w:sym w:char="000E"/><w:sym w:char="0013"/><w:sym w:char="001F"/><w:sym w:char="0009"/><w:t>b</w:t></w:r></w:p>"#
        => "a\tb\n";
    superscript_and_subscript_wrap_the_text:
        &format!(
            "<w:p>{}{}{}{}</w:p>",
            run("", "H"),
            run(r#"<w:vertAlign w:val="subscript"/>"#, "2"),
            run("", "O x"),
            run(r#"<w:vertAlign w:val="superscript"/>"#, "2"),
        )
        => "H<sub>2</sub>O x<sup>2</sup>\n";
    superscript_nests_inside_bold_italic_and_strike:
        &format!("<w:p>{}</w:p>", run(r#"<w:b/><w:i/><w:strike/><w:vertAlign w:val="superscript"/>"#, "n"))
        => "~~<strong><em><sup>n</sup></em></strong>~~\n";
    caps_inside_a_link_are_upper_case:
        &format!(
            r##"<w:p><w:bookmarkStart w:id="0" w:name="here"/><w:hyperlink w:anchor="here">{}</w:hyperlink></w:p>"##,
            run("<w:caps/>", "see here")
        )
        => "<a id=\"here\"></a>[SEE HERE](#here)\n";
    dollar_signs_are_escaped_in_text: &p("$5 and $6") => "\\$5 and \\$6\n";
    inline_math_is_dollar_delimited_latex:
        &format!(
            r#"<w:p><w:r><w:t>Let </w:t></w:r><m:oMath {MATH_NS}><m:sSup><m:e>{}</m:e><m:sup>{}</m:sup></m:sSup></m:oMath><w:r><w:t> be</w:t></w:r></w:p>"#,
            math_run("x"),
            math_run("2"),
        )
        => "Let $x^{2}$ be\n";
    display_math_in_a_paragraph_splits_the_text_around_it:
        &format!(
            r#"<w:p><w:r><w:t>before</w:t></w:r><m:oMathPara {MATH_NS}><m:oMath>{}</m:oMath></m:oMathPara><w:r><w:t>after</w:t></w:r></w:p>"#,
            math_run("a=b"),
        )
        => "before\n\n$$\na=b\n$$\n\nafter\n";
    a_paragraph_of_only_display_math_is_just_the_block:
        &format!(r#"<w:p><m:oMathPara {MATH_NS}><m:oMath>{}</m:oMath><m:oMath>{}</m:oMath></m:oMathPara></w:p>"#, math_run("a"), math_run("b"))
        => "$$\na \\\\ b\n$$\n";
    display_math_directly_in_the_body_is_kept:
        &format!(r#"<m:oMathPara {MATH_NS}><m:oMath>{}</m:oMath></m:oMathPara>{}"#, math_run("E=mc"), p("after"))
        => "$$\nE=mc\n$$\n\nafter\n";
    a_symbol_in_a_symbol_font_shows_its_unicode_glyph:
        r#"<w:p><w:r><w:sym w:font="Wingdings" w:char="F0FE"/><w:sym w:font="Symbol" w:char="F061"/><w:sym w:font="wingdings" w:char="F0A8"/><w:sym w:font="Symbol" w:char="F060"/><w:sym w:font="Arial" w:char="F061"/></w:r></w:p>"#
        => "\u{2611}\u{3b1}\u{2610}\n";
    ruby_base_reads_symbols_and_tabs_like_any_run:
        r#"<w:p><w:r><w:ruby><w:rt><w:r><w:t>r</w:t></w:r></w:rt><w:rubyBase><w:r><w:rPr><w:rFonts w:ascii="Wingdings"/></w:rPr><w:t>&#xF0FC;</w:t></w:r><w:r><w:sym w:font="Symbol" w:char="F061"/><w:tab/><w:t>&#xE000;b</w:t></w:r></w:rubyBase></w:ruby></w:r></w:p>"#
        => "<ruby>\u{2713}\u{3b1}\tb<rt>r</rt></ruby>\n";
    run_content_outside_a_run_is_read_as_if_in_one:
        r#"<w:p><w:hyperlink w:anchor="top"><w:r><w:t>before</w:t></w:r><w:br/><w:r><w:t>after</w:t></w:r></w:hyperlink><w:tab/><w:t>loose</w:t></w:p>"#
        => "before\\\nafter\tloose\n";
}

cases! {
    markdown_with;
    headings_come_from_styles:
        r#"<w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>Top</w:t></w:r></w:p><w:p><w:pPr><w:pStyle w:val="Heading2"/></w:pPr><w:r><w:t>Next</w:t></w:r></w:p>"#, &[("styles", STYLES)]
        => "# Top\n\n## Next\n";
    lists_come_from_direct_and_style_numbering:
        &([
            numbered(2, 0, "first"),
            numbered(2, 1, "sub"),
            numbered(2, 0, "second"),
            r#"<w:p><w:pPr><w:pStyle w:val="ListBullet"/></w:pPr><w:r><w:t>dot</w:t></w:r></w:p>"#
                .into(),
        ]
        .concat()), &[("styles", STYLES), ("numbering", NUMBERING)]
        => "1. first\n   - (a) sub\n2. second\n- dot\n";
    num_id_zero_removes_style_numbering:
        r#"<w:p><w:pPr><w:pStyle w:val="ListBullet"/><w:numPr><w:numId w:val="0"/></w:numPr></w:pPr><w:r><w:t>plain</w:t></w:r></w:p>"#, &[("styles", STYLES), ("numbering", NUMBERING)]
        => "plain\n";
    run_emphasis_comes_from_direct_properties_and_character_styles:
        r#"<w:p><w:r><w:rPr><w:i/></w:rPr><w:t>it</w:t></w:r><w:r><w:t xml:space="preserve"> and </w:t></w:r><w:r><w:rPr><w:rStyle w:val="Strong"/></w:rPr><w:t>bold</w:t></w:r><w:r><w:rPr><w:rStyle w:val="Strong"/><w:b w:val="0"/></w:rPr><w:t> off</w:t></w:r></w:p>"#, &[("styles", STYLES)]
        => "*it* and **bold** off\n";
    list_depth_follows_indentation_when_single_level_lists_nest:
        &([
            numbered(1, 0, "outer"),
            numbered(2, 0, "inner"),
            r#"<w:p><w:pPr><w:numPr><w:ilvl w:val="0"/><w:numId w:val="1"/></w:numPr><w:ind w:left="1080"/></w:pPr><w:r><w:t>direct</w:t></w:r></w:p>"#.into(),
            numbered(1, 0, "back"),
        ]
        .concat()), &[("numbering", r#"<w:abstractNum w:abstractNumId="0"><w:lvl w:ilvl="0"><w:numFmt w:val="bullet"/><w:lvlText w:val="o"/><w:pPr><w:ind w:left="360"/></w:pPr></w:lvl></w:abstractNum><w:abstractNum w:abstractNumId="1"><w:lvl w:ilvl="0"><w:numFmt w:val="bullet"/><w:lvlText w:val="o"/><w:pPr><w:ind w:left="720"/></w:pPr></w:lvl></w:abstractNum><w:num w:numId="1"><w:abstractNumId w:val="0"/></w:num><w:num w:numId="2"><w:abstractNumId w:val="1"/></w:num>"#)]
        => "- outer\n  - inner\n    - direct\n- back\n";
    a_title_sits_above_heading_one:
        r#"<w:p><w:pPr><w:pStyle w:val="Title"/></w:pPr><w:r><w:t>Report</w:t></w:r></w:p><w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>Part</w:t></w:r></w:p>"#, &[("styles", &format!(
            r#"{STYLES}<w:style w:type="paragraph" w:styleId="Title"><w:name w:val="Title"/></w:style>"#
        ))]
        => "# Report\n\n## Part\n";
    a_quote_style_does_not_make_a_heading_or_list_item_a_quote:
        &(styled_paragraph("QuoteHead", &run("", "head"))
            + r#"<w:p><w:pPr><w:pStyle w:val="Quote"/><w:numPr><w:ilvl w:val="0"/><w:numId w:val="1"/></w:numPr></w:pPr><w:r><w:t>item</w:t></w:r></w:p>"#),
            &[("styles", FORMAT_STYLES), ("numbering", NUMBERING)]
        => "# head\n\n- item\n";
    list_depth_follows_the_level_when_indentation_is_the_same:
        &([
            numbered(1, 0, "first"),
            numbered(1, 1, "sub"),
            numbered(1, 0, "second"),
        ]
        .concat()), &[("numbering", r#"<w:abstractNum w:abstractNumId="0"><w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="decimal"/><w:lvlText w:val="%1."/><w:pPr><w:ind w:start="0" w:hanging="0"/></w:pPr></w:lvl><w:lvl w:ilvl="1"><w:start w:val="1"/><w:numFmt w:val="lowerLetter"/><w:lvlText w:val="%2)"/><w:pPr><w:ind w:start="0" w:hanging="0"/></w:pPr></w:lvl></w:abstractNum><w:num w:numId="1"><w:abstractNumId w:val="0"/></w:num>"#)]
        => "1. first\n   - a) sub\n2. second\n";
    levels_compare_only_within_one_list_definition:
        &([
            numbered(1, 0, "top"),
            numbered(1, 1, "level one"),
            numbered(2, 0, "other list"),
            numbered(1, 1, "level one again"),
            numbered(2, 0, "other again"),
        ]
        .concat()), &[("numbering", r#"<w:abstractNum w:abstractNumId="0"><w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="decimal"/><w:lvlText w:val="%1."/><w:pPr><w:ind w:left="360"/></w:pPr></w:lvl><w:lvl w:ilvl="1"><w:start w:val="1"/><w:numFmt w:val="bullet"/><w:lvlText w:val="o"/><w:pPr><w:ind w:left="720"/></w:pPr></w:lvl></w:abstractNum><w:abstractNum w:abstractNumId="1"><w:lvl w:ilvl="0"><w:numFmt w:val="bullet"/><w:lvlText w:val="o"/><w:pPr><w:ind w:left="720"/></w:pPr></w:lvl></w:abstractNum><w:num w:numId="1"><w:abstractNumId w:val="0"/></w:num><w:num w:numId="2"><w:abstractNumId w:val="1"/></w:num>"#)]
        => "1. top\n   - level one\n   - other list\n   - level one again\n   - other again\n";
    a_numbered_heading_shows_its_list_label_as_word_does:
        &(chapter_heading("One") + r#"<w:p><w:pPr><w:pStyle w:val="Heading2"/><w:numPr><w:ilvl w:val="1"/><w:numId w:val="2"/></w:numPr></w:pPr><w:r><w:t>Scope</w:t></w:r></w:p>"# + r#"<w:p><w:pPr><w:pStyle w:val="Heading1"/><w:numPr><w:ilvl w:val="0"/><w:numId w:val="1"/></w:numPr></w:pPr><w:r><w:t>Dot</w:t></w:r></w:p>"# + &format!(
            "<w:tbl><w:tr><w:tc>{}</w:tc></w:tr></w:tbl>",
            chapter_heading("Cell")
        )), &[("styles", STYLES), ("numbering", NUMBERING)]
        => "# 1. One\n\n## (a) Scope\n\n# Dot\n\n| 2. Cell |\n| --- |\n";
    a_style_indent_continues_an_item:
        &([
            numbered(1, 0, "first"),
            r#"<w:p><w:pPr><w:pStyle w:val="Note"/></w:pPr><w:r><w:t>styled</w:t></w:r></w:p>"#
                .to_string(),
        ]
        .concat()), &[("numbering", BULLETS), ("styles", &format!(
            r#"{STYLES}<w:style w:type="paragraph" w:styleId="Note"><w:name w:val="Note"/><w:pPr><w:ind w:left="720"/></w:pPr></w:style>"#
        ))]
        => "- first\n\n  styled\n";
}

#[test]
fn a_page_break_before_any_text_keeps_the_heading() {
    let body = r#"<w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:lastRenderedPageBreak/><w:t>Chapter</w:t></w:r></w:p>"#;
    let document = read_docx(&docx_with(&(p("intro") + body), &[("styles", STYLES)]));

    assert_eq!(
        document.to_markdown().text,
        "<!-- page 1 -->\n\nintro\n\n<!-- page 2 -->\n\n# Chapter\n"
    );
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
        crate::fixture::read(&bytes).unwrap_err().kind(),
        ErrorKind::MissingPart
    );
}

#[test]
fn a_repeated_property_takes_its_last_occurrence() {
    let run = |properties: &str| {
        format!("<w:p><w:r><w:rPr>{properties}</w:rPr><w:t>word</w:t></w:r></w:p>")
    };

    assert_eq!(markdown(&run(r#"<w:b/><w:b w:val="0"/>"#)), "word\n");
    assert_eq!(markdown(&run(r#"<w:b w:val="0"/><w:b/>"#)), "**word**\n");
    assert_eq!(
        markdown(&run(r#"<w:vanish/><w:vanish w:val="0"/>"#)),
        "word\n"
    );
    assert_eq!(markdown(&run(r#"<w:vanish w:val="0"/><w:vanish/>"#)), "");
}

#[test]
fn repeated_properties_elements_apply_in_order() {
    let body = r#"<w:p><w:r><w:rPr><w:b/></w:rPr><w:rPr><w:i/></w:rPr><w:t>both</w:t></w:r></w:p>"#;
    assert_eq!(markdown(body), "***both***\n");

    let numbering = r#"<w:p><w:pPr><w:numPr><w:ilvl w:val="0"/><w:numId w:val="1"/></w:numPr></w:pPr><w:pPr><w:numPr><w:numId w:val="2"/></w:numPr></w:pPr><w:r><w:t>item</w:t></w:r></w:p>"#;
    assert_eq!(
        markdown_with(numbering, &[("numbering", NUMBERING)]),
        "1. item\n"
    );

    let fonts = r#"<w:p><w:r><w:rPr><w:rFonts w:ascii="Courier New"/></w:rPr><w:rPr><w:rFonts w:hAnsi="Arial"/></w:rPr><w:t>word</w:t></w:r></w:p>"#;
    assert_eq!(markdown(fonts), "`word`\n");
}

#[test]
fn every_content_of_a_control_reads_in_order() {
    let block = "<w:sdt><w:sdtContent><w:p><w:r><w:t>one</w:t></w:r></w:p></w:sdtContent><w:sdtContent><w:p><w:r><w:t>two</w:t></w:r></w:p></w:sdtContent></w:sdt>";
    assert_eq!(markdown(block), "one\n\ntwo\n");

    let inline = "<w:p><w:sdt><w:sdtContent><w:r><w:t>one</w:t></w:r></w:sdtContent><w:sdtContent><w:r><w:t>two</w:t></w:r></w:sdtContent></w:sdt></w:p>";
    assert_eq!(markdown(inline), "onetwo\n");
}

const FORMAT_STYLES: &str = r#"<w:style w:type="character" w:styleId="Raised"><w:name w:val="Raised"/><w:rPr><w:vertAlign w:val="superscript"/></w:rPr></w:style><w:style w:type="character" w:styleId="RaisedKid"><w:name w:val="Raised Kid"/><w:basedOn w:val="Raised"/></w:style><w:style w:type="character" w:styleId="Flat"><w:name w:val="Flat"/><w:basedOn w:val="Raised"/><w:rPr><w:vertAlign w:val="baseline"/></w:rPr></w:style><w:style w:type="character" w:styleId="Loud"><w:name w:val="Loud"/><w:rPr><w:caps/></w:rPr></w:style><w:style w:type="character" w:styleId="Petite"><w:name w:val="Petite"/><w:rPr><w:smallCaps/></w:rPr></w:style><w:style w:type="character" w:styleId="PetiteKid"><w:name w:val="Petite Kid"/><w:basedOn w:val="Petite"/><w:rPr><w:smallCaps w:val="0"/></w:rPr></w:style><w:style w:type="character" w:styleId="CodeChar"><w:name w:val="Code Char"/></w:style><w:style w:type="character" w:styleId="Decoder"><w:name w:val="Decoder"/></w:style><w:style w:type="character" w:styleId="HtmlCode"><w:name w:val="HTML Code"/></w:style><w:style w:type="paragraph" w:styleId="Quote"><w:name w:val="quote"/></w:style><w:style w:type="paragraph" w:styleId="Sharp"><w:name w:val="Intense Quote"/><w:basedOn w:val="Quote"/></w:style><w:style w:type="paragraph" w:styleId="QuoteHead"><w:name w:val="Quote Head"/><w:basedOn w:val="Quote"/><w:pPr><w:outlineLvl w:val="0"/></w:pPr></w:style><w:style w:type="paragraph" w:styleId="Code"><w:name w:val="Code"/></w:style><w:style w:type="paragraph" w:styleId="Source"><w:name w:val="Source Code"/></w:style><w:style w:type="paragraph" w:styleId="Pre"><w:name w:val="HTML Preformatted"/></w:style><w:style w:type="paragraph" w:styleId="PreKid"><w:name w:val="Listing"/><w:basedOn w:val="Pre"/></w:style><w:style w:type="paragraph" w:styleId="Encoder"><w:name w:val="Encoder"/></w:style>"#;

fn formatted(body: &str) -> String {
    markdown_with(body, &[("styles", FORMAT_STYLES)])
}

fn run(properties: &str, text: &str) -> String {
    format!(r#"<w:r><w:rPr>{properties}</w:rPr><w:t xml:space="preserve">{text}</w:t></w:r>"#)
}

fn styled_paragraph(style: &str, content: &str) -> String {
    format!(r#"<w:p><w:pPr><w:pStyle w:val="{style}"/></w:pPr>{content}</w:p>"#)
}

cases! {
    formatted;
    vertical_alignment_follows_the_character_style_chain:
        &format!(
            "<w:p>{}{}{}{}</w:p>",
            run(r#"<w:rStyle w:val="Raised"/>"#, "a"),
            run(r#"<w:rStyle w:val="RaisedKid"/>"#, "b"),
            run(r#"<w:rStyle w:val="Flat"/>"#, "c"),
            run(
                r#"<w:rStyle w:val="Raised"/><w:vertAlign w:val="subscript"/>"#,
                "d"
            ),
        )
        => "<sup>ab</sup>c<sub>d</sub>\n";
    baseline_and_unknown_alignment_turn_it_off:
        &format!(
            "<w:p>{}{}{}</w:p>",
            run(r#"<w:vertAlign w:val="baseline"/>"#, "a"),
            run(r#"<w:vertAlign w:val="sideways"/>"#, "b"),
            run(
                r#"<w:rStyle w:val="Raised"/><w:vertAlign w:val="baseline"/>"#,
                "c"
            ),
        )
        => "abc\n";
    caps_show_upper_case_text:
        &format!(
            "<w:p>{}{}{}</w:p>",
            run("<w:caps/>", "straße "),
            run(r#"<w:rStyle w:val="Loud"/>"#, "loud "),
            run(r#"<w:rStyle w:val="Loud"/><w:caps w:val="0"/>"#, "quiet"),
        )
        => "STRASSE LOUD quiet\n";
    small_caps_wrap_the_text_in_a_span:
        &format!("<w:p>{}{}</w:p>", run("", "a "), run("<w:smallCaps/>", "small"))
        => "a <span style=\"font-variant: small-caps\">small</span>\n";
    a_character_style_sets_small_caps_and_val_zero_turns_it_off:
        &format!(
            "<w:p>{}{}{}{}</w:p>",
            run(r#"<w:rStyle w:val="Petite"/>"#, "a "),
            run(r#"<w:rStyle w:val="PetiteKid"/>"#, "b "),
            run(
                r#"<w:rStyle w:val="Petite"/><w:smallCaps w:val="0"/>"#,
                "c "
            ),
            run(r#"<w:smallCaps w:val="false"/>"#, "d"),
        )
        => "<span style=\"font-variant: small-caps\">a</span> b c d\n";
    caps_win_over_small_caps:
        &format!(
            "<w:p>{}{}{}</w:p>",
            run("<w:caps/><w:smallCaps/>", "both "),
            run(r#"<w:rStyle w:val="Loud"/>"#, "x"),
            run(r#"<w:rStyle w:val="Petite"/><w:caps/>"#, "y")
        )
        => "BOTH XY\n";
    small_caps_sit_inside_mark_and_outside_raised_text:
        &format!(
            "<w:p>{}</w:p>",
            run(
                r#"<w:b/><w:u w:val="single"/><w:highlight w:val="yellow"/><w:smallCaps/><w:vertAlign w:val="superscript"/>"#,
                "n"
            )
        )
        => "**<u><mark><span style=\"font-variant: small-caps\"><sup>n</sup></span></mark></u>**\n";
    adjacent_small_caps_runs_share_one_span:
        &format!("<w:p>{}{}{}</w:p>", run("<w:smallCaps/>", "one "), run(r#"<w:rStyle w:val="Petite"/>"#, "two "), run("", "three"))
        => "<span style=\"font-variant: small-caps\">one two</span> three\n";
    small_caps_in_a_table_cell_and_a_link_stay_inline:
        &format!("<w:tbl><w:tr><w:tc><w:p>{}</w:p></w:tc></w:tr></w:tbl>", run("<w:smallCaps/>", "a|b"))
        => "| <span style=\"font-variant: small-caps\">a\\|b</span> |\n| --- |\n",
        &format!(
            r##"<w:p><w:bookmarkStart w:id="0" w:name="here"/><w:hyperlink w:anchor="here">{}</w:hyperlink></w:p>"##,
            run("<w:smallCaps/>", "see")
        )
        => "<a id=\"here\"></a>[<span style=\"font-variant: small-caps\">see</span>](#here)\n";
    quote_paragraphs_become_one_block_quote:
        &(styled_paragraph("Quote", &run("", "first")) + &styled_paragraph("Sharp", &run("", "second")) + &p("after"))
        => "> first\n>\n> second\n\nafter\n";
    a_quote_keeps_its_line_breaks:
        &styled_paragraph("Quote", &format!("{}<w:r><w:br/></w:r>{}", run("", "one"), run("", "two")))
        => "> one\\\n> two\n";
    a_code_character_style_makes_a_code_span:
        &format!(
            "<w:p>{}{}{}{}</w:p>",
            run("", "call "),
            run(r#"<w:rStyle w:val="CodeChar"/>"#, "a_b"),
            run(r#"<w:rStyle w:val="HtmlCode"/><w:b/>"#, "*()"),
            run(r#"<w:rStyle w:val="Decoder"/>"#, " plain"),
        )
        => "call `a_b*()` plain\n";
    a_code_span_uses_a_longer_backtick_run_than_its_text:
        &format!("<w:p>{}{}</w:p>", run(r#"<w:rStyle w:val="CodeChar"/>"#, "a``b`c"), run(r#"<w:rStyle w:val="CodeChar"/>"#, " `"))
        => "``` a``b`c ` ```\n";
    consecutive_code_paragraphs_form_one_fenced_block:
        &(p("before")
            + &styled_paragraph("Code", &run("<w:b/>", "let a = 1;"))
            + &styled_paragraph("Source", &run("", "\tb ~ *c* | $d"))
            + &styled_paragraph("PreKid", "")
            + &styled_paragraph("Pre", &run("", "end"))
            + &p("after"))
        => "before\n\n```\nlet a = 1;\n\tb ~ *c* | $d\n\nend\n```\n\nafter\n";
    a_code_block_holding_three_backticks_gets_a_longer_fence:
        &(styled_paragraph("Code", &run("", "```rust")) + &styled_paragraph("Code", &run("", "x")) + &styled_paragraph("Code", &run("", "```")))
        => "````\n```rust\nx\n```\n````\n";
    a_code_line_break_stays_inside_the_block:
        &styled_paragraph("Code", &format!("{}<w:r><w:br/></w:r>{}", run("", "a"), run("", "b")))
        => "```\na\nb\n```\n";
    a_run_font_set_directly_decides_code_over_its_style:
        &format!(
            "<w:p>{}{}{}{}</w:p>",
            run("", "run "),
            run(
                r#"<w:rFonts w:ascii="Consolas" w:hAnsi="Consolas"/>"#,
                "ls -la"
            ),
            run(r#"<w:rFonts w:ascii="Georgia"/>"#, " now"),
            run(
                r#"<w:rStyle w:val="CodeChar"/><w:rFonts w:ascii="Georgia"/>"#,
                " plain",
            ),
        )
        => "run `ls -la` now plain\n";
    a_style_without_the_word_code_is_not_code: &styled_paragraph("Encoder", &run("", "plain")) => "plain\n";
}

#[test]
fn alignment_shows_in_headings_cells_and_links() {
    let heading = format!(
        r#"<w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr>{}</w:p>"#,
        run(r#"<w:vertAlign w:val="superscript"/>"#, "1st")
    );
    let cell = format!(
        "<w:tbl><w:tr><w:tc><w:p>{}</w:p></w:tc></w:tr></w:tbl>",
        run(r#"<w:vertAlign w:val="subscript"/>"#, "i")
    );
    let link = format!(
        r##"<w:p><w:bookmarkStart w:id="0" w:name="top"/><w:hyperlink w:anchor="top">{}</w:hyperlink></w:p>"##,
        run(r#"<w:vertAlign w:val="superscript"/>"#, "up")
    );

    let text = markdown_with(&(heading + &cell + &link), &[("styles", STYLES)]);

    assert!(text.starts_with("# <sup>1st</sup>\n"), "{text}");
    assert!(text.contains("<sub>i</sub>"), "{text}");
    assert!(text.contains("[<sup>up</sup>](#top)"), "{text}");
}

const MATH_NS: &str = r#"xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math""#;

fn math_run(text: &str) -> String {
    format!("<m:r><m:t>{text}</m:t></m:r>")
}

#[test]
fn display_math_in_a_table_cell_is_inline_with_escaped_bars() {
    let body = format!(
        r#"<w:tbl><w:tr><w:tc><m:oMathPara {MATH_NS}><m:oMath>{}</m:oMath></m:oMathPara></w:tc><w:tc>{}</w:tc></w:tr></w:tbl>"#,
        math_run("a|b"),
        p("x"),
    );

    assert!(markdown(&body).contains("| $a\\|b$ |"));
}

#[test]
fn display_math_in_a_list_item_stays_in_the_item() {
    let item = |content: &str| {
        format!(
            r#"<w:p><w:pPr><w:numPr><w:ilvl w:val="0"/><w:numId w:val="2"/></w:numPr></w:pPr>{content}</w:p>"#
        )
    };
    let display = |text: &str| {
        format!(
            r#"<m:oMathPara {MATH_NS}><m:oMath>{}</m:oMath></m:oMathPara>"#,
            math_run(text)
        )
    };
    let body = format!(
        "{}{}{}",
        item(&format!(
            "<w:r><w:t>energy is</w:t><w:br/></w:r>{}<w:r><w:t>for mass</w:t></w:r>",
            display("E=mc")
        )),
        item(&display("a=b")),
        item("<w:r><w:t>last</w:t></w:r>"),
    );

    assert_eq!(
        markdown_with(&body, &[("styles", STYLES), ("numbering", NUMBERING)]),
        "1. energy is\n\n   $$\n   E=mc\n   $$\n\n   for mass\n2. $$\n   a=b\n   $$\n3. last\n"
    );
}

#[test]
fn a_drop_cap_joins_the_paragraph_it_starts() {
    let frame = |kind: &str| {
        format!(r#"<w:pPr><w:framePr w:dropCap="{kind}" w:lines="3" w:wrap="around"/></w:pPr>"#)
    };
    let body = format!(
        r#"<w:p>{}<w:r><w:t>O</w:t></w:r></w:p><w:p><w:r><w:t>nce upon a time.</w:t></w:r></w:p><w:p>{}<w:r><w:t>T</w:t></w:r></w:p><w:tbl><w:tr><w:tc><w:p><w:r><w:t>cell</w:t></w:r></w:p></w:tc></w:tr></w:tbl><w:p><w:pPr><w:framePr w:dropCap="none"/></w:pPr><w:r><w:t>Framed</w:t></w:r></w:p><w:p>{}<w:r><w:t>E</w:t></w:r></w:p>"#,
        frame("drop"),
        frame("margin"),
        frame("drop"),
    );

    assert_eq!(
        markdown(&body),
        "Once upon a time.\n\nT\n\n| cell |\n| --- |\n\nFramed\n\nE\n"
    );
}

#[test]
fn a_drop_cap_keeps_its_page_break_and_section_end() {
    let cap = |text: &str, before: &str, after: &str| {
        format!(
            r#"<w:p><w:pPr><w:framePr w:dropCap="drop" w:lines="3"/>{after}</w:pPr><w:r>{before}<w:t>{text}</w:t></w:r></w:p>"#
        )
    };
    let body = format!(
        "{}{}{}{}<w:p/>{}",
        p("first"),
        cap("N", "<w:lastRenderedPageBreak/>", ""),
        p("ext"),
        cap(
            "E",
            "",
            r#"<w:sectPr><w:type w:val="nextPage"/></w:sectPr>"#
        ),
        p("nd"),
    );

    assert_eq!(
        markdown(&body),
        "<!-- page 1 -->\n\nfirst\n\n<!-- page 2 -->\n\nNext\n\n<!-- page 3 -->\n\nEnd\n"
    );
}

#[test]
fn text_in_a_symbol_font_is_mapped_to_unicode() {
    let wingdings = r#"<w:rFonts w:ascii="Wingdings" w:hAnsi="Wingdings"/>"#;
    let symbol = r#"<w:rFonts w:ascii="Symbol"/>"#;
    let body = format!(
        "<w:p>{}{}{}{}</w:p>",
        run(wingdings, "&#xF0FE;&#xF0C0;x"),
        run(symbol, "ab&#x20AC;"),
        run(symbol, "&#xF067;"),
        run(r#"<w:rFonts w:ascii="Calibri"/>"#, "ab"),
    );

    assert_eq!(markdown(&body), "\u{2611}\u{3b1}\u{3b2}\u{20ac}\u{3b3}ab\n");
}

#[test]
fn text_takes_a_symbol_font_from_its_styles_unless_the_run_sets_a_font() {
    let styles = r#"<w:style w:type="paragraph" w:styleId="Greek"><w:name w:val="Greek"/><w:rPr><w:rFonts w:ascii="Symbol" w:hAnsi="Symbol"/></w:rPr></w:style><w:style w:type="character" w:styleId="Marks"><w:name w:val="Marks"/><w:rPr><w:rFonts w:ascii="Wingdings"/></w:rPr></w:style><w:style w:type="character" w:styleId="Plain"><w:name w:val="Plain"/><w:rPr><w:rFonts w:ascii="Calibri"/></w:rPr></w:style><w:style w:type="character" w:styleId="Themed"><w:name w:val="Themed"/><w:rPr><w:rFonts w:asciiTheme="minorHAnsi"/></w:rPr></w:style>"#;
    let styled = |id: &str, text: &str| {
        format!(r#"<w:r><w:rPr><w:rStyle w:val="{id}"/></w:rPr><w:t>{text}</w:t></w:r>"#)
    };
    let body = format!(
        r#"<w:p><w:pPr><w:pStyle w:val="Greek"/></w:pPr>{}{}{}{}{}{}</w:p>"#,
        run("", "ab"),
        styled("Marks", "&#xF0FE;"),
        styled("Plain", "ab&#xF061;"),
        styled("Themed", "c&#xF061;"),
        run(r#"<w:rFonts w:asciiTheme="minorHAnsi"/>"#, "ab"),
        run(r#"<w:rFonts w:eastAsia="SimSun"/>"#, "&#xF067;"),
    );

    assert_eq!(
        markdown_with(&body, &[("styles", styles)]),
        "\u{3b1}\u{3b2}\u{2611}abcab\u{3b3}\n"
    );
}

#[test]
fn ruby_text_shows_its_reading_guide() {
    let ruby = |base: &str, reading: &str| {
        format!(
            r#"<w:r><w:ruby><w:rubyPr><w:hps w:val="11"/></w:rubyPr><w:rt><w:r><w:t>{reading}</w:t></w:r></w:rt><w:rubyBase><w:r><w:t>{base}</w:t></w:r></w:rubyBase></w:ruby></w:r>"#
        )
    };
    let body = format!(
        "<w:p>{}{}{}</w:p><w:tbl><w:tr><w:tc><w:p>{}</w:p></w:tc></w:tr></w:tbl>",
        ruby("東京", "とうきょう"),
        ruby("に", ""),
        ruby("&lt;x&gt;", "*"),
        ruby("a|b", "c"),
    );

    assert_eq!(
        markdown(&body),
        "<ruby>東京<rt>とうきょう</rt></ruby>に<ruby>\\<x\\><rt>\\*</rt></ruby>\n\n| <ruby>a\\|b<rt>c</rt></ruby> |\n| --- |\n"
    );
}

const LINK_RELATIONSHIP: &str = r#"<Relationship Id="rIdL" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink" Target="http://x.test/" TargetMode="External"/>"#;

const LINK_STYLES: &str = r#"<w:style w:type="character" w:styleId="Hyperlink"><w:name w:val="Hyperlink"/><w:rPr><w:u w:val="single"/></w:rPr></w:style><w:style w:type="character" w:styleId="Under"><w:name w:val="Under"/><w:rPr><w:u w:val="double"/></w:rPr></w:style><w:style w:type="character" w:styleId="Plain"><w:name w:val="Plain"/><w:basedOn w:val="Under"/><w:rPr><w:u w:val="none"/></w:rPr></w:style>"#;

fn underlined(body: &str) -> String {
    markdown_with(
        body,
        &[("styles", LINK_STYLES), ("rels", LINK_RELATIONSHIP)],
    )
}

cases! {
    underlined;
    underlined_text_is_wrapped_in_u:
        &format!("<w:p>{}{}</w:p>", run("", "a "), run(r#"<w:u w:val="single"/>"#, "b"))
        => "a <u>b</u>\n";
    every_underline_value_but_none_underlines_and_a_bare_one_is_ignored:
        &format!(
            "<w:p>{}{}{}{}</w:p>",
            run(r#"<w:u w:val="wave"/>"#, "a "),
            run(r#"<w:u w:val="dotted"/>"#, "b "),
            run(r#"<w:u w:val="none"/>"#, "c "),
            run("<w:u/>", "d"),
        )
        => "<u>a b</u> c d\n";
    underline_nests_inside_emphasis_and_around_raised_text:
        &format!("<w:p>{}</w:p>", run(r#"<w:b/><w:strike/><w:u w:val="single"/><w:vertAlign w:val="superscript"/>"#, "n"))
        => "~~<strong><u><sup>n</sup></u></strong>~~\n";
    underlined_text_is_escaped_like_other_text:
        &format!("<w:p>{}</w:p>", run(r#"<w:u w:val="single"/>"#, "a*b&lt;c"))
        => "<u>a\\*b\\<c</u>\n";
    a_character_style_underlines_and_none_turns_it_off:
        &format!(
            "<w:p>{}{}{}</w:p>",
            run(r#"<w:rStyle w:val="Under"/>"#, "a "),
            run(r#"<w:rStyle w:val="Plain"/>"#, "b "),
            run(r#"<w:rStyle w:val="Under"/><w:u w:val="none"/>"#, "c"),
        )
        => "<u>a</u> b c\n";
    a_run_in_a_hyperlink_gets_no_underline:
        &format!(
            r#"<w:p><w:hyperlink r:id="rIdL">{}</w:hyperlink>{}{}</w:p>"#,
            run(r#"<w:u w:val="single"/>"#, "link"),
            run("", " "),
            run(r#"<w:u w:val="single"/>"#, "after"),
        )
        => "[link](http://x.test/) <u>after</u>\n";
    the_hyperlink_character_style_gets_no_underline:
        &format!(
            "<w:p>{}{}</w:p>",
            run(r#"<w:rStyle w:val="Hyperlink"/>"#, "styled "),
            run(
                r#"<w:rStyle w:val="Hyperlink"/><w:u w:val="single"/>"#,
                "direct"
            ),
        )
        => "styled direct\n";
    a_hyperlink_field_gets_no_underline:
        &format!(
            r#"<w:p><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText>HYPERLINK "http://y.test/"</w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r>{}<w:r><w:fldChar w:fldCharType="end"/></w:r></w:p>"#,
            run(r#"<w:u w:val="single"/>"#, "field"),
        )
        => "[field](http://y.test/)\n";
    underlined_text_inside_a_table_cell_keeps_its_pipes_escaped:
        &format!("<w:tbl><w:tr><w:tc><w:p>{}</w:p></w:tc></w:tr></w:tbl>", run(r#"<w:u w:val="single"/>"#, "a|b"))
        => "| <u>a\\|b</u> |\n| --- |\n";
}

fn highlighted(body: &str) -> String {
    markdown_with(
        body,
        &[(
            "styles",
            r#"<w:style w:type="character" w:styleId="Mark"><w:name w:val="Mark"/><w:rPr><w:highlight w:val="yellow"/></w:rPr></w:style><w:style w:type="character" w:styleId="Unmark"><w:name w:val="Unmark"/><w:basedOn w:val="Mark"/><w:rPr><w:highlight w:val="none"/></w:rPr></w:style>"#,
        )],
    )
}

cases! {
    highlighted;
    highlighted_text_is_wrapped_in_mark:
        &format!("<w:p>{}{}</w:p>", run("", "a "), run(r#"<w:highlight w:val="yellow"/>"#, "b"))
        => "a <mark>b</mark>\n";
    every_highlight_value_but_none_marks_and_a_bare_one_is_ignored:
        &format!(
            "<w:p>{}{}{}</w:p>",
            run(r#"<w:highlight w:val="cyan"/>"#, "a "),
            run(r#"<w:highlight w:val="none"/>"#, "b "),
            run("<w:highlight/>", "c"),
        )
        => "<mark>a</mark> b c\n";
    shading_is_not_highlight:
        &format!("<w:p>{}</w:p>", run(r#"<w:shd w:val="clear" w:color="auto" w:fill="FFFF00"/>"#, "a"))
        => "a\n";
    highlight_nests_with_the_other_emphasis:
        &format!("<w:p>{}</w:p>", run(r#"<w:b/><w:u w:val="single"/><w:highlight w:val="green"/><w:vertAlign w:val="subscript"/>"#, "n"))
        => "**<u><mark><sub>n</sub></mark></u>**\n";
    a_character_style_highlight_is_not_read:
        &format!(
            "<w:p>{}{}{}</w:p>",
            run(r#"<w:rStyle w:val="Mark"/>"#, "a "),
            run(r#"<w:rStyle w:val="Unmark"/>"#, "b "),
            run(
                r#"<w:rStyle w:val="Mark"/><w:highlight w:val="none"/>"#,
                "c"
            ),
        )
        => "a b c\n";
    highlight_in_a_table_cell_and_a_link_stays_inline:
        &format!("<w:tbl><w:tr><w:tc><w:p>{}</w:p></w:tc></w:tr></w:tbl>", run(r#"<w:highlight w:val="yellow"/>"#, "a|b"))
        => "| <mark>a\\|b</mark> |\n| --- |\n";
}

fn in_paragraph_style(properties: &str, content: &str) -> String {
    let styles = paragraph_style_rpr("Custom", "Custom", "", properties);
    styled(&styles, &styled_paragraph("Custom", content))
}

cases! {
    in_paragraph_style;
    a_paragraph_style_gives_its_runs_bold_italic_and_strike:
        "<w:b/>", &run("", "x")
        => "**x**\n",
        "<w:i/>", &run("", "x")
        => "*x*\n",
        "<w:strike/>", &run("", "x")
        => "~~x~~\n",
        "<w:dstrike/>", &run("", "x")
        => "~~x~~\n";
    a_paragraph_style_gives_its_runs_caps_and_small_caps:
        "<w:caps/>", &run("", "up")
        => "UP\n",
        "<w:smallCaps/>", &run("", "small")
        => "<span style=\"font-variant: small-caps\">small</span>\n";
    a_paragraph_style_gives_its_runs_underline_highlight_and_vertical_alignment:
        r#"<w:u w:val="single"/>"#, &run("", "x")
        => "<u>x</u>\n",
        r#"<w:highlight w:val="yellow"/>"#, &run("", "x")
        => "<mark>x</mark>\n",
        r#"<w:vertAlign w:val="superscript"/>"#, &run("", "x")
        => "<sup>x</sup>\n";
}

#[test]
fn a_paragraph_style_gives_runs_in_a_link_and_a_field_its_formatting_too() {
    let styles = paragraph_style_rpr("Custom", "Custom", "", "<w:b/>");
    let body = styled_paragraph(
        "Custom",
        &format!(
            r##"<w:bookmarkStart w:id="0" w:name="top"/><w:hyperlink w:anchor="top">{}</w:hyperlink>{}<w:fldSimple w:instr=" DATE ">{}</w:fldSimple>"##,
            run("", "link"),
            run("<w:b w:val=\"0\"/>", " and "),
            run("", "date")
        ),
    );

    let text = styled(&styles, &body);

    assert!(text.contains("[**link**](#top)"), "{text}");
    assert!(text.contains("and **date**"), "{text}");
}

cases! {
    styled;
    a_paragraph_style_reaches_its_runs_through_based_on:
        &format!(
            "{}{}",
            paragraph_style_rpr("Base", "Base", "", "<w:i/>"),
            paragraph_style_rpr("Kid", "Kid", r#"<w:basedOn w:val="Base"/>"#, "<w:b/>")
        ), &styled_paragraph("Kid", &run("", "x"))
        => "***x***\n";
    the_default_paragraph_style_formats_a_paragraph_without_a_style:
        r#"<w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:rPr><w:b/></w:rPr></w:style>"#, &format!("<w:p>{}</w:p>", run("", "x"))
        => "**x**\n";
    document_defaults_format_every_run:
        r#"<w:docDefaults><w:rPrDefault><w:rPr><w:b/></w:rPr></w:rPrDefault></w:docDefaults>"#, &format!("<w:p>{}</w:p>", run("", "x"))
        => "**x**\n";
    a_character_style_toggles_off_what_the_paragraph_style_turned_on:
        &format!(
            "{}{}",
            paragraph_style_rpr("Custom", "Custom", "", "<w:b/>"),
            r#"<w:style w:type="character" w:styleId="Strong"><w:name w:val="Strong"/><w:rPr><w:b/></w:rPr></w:style><w:style w:type="character" w:styleId="Plain"><w:name w:val="Plain"/><w:rPr><w:b w:val="0"/></w:rPr></w:style>"#
        ), &styled_paragraph(
            "Custom",
            &format!(
                "{}{}{}",
                run(r#"<w:rStyle w:val="Strong"/>"#, "off "),
                run(r#"<w:rStyle w:val="Plain"/>"#, "on "),
                run(r#"<w:rStyle w:val="Strong"/><w:b/>"#, "direct")
            ),
        )
        => "off **on direct**\n";
    a_character_style_with_bold_in_a_plain_paragraph_is_bold:
        r#"<w:style w:type="character" w:styleId="Strong"><w:name w:val="Strong"/><w:rPr><w:b/></w:rPr></w:style>"#,
                &format!("<w:p>{}</w:p>", run(r#"<w:rStyle w:val="Strong"/>"#, "x"))
        => "**x**\n";
    the_default_character_style_is_the_character_base:
        r#"<w:style w:type="character" w:default="1" w:styleId="Plain"><w:name w:val="Default Paragraph Font"/><w:rPr><w:i/></w:rPr></w:style>"#, &format!("<w:p>{}</w:p>", run("", "x"))
        => "*x*\n";
    a_character_style_overrides_a_non_toggle_of_the_paragraph_style:
        &format!(
            "{}{}",
            paragraph_style_rpr(
                "Custom",
                "Custom",
                "",
                r#"<w:vertAlign w:val="superscript"/>"#
            ),
            r#"<w:style w:type="character" w:styleId="Flat"><w:name w:val="Flat"/><w:rPr><w:vertAlign w:val="baseline"/></w:rPr></w:style>"#
        ), &styled_paragraph(
            "Custom",
            &format!(
                "{}{}",
                run("", "up "),
                run(r#"<w:rStyle w:val="Flat"/>"#, "flat")
            ),
        )
        => "<sup>up</sup> flat\n";
    direct_properties_override_the_paragraph_style_absolutely:
        &paragraph_style_rpr("Custom", "Custom", "", "<w:b/><w:i/>"), &styled_paragraph(
            "Custom",
            &format!(
                "{}{}",
                run(r#"<w:b w:val="0"/>"#, "off "),
                run("<w:b/>", "on")
            ),
        )
        => "*off **on***\n";
    a_hyperlink_character_style_removes_the_paragraph_underline:
        &format!(
            "{}{}",
            paragraph_style_rpr("Custom", "Custom", "", r#"<w:u w:val="single"/>"#),
            r#"<w:style w:type="character" w:styleId="Hyperlink"><w:name w:val="Hyperlink"/></w:style>"#
        ), &styled_paragraph(
            "Custom",
            &run(
                r#"<w:rStyle w:val="Hyperlink"/><w:u w:val="single"/>"#,
                "link",
            ),
        )
        => "link\n";
    a_heading_style_does_not_make_the_heading_bold:
        r#"<w:style w:type="paragraph" w:styleId="Heading1"><w:name w:val="heading 1"/><w:rPr><w:b/><w:i/><w:u w:val="single"/></w:rPr></w:style>"#, &styled_paragraph("Heading1", &run("", "Heading"))
        => "# Heading\n";
    a_heading_in_a_table_cell_keeps_its_style_emphasis:
        r#"<w:style w:type="paragraph" w:styleId="Heading1"><w:name w:val="heading 1"/><w:rPr><w:b/><w:i/><w:u w:val="single"/></w:rPr></w:style>"#, &format!(
            "<w:tbl><w:tr><w:tc>{}</w:tc></w:tr></w:tbl>",
            styled_paragraph("Heading1", &run("", "Cell heading"))
        )
        => "| ***<u>Cell heading</u>*** |\n| --- |\n";
    a_heading_style_still_upper_cases_and_raises_its_text:
        r#"<w:style w:type="paragraph" w:styleId="Heading1"><w:name w:val="heading 1"/><w:rPr><w:b/><w:caps/><w:vertAlign w:val="superscript"/></w:rPr></w:style>"#, &styled_paragraph("Heading1", &run("", "Heading"))
        => "# <sup>HEADING</sup>\n";
    a_quote_style_does_not_italicize_the_quote:
        r#"<w:style w:type="paragraph" w:styleId="Quote"><w:name w:val="Quote"/><w:rPr><w:i/></w:rPr></w:style>"#, &styled_paragraph("Quote", &run("", "said"))
        => "> said\n";
    a_run_keeps_its_own_emphasis_inside_a_heading:
        r#"<w:style w:type="paragraph" w:styleId="Heading1"><w:name w:val="heading 1"/><w:rPr><w:b/></w:rPr></w:style><w:style w:type="character" w:styleId="Strong"><w:name w:val="Strong"/><w:rPr><w:b/></w:rPr></w:style>"#, &styled_paragraph(
            "Heading1",
            &format!(
                "{}{}{}",
                run("", "plain "),
                run("<w:i/>", "slanted "),
                run(r#"<w:rStyle w:val="Strong"/>"#, "strong")
            ),
        )
        => "# plain *slanted* **strong**\n";
}

#[test]
fn a_body_break_keeps_its_place_before_the_next_block() {
    let cell = |text: &str| format!("<w:tbl><w:tr><w:tc>{}</w:tc></w:tr></w:tbl>", p(text));
    let page = r#"<w:br w:type="page"/>"#;

    let before_table = format!("{}{page}{}{}", p("A"), cell("T"), p("B"));
    assert_eq!(
        markdown_with(&before_table, &[]),
        "<!-- page 1 -->\n\nA\n\n<!-- page 2 -->\n\n| T |\n| --- |\n\nB\n"
    );

    let before_table_in_control = format!(
        "{}{page}<w:sdt><w:sdtContent>{}</w:sdtContent></w:sdt>{}",
        p("A"),
        cell("T"),
        p("B")
    );
    assert_eq!(
        markdown_with(&before_table_in_control, &[]),
        "<!-- page 1 -->\n\nA\n\n<!-- page 2 -->\n\n| T |\n| --- |\n\nB\n"
    );

    let before_control = format!(
        "{}{page}<w:sdt><w:sdtContent>{}</w:sdtContent></w:sdt>{}",
        p("A"),
        p("IN"),
        p("B")
    );
    assert_eq!(
        markdown_with(&before_control, &[]),
        "<!-- page 1 -->\n\nA\n\n<!-- page 2 -->\n\nIN\n\nB\n"
    );

    let trailing_in_cell = format!(
        "{}<w:tbl><w:tr><w:tc>{}{page}</w:tc></w:tr></w:tbl>{}",
        p("A"),
        p("CELL"),
        p("B")
    );
    assert_eq!(
        markdown_with(&trailing_in_cell, &[]),
        "A\n\n| CELL |\n| --- |\n\nB\n"
    );
}

#[test]
fn a_long_level_text_gives_a_bounded_label_on_every_item() {
    let label = "L".repeat(200_000);
    let numbering = format!(
        r#"<w:abstractNum w:abstractNumId="1"><w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="decimal"/><w:lvlText w:val="{label}%1"/></w:lvl></w:abstractNum><w:num w:numId="2"><w:abstractNumId w:val="1"/></w:num>"#
    );
    let items = 3000;
    let item = r#"<w:p><w:pPr><w:numPr><w:ilvl w:val="0"/><w:numId w:val="2"/></w:numPr></w:pPr><w:r><w:t>x</w:t></w:r></w:p>"#;
    let body = chapter_heading("One") + &item.repeat(items);

    let text = markdown_with(&body, &[("styles", STYLES), ("numbering", &numbering)]);

    assert!(text.len() < items * 80);
    assert!(text.starts_with(&format!("# {} One\n", "L".repeat(64))));
}

const BULLETS: &str = r#"<w:abstractNum w:abstractNumId="0"><w:lvl w:ilvl="0"><w:numFmt w:val="bullet"/><w:lvlText w:val="o"/><w:pPr><w:ind w:left="720" w:hanging="360"/></w:pPr></w:lvl><w:lvl w:ilvl="1"><w:numFmt w:val="bullet"/><w:lvlText w:val="o"/><w:pPr><w:ind w:left="1440" w:hanging="360"/></w:pPr></w:lvl></w:abstractNum><w:abstractNum w:abstractNumId="1"><w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="decimal"/><w:lvlText w:val="%1."/><w:pPr><w:ind w:left="720" w:hanging="360"/></w:pPr></w:lvl><w:lvl w:ilvl="1"><w:start w:val="3"/><w:numFmt w:val="decimal"/><w:lvlText w:val="%2."/><w:pPr><w:ind w:left="1440" w:hanging="360"/></w:pPr></w:lvl></w:abstractNum><w:abstractNum w:abstractNumId="2"><w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="upperRoman"/><w:lvlText w:val="%1."/><w:pPr><w:ind w:left="720" w:hanging="360"/></w:pPr></w:lvl><w:lvl w:ilvl="1"><w:start w:val="1"/><w:numFmt w:val="upperLetter"/><w:lvlText w:val="%2."/><w:pPr><w:ind w:left="1440" w:hanging="360"/></w:pPr></w:lvl></w:abstractNum><w:num w:numId="1"><w:abstractNumId w:val="0"/></w:num><w:num w:numId="2"><w:abstractNumId w:val="1"/></w:num><w:num w:numId="3"><w:abstractNumId w:val="2"/></w:num>"#;

fn indented(left: u32, text: &str) -> String {
    format!(r#"<w:p><w:pPr><w:ind w:left="{left}"/></w:pPr><w:r><w:t>{text}</w:t></w:r></w:p>"#)
}

fn listed(body: &[String]) -> String {
    markdown_with(&body.concat(), &[("numbering", BULLETS)])
}

cases! {
    listed;
    a_paragraph_indented_to_an_item_continues_it:
        &[numbered(1, 0, "first"), indented(720, "note"), numbered(1, 0, "second")]
        => "- first\n\n  note\n\n- second\n";
    a_paragraph_indented_past_an_item_continues_the_deepest_item_it_reaches:
        &[
            numbered(1, 0, "outer"),
            numbered(1, 1, "inner"),
            indented(1440, "under inner"),
            indented(720, "under outer"),
            numbered(1, 1, "inner again"),
        ]
        => "- outer\n  - inner\n\n    under inner\n\n  under outer\n\n  - inner again\n";
    a_paragraph_short_of_the_item_text_ends_the_list:
        &[numbered(1, 0, "first"), indented(360, "margin"), numbered(1, 0, "second")]
        => "- first\n\nmargin\n\n- second\n";
    an_empty_paragraph_leaves_the_list_as_it_is:
        &[numbered(3, 0, "part"), numbered(3, 1, "clause"), p(""), numbered(3, 1, "next clause")]
        => "- I. part\n  - A. clause\n  - B. next clause\n";
    a_labelled_item_nests_at_its_content_column:
        &[numbered(3, 0, "part"), numbered(3, 1, "clause"), indented(1440, "detail")]
        => "- I. part\n  - A. clause\n\n    detail\n";
    a_nested_numbered_list_not_starting_at_one_opens_after_a_blank_line: &[numbered(2, 0, "first"), numbered(2, 1, "third")] => "1. first\n\n   3. third\n";
    a_paragraph_indented_only_as_far_as_the_body_before_the_list_ends_it:
        &[indented(720, "intro"), numbered(1, 0, "item"), indented(720, "after"), indented(720, "more")]
        => "intro\n\n- item\n\nafter\n\nmore\n";
    a_different_list_after_an_empty_paragraph_starts_on_its_own: &[numbered(1, 0, "bullet"), p(""), numbered(2, 1, "third")] => "- bullet\n3. third\n";
    a_heading_clears_the_body_indent_before_the_next_list:
        &[
            indented(720, "intro"),
            r#"<w:p><w:pPr><w:outlineLvl w:val="0"/></w:pPr><w:r><w:t>Part</w:t></w:r></w:p>"#
                .to_string(),
            numbered(1, 0, "item"),
            indented(720, "note"),
        ]
        => "intro\n\n# Part\n\n- item\n\n  note\n";
}
