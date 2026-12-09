use crate::fixture::docx;
use crate::fixture::docx_with;
use crate::fixture::read;

fn markdown(body: &str) -> String {
    read(&docx(body)).unwrap().to_markdown().text
}

fn markdown_with(body: &str, parts: &[(&str, &str)]) -> String {
    read(&docx_with(body, parts)).unwrap().to_markdown().text
}

fn run(properties: &str, text: &str) -> String {
    format!(r#"<w:r><w:rPr>{properties}</w:rPr><w:t xml:space="preserve">{text}</w:t></w:r>"#)
}

const STYLES: &str = r#"<w:style w:type="character" w:styleId="Marked"><w:name w:val="Marked"/><w:rPr><w:u w:val="double"/><w:highlight w:val="yellow"/><w:vertAlign w:val="superscript"/></w:rPr></w:style>"#;

fn over_style(properties: &str) -> String {
    let body = format!(
        "<w:p>{}</w:p>",
        run(&format!(r#"<w:rStyle w:val="Marked"/>{properties}"#), "x")
    );
    markdown_with(&body, &[("styles", STYLES)])
}

#[test]
fn an_underline_value_outside_the_enumeration_is_ignored() {
    for value in [
        r#"<w:u/>"#,
        r#"<w:u w:val=""/>"#,
        r#"<w:u w:val="bogus"/>"#,
        r#"<w:u w:val="Single"/>"#,
        r#"<w:u w:val="NONE"/>"#,
        r#"<w:u w:val="True"/>"#,
        r#"<w:u w:val="yes"/>"#,
        r#"<w:u w:color="FF0000"/>"#,
    ] {
        assert_eq!(over_style(value), "<u><sup>x</sup></u>\n", "{value}");
    }
}

#[test]
fn an_underline_with_an_on_off_word_is_none() {
    for word in ["true", "false", "1", "0", "on", "off", "none"] {
        let value = format!(r#"<w:u w:val="{word}"/>"#);

        assert_eq!(over_style(&value), "<sup>x</sup>\n", "{word}");
    }
}

#[test]
fn an_underline_without_a_style_needs_a_valid_value() {
    let body = format!(
        "<w:p>{}{}{}</w:p>",
        run(r#"<w:u w:val="single"/>"#, "a "),
        run(r#"<w:u w:val="SINGLE"/>"#, "b "),
        run(r#"<w:u w:val="true"/>"#, "c"),
    );

    assert_eq!(markdown(&body), "<u>a</u> b c\n");
}

#[test]
fn a_highlight_value_outside_the_enumeration_is_ignored() {
    let body = format!(
        "<w:p>{}{}{}</w:p>",
        run(r#"<w:highlight w:val="darkGray"/>"#, "a "),
        run(r#"<w:highlight w:val="YELLOW"/>"#, "b "),
        run(r#"<w:highlight w:val="bogus"/>"#, "c"),
    );

    assert_eq!(markdown(&body), "<mark>a</mark> b c\n");
}

#[test]
fn a_character_style_highlight_is_not_read_and_a_direct_one_is() {
    assert_eq!(over_style(r#"<w:u w:val="none"/>"#), "<sup>x</sup>\n");
    assert_eq!(
        over_style(r#"<w:highlight w:val="green"/>"#),
        "<u><mark><sup>x</sup></mark></u>\n"
    );
}

#[test]
fn a_vertical_alignment_outside_the_enumeration_is_ignored() {
    for value in [
        r#"<w:vertAlign/>"#,
        r#"<w:vertAlign w:val="Superscript"/>"#,
        r#"<w:vertAlign w:val="bogus"/>"#,
    ] {
        assert_eq!(over_style(value), "<u><sup>x</sup></u>\n", "{value}");
    }
    assert_eq!(
        over_style(r#"<w:vertAlign w:val="baseline"/>"#),
        "<u>x</u>\n"
    );
    assert_eq!(
        over_style(r#"<w:vertAlign w:val="subscript"/>"#),
        "<u><sub>x</sub></u>\n"
    );
}

#[test]
fn a_break_in_a_text_element_breaks_at_its_position() {
    let body = r#"<w:p><w:r><w:t>before<w:br/>after</w:t></w:r></w:p>"#;

    assert_eq!(markdown(body), "before\\\nafter\n");
}

#[test]
fn a_break_in_a_nested_text_element_keeps_the_text_around_it() {
    let body = r#"<w:p><w:r><w:t><w:t>one</w:t><w:br/><w:t>two</w:t></w:t></w:r></w:p>"#;

    assert_eq!(markdown(body), "one\\\ntwo\n");
}

#[test]
fn an_instruction_outside_a_field_is_text_with_its_breaks() {
    let body = r#"<w:p><w:r><w:instrText xml:space="preserve">line one<w:br/>line two</w:instrText></w:r></w:p>"#;

    assert_eq!(markdown(body), "line one\\\nline two\n");
}

#[test]
fn an_instruction_inside_a_field_stays_hidden() {
    let body = r#"<w:p><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText>QUOTE "a<w:br/>b"</w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>result</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r></w:p>"#;

    assert_eq!(markdown(body), "result\n");
}

#[test]
fn a_break_directly_in_the_body_leads_the_next_paragraph() {
    let body = r#"<w:p><w:r><w:t>one</w:t></w:r></w:p><w:br w:type="page"/><w:p><w:r><w:t>two</w:t></w:r></w:p>"#;

    assert_eq!(
        markdown(body),
        "<!-- page 1 -->\n\none\n\n<!-- page 2 -->\n\ntwo\n"
    );
}

#[test]
fn a_break_directly_in_a_cell_does_not_lead_a_paragraph_outside_it() {
    let body = r#"<w:tbl><w:tr><w:tc><w:br w:type="page"/></w:tc></w:tr></w:tbl><w:p><w:r><w:t>after</w:t></w:r></w:p>"#;

    assert!(!markdown(body).contains("page 2"));
}
