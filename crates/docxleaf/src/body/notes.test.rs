use crate::body::tests::IMAGE_TYPE;
use crate::body::tests::LINK_TYPE;
use crate::body::tests::blip;
use crate::body::tests::drawing;
use crate::body::tests::final_section;
use crate::body::tests::header_reference;
use crate::fixture::cases;
use crate::fixture::docx_with;
use crate::fixture::markdown;
use crate::fixture::markdown_with;
use crate::fixture::read_docx;
use crate::model::NoteKind;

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
        document.to_markdown().text,
        "a[^1]b[^2][^2]\n\n[^1]: End.\n[^2]: Foot.\n"
    );
}

cases! {
    markdown_with;
    a_hyperlink_in_a_footnote_resolves_against_the_footnotes_relationships:
        r#"<w:p><w:hyperlink r:id="rId1"><w:r><w:t>body link</w:t></w:r></w:hyperlink><w:r><w:footnoteReference w:id="1"/></w:r></w:p>"#,
                &[
                    ("rels", &format!(
            r#"<Relationship Id="rId1" Type="{LINK_TYPE}" Target="https://document.example/" TargetMode="External"/>"#
        )),
                    ("footnotes", r#"<w:footnote w:id="1"><w:p><w:hyperlink r:id="rId1"><w:r><w:t>note link</w:t></w:r></w:hyperlink></w:p></w:footnote>"#),
                    ("footnotes-rels", &format!(
            r#"<Relationship Id="rId1" Type="{LINK_TYPE}" Target="https://footnote.example/" TargetMode="External"/>"#
        )),
                ]
        => "[body link](https://document.example/)[^1]\n\n[^1]: [note link](https://footnote.example/)\n";
    a_hyperlink_in_an_endnote_resolves_against_the_endnotes_relationships:
        r#"<w:p><w:r><w:endnoteReference w:id="1"/></w:r></w:p>"#,
                &[("endnotes", r#"<w:endnote w:id="1"><w:p><w:hyperlink r:id="rId1"><w:r><w:t>end</w:t></w:r></w:hyperlink></w:p></w:endnote>"#), ("endnotes-rels", &format!(
            r#"<Relationship Id="rId1" Type="{LINK_TYPE}" Target="https://endnote.example/" TargetMode="External"/>"#
        ))]
        => "[^1]\n\n[^1]: [end](https://endnote.example/)\n";
    comments_are_numbered_by_first_reference:
        &(commented(2, "late") + &commented(1, "early")), &[("comments", &(comment(1, "Ann", "A1", "first") + &comment(2, "Bob", "B2", "second")))]
        => "late[^c1]\n\nearly[^c2]\n\n[^c1]: **Bob**: second\n[^c2]: **Ann**: first\n";
    an_unreferenced_comment_is_left_out:
        &commented(1, "x"), &[("comments", &(comment(1, "Ann", "A1", "kept") + &comment(2, "Bob", "B2", "dropped")))]
        => "x[^c1]\n\n[^c1]: **Ann**: kept\n";
    replies_fold_into_their_parent_in_comment_order:
        &(commented(1, "text") + &commented(2, "") + &commented(3, "")),
            &[("comments", &(comment(1, "Ann", "A1", "question")
            + &comment(3, "Cy", "C3", "second reply")
            + &comment(2, "Bob", "B2", "first reply"))), ("commentsExtended", r#"<w15:commentEx w15:paraId="A1"/><w15:commentEx w15:paraId="C3" w15:paraIdParent="A1"/><w15:commentEx w15:paraId="B2" w15:paraIdParent="A1"/>"#)]
        => "text[^c1]\n\n[^c1]: **Ann**: question\n\n    **Cy**: second reply\n\n    **Bob**: first reply\n";
    a_reply_whose_parent_is_never_referenced_is_its_own_comment:
        &commented(2, "x"),
            &[("comments", &(comment(1, "Ann", "A1", "parent") + &comment(2, "Bob", "B2", "reply"))), ("commentsExtended", r#"<w15:commentEx w15:paraId="A1"/><w15:commentEx w15:paraId="B2" w15:paraIdParent="A1"/>"#)]
        => "x[^c1]\n\n[^c1]: **Bob**: reply\n";
    a_reply_may_come_before_its_parent_in_the_text:
        &(commented(2, "r") + &commented(1, "p")),
            &[("comments", &(comment(1, "Ann", "A1", "parent") + &comment(2, "Bob", "B2", "reply"))), ("commentsExtended", r#"<w15:commentEx w15:paraId="A1"/><w15:commentEx w15:paraId="B2" w15:paraIdParent="A1"/>"#)]
        => "r\n\np[^c1]\n\n[^c1]: **Ann**: parent\n\n    **Bob**: reply\n";
    a_resolved_thread_marks_the_parent_author:
        &(commented(1, "x") + &commented(2, "")),
            &[("comments", &(comment(1, "Ann", "A1", "done?") + &comment(2, "Bob", "B2", "yes"))), ("commentsExtended", r#"<w15:commentEx w15:paraId="A1" w15:done="1"/><w15:commentEx w15:paraId="B2" w15:paraIdParent="A1" w15:done="1"/>"#)]
        => "x[^c1]\n\n[^c1]: **Ann (resolved)**: done?\n\n    **Bob**: yes\n";
    comment_paragraph_ids_come_from_the_last_paragraph:
        &(commented(1, "x") + &commented(2, "")),
            &[("comments", r#"<w:comment w:id="1" w:author="Ann"><w:p><w:r><w:t>one</w:t></w:r></w:p><w:p w14:paraId="A1"><w:r><w:t>two</w:t></w:r></w:p></w:comment><w:comment w:id="2" w:author="Bob"><w:p w14:paraId="B2"><w:r><w:t>re</w:t></w:r></w:p></w:comment>"#), ("commentsExtended", r#"<w15:commentEx w15:paraId="B2" w15:paraIdParent="A1"/>"#)]
        => "x[^c1]\n\n[^c1]: **Ann**: one\n\n    two\n\n    **Bob**: re\n";
    a_comment_in_a_header_is_numbered_after_the_body_comments:
        &(commented(2, "text") + &final_section(&header_reference("default", "header1"))), &[("comments", &(comment(1, "Ann", "A1", "in header") + &comment(2, "Bob", "B2", "in body"))), ("header1", &commented(1, "head"))]
        => "<!-- header -->\n\nhead[^c2]\n\n<!-- /header -->\n\ntext[^c1]\n\n[^c1]: **Bob**: in body\n[^c2]: **Ann**: in header\n";
}

#[test]
fn a_table_in_a_footnote_stays_in_the_footnotes_part() {
    let footnote_rels =
        format!(r#"<Relationship Id="rIdImg" Type="{IMAGE_TYPE}" Target="media/note.png"/>"#);
    let note = format!(
        r#"<w:footnote w:id="1"><w:tbl><w:tr><w:tc><w:p><w:r>{}</w:r></w:p></w:tc></w:tr></w:tbl></w:footnote>"#,
        drawing("inline", r#" descr="Cell""#, &blip(r#"r:embed="rIdImg""#))
    );
    let body = r#"<w:p><w:r><w:footnoteReference w:id="1"/></w:r></w:p>"#;

    let document = read_docx(&docx_with(
        body,
        &[("footnotes", &note), ("footnotes-rels", &footnote_rels)],
    ));

    assert!(
        document
            .to_markdown()
            .text
            .contains("![Cell](word/media/note.png)")
    );
}

fn comment(id: u32, author: &str, para_id: &str, text: &str) -> String {
    format!(
        r#"<w:comment w:id="{id}" w:author="{author}"><w:p w14:paraId="{para_id}"><w:r><w:annotationRef/></w:r><w:r><w:t>{text}</w:t></w:r></w:p></w:comment>"#
    )
}

fn commented(id: u32, text: &str) -> String {
    format!(
        r#"<w:p><w:commentRangeStart w:id="{id}"/><w:r><w:t>{text}</w:t></w:r><w:commentRangeEnd w:id="{id}"/><w:r><w:commentReference w:id="{id}"/></w:r></w:p>"#
    )
}

#[test]
fn a_comment_referenced_twice_is_read_once() {
    let comments = comment(1, "Ann", "A1", "note");
    let body = commented(1, "one") + &commented(1, "two");

    let document = read_docx(&docx_with(&body, &[("comments", &comments)]));

    assert_eq!(document.comments.len(), 1);
    assert_eq!(
        markdown_with(&body, &[("comments", &comments)]),
        "one[^c1]\n\ntwo[^c1]\n\n[^c1]: **Ann**: note\n"
    );
}

cases! {
    markdown;
    a_reference_to_an_unknown_comment_shows_nothing: &commented(5, "x") => "x\n";
}

#[test]
fn comments_that_reply_in_a_cycle_do_not_loop() {
    let comments = comment(1, "Ann", "A1", "a") + &comment(2, "Bob", "B2", "b");
    let extended = r#"<w15:commentEx w15:paraId="A1" w15:paraIdParent="B2"/><w15:commentEx w15:paraId="B2" w15:paraIdParent="A1"/>"#;
    let body = commented(1, "x") + &commented(2, "y");

    let text = markdown_with(
        &body,
        &[("comments", &comments), ("commentsExtended", extended)],
    );

    assert!(text.contains("[^c1]: "));
}
