use crate::fixture::cases;
use crate::fixture::markdown;
use crate::fixture::markdown_with;

const MADE: &str = "w:madeUp";

fn run(text: &str) -> String {
    format!("<w:r><w:t>{text}</w:t></w:r>")
}

fn para(inner: &str) -> String {
    format!("<w:p>{inner}</w:p>")
}

fn held(inner: &str) -> String {
    format!("<{MADE}>{inner}</{MADE}>")
}

cases! {
    markdown;
    an_unknown_element_in_a_paragraph_reads_as_if_its_tags_were_absent: &para(&format!("{}{}", run("a"), held(&run("b")))) => "ab\n";
    unknown_elements_nest_to_any_depth: &para(&held(&held(&held(&run("deep"))))) => "deep\n";
    an_unknown_element_reads_through_in_the_body: &held(&para(&run("body"))) => "body\n";
    an_unknown_element_reads_through_in_a_run: &para(&format!("<w:r>{}</w:r>", held("<w:t>in run</w:t>"))) => "in run\n";
    an_unknown_element_reads_through_in_a_content_control:
        &format!("<w:sdt><w:sdtContent>{}</w:sdtContent></w:sdt>", held(&para(&run("control"))))
        => "control\n";
    an_unknown_element_in_a_property_container_is_not_read_through:
        &para(&format!("<w:pPr><w:pStyle w:val=\"Heading1\"/>{}</w:pPr>{}", held("<w:jc w:val=\"center\"/>"), run("x")))
        => "x\n";
    an_unknown_element_in_run_properties_holds_nothing_that_reads:
        &para(&format!("<w:r><w:rPr>{}</w:rPr><w:t>plain</w:t></w:r>", held("<w:b/>")))
        => "plain\n";
    text_directly_in_an_unknown_element_is_dropped: &para(&format!("{}{}", run("a"), held("lost"))) => "a\n";
    a_known_element_where_it_cannot_stand_is_not_unknown: &para(&format!("{}<w:tc>{}</w:tc>", run("a"), para(&run("lost")))) => "a\n";
    a_run_in_an_unknown_element_of_the_paragraph_properties_leads_the_paragraph:
        &para(&format!("<w:pPr>{}</w:pPr>{}", held(&format!("<w:jc w:val=\"center\"/>{}{}", run("one "), run("two "))), run("TARGET")))
        => "one two TARGET\n";
    a_run_in_an_unknown_element_under_a_property_change_leads_the_paragraph:
        &para(&format!("<w:pPr><w:pPrChange w:id=\"1\"><w:pPr>{}</w:pPr></w:pPrChange></w:pPr>{}", held(&run("HIDDEN ")), run("TARGET")))
        => "HIDDEN TARGET\n";
    a_run_in_an_unknown_element_of_a_paragraph_section_leads_it_and_drops_the_section:
        &format!("{}{}", para(&format!("<w:pPr><w:sectPr>{}</w:sectPr></w:pPr>{}", held(&run("HIDDEN ")), run("TARGET"))), para(&run("after")))
        => "HIDDEN TARGET\n\nafter\n";
    a_run_in_an_unknown_element_nested_in_the_properties_stays_out:
        &para(&format!("<w:pPr>{}</w:pPr>{}", held(&held(&run("HIDDEN "))), run("TARGET")))
        => "TARGET\n";
    a_break_held_in_a_paragraph_reads_as_a_break: &para(&format!("{}{}{}", run("a"), held("<w:br/>"), run("b"))) => "a\\\nb\n";
    a_paragraph_held_in_a_paragraph_joins_it_and_ends_it: &para(&format!("{}{}", run("a"), held(&para(&run("b"))))) => "ab\n";
    further_held_paragraphs_stand_alone:
        &para(&format!("{}{}", run("a"), held(&format!("{}{}", para(&run("b")), para(&run("c"))))))
        => "ab\n\nc\n";
    a_text_element_reads_its_own_text_and_nested_text_elements: &para("<w:r><w:t>one <w:t>two </w:t>three</w:t></w:r>") => "one two three\n";
    any_other_element_in_a_text_element_reads_as_nothing:
        &para(&format!("<w:r><w:t>a{}b<x:y xmlns:x=\"urn:x\">foreign</x:y>c</w:t></w:r>", held("lost")))
        => "abc\n";
    an_unknown_element_in_a_foreign_element_is_not_read_through:
        &para(&format!("{}<x:y xmlns:x=\"urn:x\">{}</x:y>", run("a"), held(&run("lost"))))
        => "a\n";
}

