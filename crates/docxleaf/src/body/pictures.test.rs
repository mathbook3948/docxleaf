use crate::body::tests::DRAWING_NS;
use crate::body::tests::IMAGE_TYPE;
use crate::body::tests::LINK_TYPE;
use crate::body::tests::blip;
use crate::body::tests::drawing;
use crate::body::tests::final_section;
use crate::body::tests::header_reference;
use crate::body::tests::run_of;
use crate::body::tests::running_text;
use crate::fixture::docx;
use crate::fixture::docx_with;
use crate::fixture::markdown;
use crate::fixture::markdown_with;
use crate::fixture::p;
use crate::fixture::read_docx;
use crate::model::Block;

const VML_NS: &str =
    r#"xmlns:v="urn:schemas-microsoft-com:vml" xmlns:o="urn:schemas-microsoft-com:office:office""#;

fn image_rels() -> String {
    format!(
        r#"<Relationship Id="rIdImg" Type="{IMAGE_TYPE}" Target="media/image1.png"/><Relationship Id="rIdExt" Type="{IMAGE_TYPE}" Target="https://example.com/p.png" TargetMode="External"/>"#
    )
}

#[test]
fn an_inline_drawing_has_its_description_and_embedded_target() {
    let body = run_of(&drawing(
        "inline",
        r#" descr="  A cat  " title="Title""#,
        &blip(r#"r:embed="rIdImg""#),
    ));

    assert_eq!(
        markdown_with(&body, &[("rels", &image_rels())]),
        "![A cat](word/media/image1.png)\n"
    );
}

#[test]
fn an_anchored_drawing_falls_back_to_its_title() {
    let body = run_of(&drawing(
        "anchor",
        r#" descr="  " title="Logo""#,
        &blip(r#"r:embed="rIdImg""#),
    ));

    assert_eq!(
        markdown_with(&body, &[("rels", &image_rels())]),
        "![Logo](word/media/image1.png)\n"
    );
}

#[test]
fn a_linked_picture_points_at_its_url() {
    let body = run_of(&drawing(
        "inline",
        r#" descr="Far""#,
        &blip(r#"r:link="rIdExt""#),
    ));

    assert_eq!(
        markdown_with(&body, &[("rels", &image_rels())]),
        "![Far](https://example.com/p.png)\n"
    );
}

#[test]
fn a_chart_without_a_picture_keeps_its_description() {
    let body = run_of(&drawing(
        "inline",
        r#" descr="Sales chart""#,
        "<a:graphic><a:graphicData/></a:graphic>",
    ));

    assert_eq!(markdown(&body), "![Sales chart]()\n");
}

#[test]
fn a_shape_with_neither_description_nor_picture_is_dropped() {
    let body = format!(
        "<w:p><w:r><w:t>a</w:t>{}<w:t>b</w:t></w:r></w:p>",
        drawing("anchor", "", "<a:graphic/>")
    );

    let document = read_docx(&docx(&body));

    assert_eq!(document.to_markdown().text, "ab\n");
    let Block::Paragraph(paragraph) = &document.blocks[0] else {
        panic!("not a paragraph");
    };
    assert_eq!(paragraph.inlines.len(), 2);
}

#[test]
fn an_unresolvable_embed_with_a_description_has_no_target() {
    let body = run_of(&drawing(
        "inline",
        r#" descr="Lost""#,
        &blip(r#"r:embed="rIdNone""#),
    ));

    assert_eq!(markdown(&body), "![Lost]()\n");
}

#[test]
fn a_text_box_drawing_keeps_its_blocks_and_adds_no_image() {
    let body = run_of(&drawing(
        "anchor",
        "",
        "<a:graphic><a:graphicData><w:txbxContent><w:p><w:r><w:t>boxed</w:t></w:r></w:p></w:txbxContent></a:graphicData></a:graphic>",
    ));

    assert_eq!(markdown(&body), "boxed\n");
}

#[test]
fn repeated_text_box_contents_read_last_to_first_in_vml() {
    let body = format!(
        r#"<w:p><w:r><w:pict {VML_NS}><v:rect><v:textbox><w:txbxContent>{}</w:txbxContent><w:txbxContent>{}</w:txbxContent></v:textbox></v:rect></w:pict></w:r></w:p>"#,
        p("first"),
        p("second")
    );

    assert_eq!(markdown(&body), "second\n\nfirst\n");
}

#[test]
fn a_drawingml_text_box_keeps_only_its_last_content() {
    let body = run_of(&drawing(
        "inline",
        "",
        &format!(
            r#"<a:graphic><a:graphicData><wps:wsp xmlns:wps="http://schemas.microsoft.com/office/word/2010/wordprocessingShape"><wps:txbx><w:txbxContent>{}</w:txbxContent><w:txbxContent>{}</w:txbxContent></wps:txbx></wps:wsp></a:graphicData></a:graphic>"#,
            p("first"),
            p("second")
        ),
    ));

    assert_eq!(markdown(&body), "second\n");
}

fn box_of(text: &str) -> String {
    format!("<w:txbxContent>{}</w:txbxContent>", p(text))
}

const THREE_BOXES: [&str; 3] = ["BOX_A", "BOX_B", "BOX_C"];

#[test]
fn shapes_in_a_drawingml_group_read_in_document_order() {
    let shapes: String = THREE_BOXES
        .iter()
        .map(|text| format!("<wps:wsp><wps:txbx>{}</wps:txbx></wps:wsp>", box_of(text)))
        .collect();
    let body = run_of(&drawing(
        "inline",
        "",
        &format!(
            r#"<a:graphic><a:graphicData><wpg:wgp xmlns:wpg="http://schemas.microsoft.com/office/word/2010/wordprocessingGroup" xmlns:wps="http://schemas.microsoft.com/office/word/2010/wordprocessingShape">{shapes}</wpg:wgp></a:graphicData></a:graphic>"#
        ),
    ));

    assert_eq!(markdown(&body), "BOX\\_A\n\nBOX\\_B\n\nBOX\\_C\n");
}

fn vml_group(shapes: &str) -> String {
    format!("<v:group>{shapes}</v:group>")
}

fn vml_shapes() -> String {
    THREE_BOXES
        .iter()
        .map(|text| format!("<v:rect><v:textbox>{}</v:textbox></v:rect>", box_of(text)))
        .collect()
}

#[test]
fn shapes_in_a_vml_group_read_in_document_order() {
    let body = run_of(&format!(
        "<w:pict {VML_NS}>{}</w:pict>",
        vml_group(&vml_shapes())
    ));

    assert_eq!(markdown(&body), "BOX\\_A\n\nBOX\\_B\n\nBOX\\_C\n");
}

#[test]
fn shapes_in_nested_vml_groups_read_in_document_order() {
    let body = run_of(&format!(
        "<w:pict {VML_NS}>{}</w:pict>",
        vml_group(&vml_group(&vml_shapes()))
    ));

    assert_eq!(markdown(&body), "BOX\\_A\n\nBOX\\_B\n\nBOX\\_C\n");
}

#[test]
fn an_image_keeps_its_place_in_the_paragraph_text() {
    let body = format!(
        "<w:p><w:r><w:t xml:space=\"preserve\">before </w:t>{}<w:t xml:space=\"preserve\"> after</w:t></w:r></w:p>",
        drawing("inline", r#" descr="mid""#, &blip(r#"r:embed="rIdImg""#))
    );

    assert_eq!(
        markdown_with(&body, &[("rels", &image_rels())]),
        "before ![mid](word/media/image1.png) after\n"
    );
}

#[test]
fn a_vml_picture_has_its_alt_and_image_data() {
    let body = run_of(&format!(
        r#"<w:pict {VML_NS}><v:shape alt="Old photo"><v:imagedata r:id="rIdImg" o:title="Ignored"/></v:shape></w:pict>"#
    ));

    assert_eq!(
        markdown_with(&body, &[("rels", &image_rels())]),
        "![Old photo](word/media/image1.png)\n"
    );
}

#[test]
fn a_vml_picture_without_alt_uses_the_image_data_title() {
    let body = run_of(&format!(
        r#"<w:pict {VML_NS}><v:rect><v:imagedata r:id="rIdImg" o:title="Titled"/></v:rect></w:pict>"#
    ));

    assert_eq!(
        markdown_with(&body, &[("rels", &image_rels())]),
        "![Titled](word/media/image1.png)\n"
    );
}

#[test]
fn a_vml_shape_with_nothing_to_say_is_dropped() {
    let body = run_of(&format!(r#"<w:pict {VML_NS}><v:rect/></w:pict>"#));

    assert_eq!(markdown(&body), "");
}

#[test]
fn an_image_in_a_footnote_resolves_against_the_footnotes_relationships() {
    let footnote_rels =
        format!(r#"<Relationship Id="rIdImg" Type="{IMAGE_TYPE}" Target="media/note.png"/>"#);
    let note = format!(
        r#"<w:footnote w:id="1"><w:p><w:r>{}</w:r></w:p></w:footnote>"#,
        drawing(
            "inline",
            r#" descr="In note""#,
            &blip(r#"r:embed="rIdImg""#)
        )
    );
    let body = r#"<w:p><w:r><w:t>text</w:t><w:footnoteReference w:id="1"/></w:r></w:p>"#;

    assert_eq!(
        markdown_with(
            body,
            &[
                ("rels", &image_rels()),
                ("footnotes", &note),
                ("footnotes-rels", &footnote_rels),
            ]
        ),
        "text[^1]\n\n[^1]: ![In note](word/media/note.png)\n"
    );
}

#[test]
fn an_image_inside_a_hyperlink_stays_in_the_link() {
    let rels = format!(
        r#"{}<Relationship Id="rIdLink" Type="{LINK_TYPE}" Target="https://example.com/" TargetMode="External"/>"#,
        image_rels()
    );
    let body = format!(
        r#"<w:p><w:hyperlink r:id="rIdLink"><w:r>{}</w:r></w:hyperlink></w:p>"#,
        drawing("inline", r#" descr="Click""#, &blip(r#"r:embed="rIdImg""#))
    );

    assert_eq!(
        markdown_with(&body, &[("rels", &rels)]),
        "[![Click](word/media/image1.png)](https://example.com/)\n"
    );
}

#[test]
fn an_image_only_paragraph_after_a_page_break_keeps_its_place() {
    let body = format!(
        "{}{}",
        p("one"),
        run_of(&format!(
            r#"<w:br w:type="page"/>{}"#,
            drawing(
                "inline",
                r#" descr="Second page""#,
                &blip(r#"r:embed="rIdImg""#)
            )
        ))
    );

    assert_eq!(
        markdown_with(&body, &[("rels", &image_rels())]),
        "<!-- page 1 -->\n\none\n\n<!-- page 2 -->\n\n![Second page](word/media/image1.png)\n"
    );
}

const PICTURE_NS: &str = r#"xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture" xmlns:wpg="http://schemas.microsoft.com/office/word/2010/wordprocessingGroup" xmlns:adec="http://schemas.microsoft.com/office/drawing/2017/decorative""#;

fn member(properties: &str, marks: &str, target: &str) -> String {
    format!(
        r#"<pic:pic {PICTURE_NS}><pic:nvPicPr><pic:cNvPr id="2" name="p"{properties}>{marks}</pic:cNvPr></pic:nvPicPr><pic:blipFill><a:blip r:embed="{target}"/></pic:blipFill></pic:pic>"#
    )
}

fn decorative_mark(value: &str) -> String {
    format!(
        r#"<a:extLst><a:ext uri="{{C183D7F6-B498-43B3-948B-1728B52AA6E4}}"><adec:decorative {PICTURE_NS} val="{value}"/></a:ext></a:extLst>"#
    )
}

#[test]
fn a_decorative_picture_is_dropped_but_its_text_stays() {
    let body = format!(
        r#"<w:p><w:r><w:t>a</w:t><w:drawing {DRAWING_NS}><wp:inline><wp:docPr id="1" name="x" descr="Swirl">{}</wp:docPr>{}</wp:inline></w:drawing><w:t>b</w:t></w:r></w:p>"#,
        decorative_mark("1"),
        blip(r#"r:embed="rIdImg""#),
    );

    assert_eq!(markdown_with(&body, &[("rels", &image_rels())]), "ab\n");
}

#[test]
fn a_picture_marked_not_decorative_stays() {
    let body = format!(
        r#"<w:p><w:r><w:drawing {DRAWING_NS}><wp:inline><wp:docPr id="1" name="x" descr="Swirl">{}</wp:docPr>{}</wp:inline></w:drawing></w:r></w:p>"#,
        decorative_mark("0"),
        blip(r#"r:embed="rIdImg""#),
    );

    assert_eq!(
        markdown_with(&body, &[("rels", &image_rels())]),
        "![Swirl](word/media/image1.png)\n"
    );
}

#[test]
fn every_picture_in_a_group_is_kept_with_its_own_description() {
    let group = format!(
        r#"<a:graphic><a:graphicData><wpg:wgp {PICTURE_NS}>{}{}{}</wpg:wgp></a:graphicData></a:graphic>"#,
        member(r#" descr="Left""#, "", "rIdImg"),
        member("", "", "rIdExt"),
        member(r#" descr="Border""#, &decorative_mark("true"), "rIdImg"),
    );
    let body = run_of(&drawing("anchor", r#" descr="Diagram""#, &group));

    assert_eq!(
        markdown_with(&body, &[("rels", &image_rels())]),
        "![Left](word/media/image1.png)![Diagram](https://example.com/p.png)\n"
    );
}

#[test]
fn a_single_picture_without_a_drawing_description_uses_its_own() {
    let body = run_of(&drawing(
        "inline",
        "",
        &format!(
            "<a:graphic><a:graphicData>{}</a:graphicData></a:graphic>",
            member(r#" descr="Inner""#, "", "rIdImg")
        ),
    ));

    assert_eq!(
        markdown_with(&body, &[("rels", &image_rels())]),
        "![Inner](word/media/image1.png)\n"
    );
}

#[test]
fn every_vml_picture_in_a_group_is_kept() {
    let body = format!(
        r#"<w:p><w:r><w:pict {VML_NS}><v:group><v:shape alt="One"><v:imagedata r:id="rIdImg"/></v:shape><v:shape><v:imagedata r:id="rIdExt" o:title="Two"/></v:shape></v:group></w:pict></w:r></w:p>"#
    );

    assert_eq!(
        markdown_with(&body, &[("rels", &image_rels())]),
        "![One](word/media/image1.png)![Two](https://example.com/p.png)\n"
    );
}

const VML: &str = r#"xmlns:v="urn:schemas-microsoft-com:vml""#;

fn watermark(text: &str) -> String {
    format!(
        r#"<w:r><w:pict><v:shapetype {VML} id="t"/><v:shape {VML} id="w" type="t"><v:textpath {VML} style="font-family:Calibri" string="{text}"/></v:shape></w:pict></w:r>"#
    )
}

#[test]
fn a_text_watermark_in_a_header_is_read_as_a_paragraph() {
    let header = format!("<w:p>{}</w:p>", watermark("  DRAFT  "));
    let body = p("a") + &final_section(&header_reference("default", "header1"));

    let document = read_docx(&docx_with(&body, &[("header1", &header)]));

    assert_eq!(running_text(&document, 0), "|DRAFT");
}

#[test]
fn wordart_in_the_body_is_read_after_its_paragraph() {
    let body = format!(
        "<w:p><w:r><w:t>before</w:t></w:r>{}<w:r><w:t>after</w:t></w:r></w:p>{}",
        watermark("Title Art"),
        p("next")
    );

    assert_eq!(markdown(&body), "beforeafter\n\nTitle Art\n\nnext\n");
}

#[test]
fn an_empty_text_path_shows_nothing() {
    assert_eq!(markdown(&format!("<w:p>{}</w:p>", watermark("   "))), "");
}

#[test]
fn a_shape_with_a_text_path_and_an_image_shows_both() {
    let body = format!(
        r#"<w:p><w:r><w:pict><v:shape {VML} alt="logo"><v:imagedata {VML} r:id="rId9"/><v:textpath {VML} string="SAMPLE"/></v:shape></w:pict></w:r></w:p>"#
    );

    let text = markdown(&body);

    assert!(text.contains("![logo]"), "{text}");
    assert!(text.contains("\n\nSAMPLE\n"), "{text}");
}
