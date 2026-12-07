use super::*;
use crate::fixture::parse_xml as parse;

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";

fn parse_str(text: &str) -> Result<Element, Error> {
    parse(text.as_bytes(), &Limits::default())
}

#[test]
fn resolves_any_prefix_to_its_namespace() {
    let root = parse_str(&format!(
        r#"<x:document xmlns:x="{W}"><x:body><x:p x:rsidR="1"/></x:body></x:document>"#
    ))
    .unwrap();

    assert!(root.is(Ns::W, "document"));
    let paragraph = root
        .child(Ns::W, "body")
        .unwrap()
        .child(Ns::W, "p")
        .unwrap();
    assert_eq!(paragraph.attribute(Ns::W, "rsidR"), Some("1"));
}

#[test]
fn reads_the_strict_namespace_as_the_transitional_one() {
    let root =
        parse_str(r#"<w:p xmlns:w="http://purl.oclc.org/ooxml/wordprocessingml/main"/>"#).unwrap();

    assert!(root.is(Ns::W, "p"));
}

#[test]
fn unescapes_entities_and_character_references_into_one_text() {
    let root = parse_str(&format!(
        r#"<w:t xmlns:w="{W}">a &amp; b &#x41;&#66;<![CDATA[<c>]]></w:t>"#
    ))
    .unwrap();

    assert_eq!(root.children, vec![Node::Text("a & b AB<c>".into())]);
}

#[test]
fn keeps_the_fallback_of_alternate_content_only() {
    let root = parse_str(&format!(
        r#"<w:r xmlns:w="{W}" xmlns:mc="{MARKUP_COMPATIBILITY}"><mc:AlternateContent><mc:Choice Requires="wps"><w:t>new</w:t></mc:Choice><mc:Fallback><w:t>old</w:t></mc:Fallback></mc:AlternateContent></w:r>"#
    ))
    .unwrap();

    assert_eq!(root.text(), "old");
}

#[test]
fn keeps_the_first_choice_without_a_fallback() {
    let root = parse_str(&format!(
        r#"<w:r xmlns:w="{W}" xmlns:mc="{MARKUP_COMPATIBILITY}"><mc:AlternateContent><mc:Choice Requires="a"><w:t>one</w:t></mc:Choice><mc:Choice Requires="b"><w:t>two</w:t></mc:Choice></mc:AlternateContent></w:r>"#
    ))
    .unwrap();

    assert_eq!(root.text(), "one");
}

#[test]
fn decodes_utf16_with_a_byte_order_mark() {
    let text = format!(r#"<w:t xmlns:w="{W}">한글</w:t>"#);
    let mut bytes = vec![0xFF, 0xFE];
    bytes.extend(text.encode_utf16().flat_map(u16::to_le_bytes));

    assert_eq!(parse(&bytes, &Limits::default()).unwrap().text(), "한글");
}

#[test]
fn rejects_a_document_type_declaration() {
    let error = parse_str(r#"<!DOCTYPE x [<!ENTITY a "b">]><x>&a;</x>"#).unwrap_err();

    assert_eq!(error.kind(), ErrorKind::BadXml);
}

#[test]
fn rejects_malformed_xml() {
    for text in ["<a><b></a>", "<a>", "", "text", "<a/><b/>", "<a>&nope;</a>"] {
        assert_eq!(
            parse_str(text).unwrap_err().kind(),
            ErrorKind::BadXml,
            "{text}"
        );
    }
}

#[test]
fn stops_at_the_depth_limit() {
    let limits = Limits {
        max_depth: 3,
        ..Limits::default()
    };

    assert!(parse(b"<a><b><c/></b></a>", &limits).is_ok());
    assert_eq!(
        parse(b"<a><b><c><d/></c></b></a>", &limits)
            .unwrap_err()
            .kind(),
        ErrorKind::LimitExceeded
    );
}

#[test]
fn stops_at_the_tree_budget() {
    let text = format!("<a>{}</a>", "<b c=\"value\">text</b>".repeat(100));
    let fits = Limits {
        max_tree_bytes: 1_000_000,
        ..Limits::default()
    };
    let tight = Limits {
        max_tree_bytes: 2_000,
        ..Limits::default()
    };

    assert!(parse(text.as_bytes(), &fits).is_ok());
    assert_eq!(
        parse(text.as_bytes(), &tight).unwrap_err().kind(),
        ErrorKind::LimitExceeded
    );
}

#[test]
fn one_budget_spans_every_part_parsed_with_it() {
    let limits = Limits {
        max_tree_bytes: 1_300,
        ..Limits::default()
    };
    let part = format!("<a>{}</a>", "x".repeat(400));
    let mut budget = TreeBudget::new(&limits);

    assert!(parse_within(part.as_bytes(), &limits, &mut budget).is_ok());
    assert!(parse_within(part.as_bytes(), &limits, &mut budget).is_ok());
    assert_eq!(
        parse_within(part.as_bytes(), &limits, &mut budget)
            .unwrap_err()
            .kind(),
        ErrorKind::LimitExceeded
    );
}

#[test]
fn many_small_elements_count_their_overhead_not_only_their_bytes() {
    let text = format!("<a>{}</a>", "<b/>".repeat(1_000));
    let limits = Limits {
        max_tree_bytes: 10 * text.len() as u64,
        ..Limits::default()
    };

    assert_eq!(
        parse(text.as_bytes(), &limits).unwrap_err().kind(),
        ErrorKind::LimitExceeded
    );
}

#[test]
fn control_characters_that_xml_forbids_are_dropped_from_text_and_attributes() {
    let xml = format!("<w:t xmlns:w=\"{W}\" w:val=\"a\u{1}b\">x\u{0}y\tz</w:t>");

    let root = parse_str(&xml).unwrap();

    assert_eq!(root.text(), "xy\tz");
    assert_eq!(root.attribute(Ns::W, "val"), Some("ab"));
}

#[test]
fn the_word_2010_and_2012_namespaces_resolve() {
    let root = parse_str(
        r#"<a xmlns:x="http://schemas.microsoft.com/office/word/2010/wordml" xmlns:y="http://schemas.microsoft.com/office/word/2012/wordml" x:one="1" y:two="2"/>"#,
    )
    .unwrap();

    assert_eq!(root.attribute(Ns::W14, "one"), Some("1"));
    assert_eq!(root.attribute(Ns::W15, "two"), Some("2"));
}
