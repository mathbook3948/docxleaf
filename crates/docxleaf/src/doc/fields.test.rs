use crate::doc::tests::Stories;
use crate::doc::tests::body;
use crate::doc::tests::bookmark_streams;
use crate::doc::tests::formatted;
use crate::doc::tests::markdown;
use crate::doc::tests::point_at;
use crate::doc::tests::story_streams;
use crate::doc::tests::styled;
use crate::doc::tests::styles;
use crate::fixture::word::WordStyle;
use crate::fixture::word::word_97;
use crate::fixture::word::word_file;
use crate::fixture::word::word_streams;

#[test]
fn a_field_shows_its_result() {
    let text = markdown(&[body(
        "See \u{13} REF x \u{14}there\u{15}, \u{13} AUTHOR \u{15}.\r",
    )]);
    assert_eq!(text, "See there, .\n");
}

#[test]
fn page_fields_count_pages() {
    let text = markdown(&[body(
        "Page \u{13} PAGE \u{14}7\u{15} of \u{13} NUMPAGES \\* ROMAN \u{15}\u{13} PAGE \u{14}x\u{14}y\u{15}.\r",
    )]);
    assert_eq!(text, "Page 1 of I1.\n");
}

#[test]
fn control_characters_are_dropped() {
    let text = markdown(&[body("a\u{1}b\u{81}c\u{9f}d\te\r")]);
    assert_eq!(text, "abcd\te\n");
}

#[test]
fn an_unclosed_field_hides_nothing() {
    let text = markdown(&[
        body("Before \u{13} REF x \u{14}shown\r"),
        body("\u{13} AUTHOR \u{14}Ann\u{15} after\r"),
    ]);
    assert_eq!(text, "Before  REF x shown\n\nAnn after\n");
}

#[test]
fn localized_field_names_read_by_their_field_type() {
    let main = "\u{13} LIEN \"https://e.com/\" \u{14}site\u{15} and \u{13} LIEN \"https://f.com/\" \u{14}plain\u{15}\r";
    let (mut word, mut table) = story_streams(&Stories {
        main,
        ..Stories::default()
    });
    let units: Vec<u16> = main.encode_utf16().collect();
    let first = units.iter().position(|unit| *unit == 0x13).unwrap();
    let mut plc = u32::try_from(first).unwrap().to_le_bytes().to_vec();
    plc.extend_from_slice(&u32::try_from(units.len()).unwrap().to_le_bytes());
    plc.extend_from_slice(&[0x13, 0x58]);
    point_at(&mut word, &mut table, 32, &plc);
    assert_eq!(
        crate::to_markdown(&word_file(&word, &table)).unwrap(),
        "[site](https://e.com/) and plain\n"
    );
}

#[test]
fn a_table_of_contents_nests_its_entries_by_their_toc_level() {
    let paragraphs = [
        styled("\u{13} TM \\o \"1-3\" \u{14}One\r", 1, &[]),
        styled("Two\t7\r", 2, &[]),
        styled("Three\r", 3, &[]),
        styled("Four\u{15}\r", 1, &[]),
        styled("Styled like an entry\r", 2, &[]),
    ];
    let style = |built_in: u16, name: &'static str| WordStyle {
        built_in,
        name,
        base: 0,
        sprms: &[],
        character: &[],
    };
    let styles = [
        style(0, "Normal"),
        style(19, "toc 1"),
        style(20, "toc 2"),
        style(0x0FFE, "TOC 3"),
    ];
    let (mut word, mut table) = word_streams(&paragraphs, &styles, &[]);
    let units = paragraphs
        .iter()
        .map(|paragraph| paragraph.text.encode_utf16().count())
        .sum::<usize>();
    let mut plc = 0u32.to_le_bytes().to_vec();
    plc.extend_from_slice(&u32::try_from(units).unwrap().to_le_bytes());
    plc.extend_from_slice(&[0x13, 0x0D]);
    point_at(&mut word, &mut table, 32, &plc);
    assert_eq!(
        crate::to_markdown(&word_file(&word, &table)).unwrap(),
        "- One\n  - Two\n    - Three\n- Four\n\nStyled like an entry\n"
    );
}

#[test]
fn an_index_nests_its_entries_by_their_index_level() {
    let paragraphs = [
        styled("\u{13} INDICE \\c \"2\" \u{14}Banana, 2\r", 1, &[]),
        styled("Green, 2\r", 2, &[]),
        styled("Cherry\t1\u{15}\r", 1, &[]),
    ];
    let style = |built_in: u16, name: &'static str| WordStyle {
        built_in,
        name,
        base: 0,
        sprms: &[],
        character: &[],
    };
    let styles = [
        style(0, "Normal"),
        style(10, "index 1"),
        style(11, "index 2"),
    ];
    let (mut word, mut table) = word_streams(&paragraphs, &styles, &[]);
    let units = paragraphs
        .iter()
        .map(|paragraph| paragraph.text.encode_utf16().count())
        .sum::<usize>();
    let mut plc = 0u32.to_le_bytes().to_vec();
    plc.extend_from_slice(&u32::try_from(units).unwrap().to_le_bytes());
    plc.extend_from_slice(&[0x13, 0x08]);
    point_at(&mut word, &mut table, 32, &plc);
    assert_eq!(
        crate::to_markdown(&word_file(&word, &table)).unwrap(),
        "- Banana, 2\n  - Green, 2\n- Cherry\t1\n"
    );
}

#[test]
fn reference_fields_written_without_their_name_keep_their_bookmark() {
    let paragraphs = [
        body(
            "Go \u{13} Target \\h \u{14}there\u{15} and \u{13} SIEHE Target \\h \u{14}here\u{15}\r",
        ),
        body("Target text\r"),
    ];
    let units: Vec<u16> = paragraphs[0].text.encode_utf16().collect();
    let target = u32::try_from(units.len()).unwrap();
    let (mut word, mut table) = bookmark_streams(&paragraphs, &[(target, "Target")]);
    let mut plc = Vec::new();
    let begins: Vec<usize> = (0..units.len()).filter(|at| units[*at] == 0x13).collect();
    for at in &begins {
        plc.extend_from_slice(&u32::try_from(*at).unwrap().to_le_bytes());
    }
    plc.extend_from_slice(&(target + 1).to_le_bytes());
    for _ in &begins {
        plc.extend_from_slice(&[0x13, 0x03]);
    }
    point_at(&mut word, &mut table, 32, &plc);
    assert_eq!(
        crate::to_markdown(&word_file(&word, &table)).unwrap(),
        "Go [there](#Target) and [here](#Target)\n\n<a id=\"Target\"></a>Target text\n"
    );
}

#[test]
fn a_hidden_page_field_shows_no_number() {
    let text = "Page \u{13} PAGE \u{14}9\u{15}\r";
    let hidden: &[u8] = &[0x3C, 0x08, 1];
    let runs: [(usize, &[u8]); 2] = [(5, hidden), (13, &[])];
    let file = word_97(&[formatted(text, 0, &runs)], &styles(), &[]);
    assert_eq!(crate::to_markdown(&file).unwrap(), "Page\n");
}