#[test]
fn an_unknown_element_reads_through_in_a_table_at_each_level() {
    let cell = format!("<w:tc>{}</w:tc>", held(&para(&run("cell"))));
    let row = format!("<w:tr>{}</w:tr>", held(&cell));
    let body = format!("<w:tbl>{}</w:tbl>", held(&row));

    assert!(markdown(&body).contains("cell"));
}

#[test]
fn an_unknown_element_reads_through_in_links_controls_and_tracked_changes() {
    for host in [
        "w:hyperlink",
        "w:ins",
        "w:moveTo",
        "w:smartTag",
        "w:customXml",
        "w:fldSimple",
        "w:dir",
        "w:bdo",
    ] {
        let body = para(&format!("<{host}>{}</{host}>", held(&run("kept"))));

        assert!(markdown(&body).contains("kept"), "{host}");
    }
}

#[test]
fn an_unknown_element_reads_through_in_a_header() {
    let header = held(&para(&run("HIDDEN")));
    let body = r#"<w:p><w:r><w:t>text</w:t></w:r></w:p><w:sectPr><w:headerReference w:type="default" r:id="rId-header1"/></w:sectPr>"#;

    assert!(markdown_with(body, &[("header1", &header)]).contains("HIDDEN"));
}

#[test]
fn an_unknown_element_reads_through_in_a_comment_and_a_note() {
    let comments = format!(
        r#"<w:comment w:id="0" w:author="a">{}</w:comment>"#,
        held(&para(&run("COMMENTED")))
    );
    let footnotes = format!(
        r#"<w:footnote w:id="1">{}</w:footnote>"#,
        held(&para(&run("NOTED")))
    );
    let body = r#"<w:p><w:commentRangeStart w:id="0"/><w:r><w:t>x</w:t></w:r><w:commentRangeEnd w:id="0"/><w:r><w:commentReference w:id="0"/></w:r><w:r><w:footnoteReference w:id="1"/></w:r></w:p>"#;
    let text = markdown_with(body, &[("comments", &comments), ("footnotes", &footnotes)]);

    assert!(text.contains("COMMENTED"));
    assert!(text.contains("NOTED"));
}

#[test]
fn a_paragraph_held_in_a_link_keeps_its_words() {
    let body = para(&format!(
        "<w:hyperlink w:anchor=\"x\">{}{}</w:hyperlink>",
        run("a"),
        held(&para(&run("b")))
    ));

    let text = markdown(&body);
    assert!(text.contains('a') && text.contains('b'));
}

#[test]
fn an_element_of_a_table_row_that_is_not_hosted_stays_unread() {
    let body = format!(
        "<w:tbl><w:tblPr>{}</w:tblPr><w:tr><w:tc>{}</w:tc></w:tr></w:tbl>",
        held(&run("lost")),
        para(&run("cell"))
    );

    assert!(!markdown(&body).contains("lost"));
}

#[test]
fn unknown_elements_nested_to_the_depth_limit_do_not_overflow() {
    let mut inner = run("deep");
    for _ in 0..200 {
        inner = held(&inner);
    }

    assert_eq!(markdown(&para(&inner)), "deep\n");
}

#[test]
fn an_unknown_element_reads_through_in_a_text_box() {
    let body = para(&format!(
        r#"<w:r><w:pict><v:shape xmlns:v="urn:schemas-microsoft-com:vml"><v:textbox><w:txbxContent>{}</w:txbxContent></v:textbox></v:shape></w:pict></w:r>"#,
        held(&para(&run("boxed")))
    ));

    assert!(markdown(&body).contains("boxed"));
}

#[test]
fn an_unknown_element_reads_through_in_ruby_text_and_base() {
    let body = para(&format!(
        "<w:r><w:ruby><w:rt>{}</w:rt><w:rubyBase>{}</w:rubyBase></w:ruby></w:r>",
        held(&run("reading")),
        held(&run("base"))
    ));

    let text = markdown(&body);

    assert!(text.contains("reading") && text.contains("base"), "{text}");
}
