use crate::doc::read;
use crate::doc::tests::Stories;
use crate::doc::tests::story_streams;
use crate::doc::tests::with_stories;
use crate::fixture::word::word_file;
use crate::limits::Limits;

#[test]
fn headers_and_footers_show_on_their_pages() {
    let mut headers = vec![""; 6];
    headers.extend([
        "",
        "Odd head\r",
        "",
        "Page \u{13} PAGE \u{14}9\u{15}\r",
        "First\r",
        "",
    ]);
    let title_page: &[u8] = &[0x0A, 0x30, 1];
    let file = with_stories(&Stories {
        main: "One\u{c}Two\r",
        headers: &headers,
        sections: &[(8, title_page)],
        ..Stories::default()
    });
    assert_eq!(
        crate::to_markdown(&file).unwrap(),
        "<!-- page 1 -->\n\n<!-- header -->\n\nFirst\n\n<!-- /header -->\n\nOne\n\n\
         <!-- page 2 -->\n\n<!-- header -->\n\nOdd head\n\n<!-- /header -->\n\nTwo\n\n\
         <!-- footer -->\n\nPage 2\n\n<!-- /footer -->\n"
    );
}

#[test]
fn overlapping_header_stories_are_built_once() {
    let header = "h".repeat(500) + "\r";
    let mut headers = vec![""; 6];
    headers.extend(["", header.as_str()]);
    let sections: Vec<(u32, &[u8])> = (1..=1000).map(|end| (end, &[][..])).collect();
    let main = "x".repeat(999) + "\r";
    let (mut word, mut table) = story_streams(&Stories {
        main: &main,
        headers: &headers,
        sections: &sections,
        ..Stories::default()
    });
    let end = u32::try_from(header.len()).unwrap();
    let mut plc: Vec<u8> = Vec::new();
    for index in 0..6 + 6 * 1000 + 2 {
        let cp = if index >= 7 && index % 2 == 1 { end } else { 0 };
        plc.extend_from_slice(&u32::to_le_bytes(cp));
    }
    let at = u32::try_from(table.len()).unwrap();
    let size = u32::try_from(plc.len()).unwrap();
    table.extend(plc);
    word[154 + 22 * 4..158 + 22 * 4].copy_from_slice(&at.to_le_bytes());
    word[158 + 22 * 4..162 + 22 * 4].copy_from_slice(&size.to_le_bytes());
    let document = read(&word_file(&word, &table), &Limits::default(), false).unwrap();
    assert_eq!(document.running.len(), 1);
    assert_eq!(document.sections.len(), 1000);
}
