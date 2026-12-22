use crate::fixture::R;
use crate::fixture::W;
use crate::fixture::cases;
use crate::fixture::docx_with_media;
use crate::fixture::p;
use crate::fixture::read;

const CHUNK_TYPE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/aFChunk";

fn chunk_body(id: &str) -> String {
    format!(r#"<w:altChunk r:id="{id}"/>"#)
}

fn with_chunks(body: &str, chunks: &[(&str, &str, &[u8])]) -> String {
    let mut relationships = String::new();
    let mut media: Vec<(String, &[u8])> = Vec::new();
    let mut types = String::new();
    for (index, (name, content_type, bytes)) in chunks.iter().enumerate() {
        relationships.push_str(&format!(
            r#"<Relationship Id="chunk{index}" Type="{CHUNK_TYPE}" Target="{name}"/>"#
        ));
        media.push((format!("word/{name}"), bytes));
        types.push_str(&format!(
            r#"<Override PartName="/word/{name}" ContentType="{content_type}"/>"#
        ));
    }
    let media: Vec<(&str, &[u8])> = media
        .iter()
        .map(|(name, bytes)| (name.as_str(), *bytes))
        .collect();
    let bytes = docx_with_media(body, &[("rels", &relationships)], &media, &types);
    read(&bytes).unwrap().to_markdown().text
}

fn html(markup: &str) -> String {
    with_chunks(
        &chunk_body("chunk0"),
        &[("chunk.htm", "text/html", markup.as_bytes())],
    )
}

cases! {
    with_chunks;
    an_html_chunk_renders_in_place:
        &(p("before") + &chunk_body("chunk0") + &p("after")),
            &[(
                "chunk.htm",
                "text/html",
                b"<html><body><h1>Title</h1><p>Some <b>bold</b> and <i>slanted</i> text.</p></body></html>",
            )]
        => "before\n\n# Title\n\nSome **bold** and *slanted* text.\n\nafter\n";
    a_self_closed_div_in_xhtml_holds_what_follows:
        &chunk_body("chunk0"),
            &[(
                "chunk.xhtml",
                "application/xhtml+xml",
                br#"<html xmlns="http://www.w3.org/1999/xhtml"><body><p>first</p><div style="display:none"/><p>after</p></body></html>"#,
            )]
        => "first\n";
    a_plain_text_chunk_reads_as_lines:
        &chunk_body("chunk0"), &[("chunk.txt", "text/plain", b"line one\r\nline two\r\n")]
        => "line one\n\nline two\n";
    an_mht_chunk_reads_only_its_first_html_part:
        &chunk_body("chunk0"),
            &[("chunk.mht", "message/rfc822", concat!(
            "MIME-Version: 1.0\r\n",
            "Content-Type: multipart/related; boundary=\"edge\"\r\n\r\n",
            "--edge\r\n",
            "Content-Type: text/html; charset=\"utf-8\"\r\n",
            "Content-Transfer-Encoding: quoted-printable\r\n\r\n",
            "<p>caf=C3=A9 with a soft=\r\n break</p>\r\n",
            "--edge\r\n",
            "Content-Type: text/html\r\n\r\n",
            "<p>second part</p>\r\n",
            "--edge--\r\n",
        ).as_bytes())]
        => "café with a soft break\n";
    a_base64_mht_part_decodes:
        &chunk_body("chunk0"),
            &[("chunk.mht", "message/rfc822", concat!(
            "Content-Type: multipart/related; boundary=edge\r\n\r\n",
            "--edge\r\n",
            "Content-Type: text/html\r\n",
            "Content-Transfer-Encoding: base64\r\n\r\n",
            "PHA+aGVsbG88L3A+\r\n",
            "--edge--\r\n",
        ).as_bytes())]
        => "hello\n";
    an_unknown_chunk_type_is_skipped:
        &(p("before") + &chunk_body("chunk0") + &p("after")), &[("chunk.bin", "application/octet-stream", b"\x00hi")]
        => "before\n\nafter\n";
    an_rtf_chunk_renders_in_place_with_its_notes:
        &(p("before") + &chunk_body("chunk0") + &p("after")), &[("chunk.rtf", "text/plain", br"{\rtf1{\stylesheet{\s1 heading 1;}}\pard\s1 Title\par\pard Text{\footnote\pard Note.}\par}")]
        => "before\n\n# Title\n\nText[^1]\n\nafter\n\n[^1]: Note.\n";
    a_missing_chunk_part_is_skipped: &(p("before") + &chunk_body("nothing") + &p("after")), &[] => "before\n\nafter\n";
    a_header_chunk_reference_is_ignored: &p("body"), &[("chunk.htm", "text/html", b"<p>unused</p>")] => "body\n";
    a_document_chunk_reads_its_body_in_place:
        &(p("before") + &chunk_body("chunk0") + &p("after")), &[("chunk.docx", DOCX_CHUNK, &crate::fixture::docx_with(
            &(p("inner")
                + r#"<w:p><w:r><w:t>noted</w:t></w:r><w:r><w:footnoteReference w:id="1"/></w:r></w:p>"#),
            &[(
                "footnotes",
                r#"<w:footnote w:id="1"><w:p><w:r><w:t>inner note</w:t></w:r></w:p></w:footnote>"#,
            )],
        ))]
        => "before\n\ninner\n\nnoted[^1]\n\nafter\n\n[^1]: inner note\n";
    a_flat_package_chunk_reads_its_body_in_place:
        &chunk_body("chunk0"), &[("chunk.xml", "application/xml", flat(&p("flat body")).as_bytes())]
        => "flat body\n";
    a_chunk_inside_a_chunk_is_not_read:
        &chunk_body("chunk0"), &[("chunk.docx", DOCX_CHUNK, &crate::fixture::docx_with_media(
            &(p("outer chunk") + &chunk_body("deeper")),
            &[("rels", &format!(r#"<Relationship Id="deeper" Type="{CHUNK_TYPE}" Target="deeper.htm"/>"#))],
            &[("word/deeper.htm", b"<p>too deep</p>")],
            r#"<Override PartName="/word/deeper.htm" ContentType="text/html"/>"#,
        ))]
        => "outer chunk\n";
    a_damaged_document_chunk_is_skipped:
        &(p("kept") + &chunk_body("chunk0")), &[("chunk.docx", DOCX_CHUNK, b"PK not a zip")]
        => "kept\n";
}

cases! {
    html;
    hidden_html_stays_hidden_as_word_shows_it:
        concat!(
            "<style>.gone { display: none } p.back { display: block }</style>",
            "<p>shown <span style=\"display:none\">inline</span>end</p>",
            "<div class=\"gone\">by class</div>",
            "<div style=\"display:none\"><p>plain</p><p style=\"display:block\">revealed</p><p class=\"back\">by rule</p></div>",
        )
        => "shown end\n\nrevealed\n\nby rule\n";
    a_hidden_list_item_keeps_its_number:
        "<ol><li>one</li><li style=\"display:none\">two</li><li>three<li>four</ol>"
        => "1. one\n3. three\n4. four\n";
    nested_lists_indent_under_their_item:
        "<ul><li>top<ul><li>inner</li></ul></li><li>next</li></ul>"
        => "- top\n  - inner\n- next\n";
    a_hidden_cell_keeps_its_slot_and_a_hidden_row_goes:
        concat!(
            "<table><tr><td style=\"display:none\">gone</td><td>kept</td></tr>",
            "<tr style=\"display:none\"><td>row</td><td>row</td></tr>",
            "<tr><td>a</td><td>b</td></tr></table>",
        )
        => "|  | kept |\n| --- | --- |\n| a | b |\n";
    preformatted_lines_become_code: "<pre>let a = 1;\nlet b = 2;</pre>" => "```\nlet a = 1;\nlet b = 2;\n```\n";
    links_and_images_keep_their_targets:
        "<p><a href=\"https://example.com/\">site</a> <img src=\"https://example.com/a.png\" alt=\"pic\"><img src=\"file:///c:/secret.png\"></p>"
        => "[site](https://example.com/) ![pic](https://example.com/a.png)![]()\n";
    named_entities_decode:
        "<p>Milj&ouml; &amp; caf&eacute; &mdash; &euro;5 &unknown;</p>"
        => "Miljö & café \u{2014} €5 \\&unknown;\n";
    text_past_the_depth_limit_is_kept: &("<span>".repeat(1000) + "inside<p>END MARKER</p>") => "inside\n\nEND MARKER\n";
    character_references_cannot_make_control_characters:
        "<p>a&#14;b&#x1F;c&#15;d&#x0E;e&#7;f</p>"
        => "a\u{fffd}b\u{fffd}c\u{fffd}d\u{fffd}e\u{fffd}f\n";
}

#[test]
fn a_chunk_used_many_times_renders_once() {
    let body = chunk_body("chunk0").repeat(10_000);
    let text = html("<p>once</p>");
    assert_eq!(text, "once\n");
    let markup = "<p>once</p>".repeat(1000);
    let text = with_chunks(&body, &[("chunk.htm", "text/html", markup.as_bytes())]);
    assert_eq!(text.matches("once").count(), 1000);
}

#[test]
fn deep_html_nesting_stays_bounded() {
    let depth = 200_000;
    let markup = "<div><span>".repeat(depth) + "deep" + &"</span></div>".repeat(depth);
    let text = html(&markup);
    assert_eq!(text, "deep\n");
}

#[test]
fn an_end_tag_past_the_depth_limit_closes_its_own_start_tag() {
    let markup = "<b>".repeat(300) + "x" + &"</b>".repeat(300) + "plain";
    let text = html(&format!("<p>{markup}</p>"));
    assert_eq!(text, "**x**plain\n");
}

#[test]
fn many_css_rules_and_elements_stay_linear() {
    let rules: String = (0..20_000)
        .map(|index| format!(".c{index}, #i{index}, p.c{index} {{ display: none }}\n"))
        .collect();
    let paragraphs: String = (0..20_000)
        .map(|index| format!("<p class=\"x{index} y\">t{index}</p>"))
        .collect();
    let markup = format!("<style>{rules}</style>{paragraphs}");
    let text = html(&markup);
    assert!(text.len() < markup.len());
    assert_eq!(text.matches('t').count(), 20_000);
}

const DOCX_CHUNK: &str =
    "application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml";

fn flat(body: &str) -> String {
    format!(
        r#"<?xml version="1.0"?><pkg:package xmlns:pkg="http://schemas.microsoft.com/office/2006/xmlPackage"><pkg:part pkg:name="/_rels/.rels" pkg:contentType="application/vnd.openxmlformats-package.relationships+xml"><pkg:xmlData><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="{R}/officeDocument" Target="word/document.xml"/></Relationships></pkg:xmlData></pkg:part><pkg:part pkg:name="/word/document.xml" pkg:contentType="{DOCX_CHUNK}"><pkg:xmlData><w:document xmlns:w="{W}" xmlns:r="{R}"><w:body>{body}</w:body></w:document></pkg:xmlData></pkg:part></pkg:package>"#
    )
}

#[test]
fn a_document_chunk_shares_the_limits_of_the_file() {
    let inner = crate::fixture::docx(&p(&"x".repeat(200_000)));
    let body = chunk_body("chunk0");
    let chunks: [(&str, &str, &[u8]); 1] = [("chunk.docx", DOCX_CHUNK, &inner)];
    let mut relationships = String::new();
    let mut types = String::new();
    for (index, (name, content_type, _)) in chunks.iter().enumerate() {
        relationships.push_str(&format!(
            r#"<Relationship Id="chunk{index}" Type="{CHUNK_TYPE}" Target="{name}"/>"#
        ));
        types.push_str(&format!(
            r#"<Override PartName="/word/{name}" ContentType="{content_type}"/>"#
        ));
    }
    let bytes = docx_with_media(
        &body,
        &[("rels", &relationships)],
        &[("word/chunk.docx", &inner)],
        &types,
    );
    let limits = crate::limits::Limits {
        max_total_bytes: 150_000,
        ..crate::limits::Limits::default()
    };
    let mut package = crate::package::Package::open(&bytes, &limits).unwrap();
    let error = crate::body::read(&mut package).unwrap_err();
    assert_eq!(error.kind(), crate::error::ErrorKind::LimitExceeded);
}
