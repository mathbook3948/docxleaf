use crate::doc::tests::assert_linear;
use crate::doc::tests::body;
use crate::doc::tests::bookmark_streams;
use crate::doc::tests::markdown;
use crate::fixture::word::WordParagraph;
use crate::fixture::word::word_file;

fn with_bookmarks(paragraphs: &[WordParagraph<'_>], bookmarks: &[(u32, &str)]) -> Vec<u8> {
    let (word, table) = bookmark_streams(paragraphs, bookmarks);
    word_file(&word, &table)
}

#[test]
fn link_fields_become_links_to_urls_and_bookmarks() {
    let paragraphs = [
        body("See \u{13} HYPERLINK \"https://example.com/\" \u{14}the site\u{15} now.\r"),
        body(
            "\u{13} HYPERLINK \\l \"Target\" \u{14}Part one\t\u{13} PAGEREF Target \\h \u{14}3\u{15}\u{15}\r",
        ),
        body(
            "Go to \u{13} REF Target \\h \u{14}there\u{15} and \u{13} REF Gone \\h \u{14}away\u{15}.\r",
        ),
        body(
            "\u{13} HYPERLINK \"https://e.com/\" \u{14}split\rlink\u{15} \u{13} HYPERLINK \"\u{e}\" \u{14}odd\u{15}\r",
        ),
        body("Target text\r"),
    ];
    let target = u32::try_from(
        paragraphs[..4]
            .iter()
            .map(|paragraph| paragraph.text.encode_utf16().count())
            .sum::<usize>(),
    )
    .unwrap();
    let file = with_bookmarks(
        &paragraphs,
        &[(target, "Target"), (0, "Unused"), (2, "bad name")],
    );
    assert_eq!(
        crate::to_markdown(&file).unwrap(),
        "See [the site](https://example.com/) now.\n\n\
         [Part one](#Target)\n\n\
         Go to [there](#Target) and away.\n\n\
         split\n\nlink odd\n\n\
         <a id=\"Target\"></a>Target text\n"
    );
}

#[test]
fn nested_link_fields_stay_linear() {
    let open = "\u{13} HYPERLINK \"https://e.com/\" \u{14}";
    assert_linear(
        |count| format!("{}x{}\r", open.repeat(count), "\u{15}".repeat(count)),
        &[],
    );
    let text = markdown(&[body(&format!(
        "{}x{}\r",
        open.repeat(3),
        "\u{15}".repeat(3)
    ))]);
    assert_eq!(text, "[x](https://e.com/)\n");
}
