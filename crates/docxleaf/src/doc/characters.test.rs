use crate::doc::tests::BOLD;
use crate::doc::tests::IN_TABLE;
use crate::doc::tests::ROW_END;
use crate::doc::tests::count_with;
use crate::doc::tests::formatted;
use crate::doc::tests::markdown;
use crate::doc::tests::point_at;
use crate::doc::tests::styled;
use crate::doc::tests::styles;
use crate::fixture::word::WordParagraph;
use crate::fixture::word::WordStyle;
use crate::fixture::word::word_97;
use crate::fixture::word::word_file;
use crate::fixture::word::word_streams;

#[test]
fn runs_show_their_formatting() {
    let runs: [(usize, &[u8]); 12] = [
        (0, &BOLD),
        (4, &[]),
        (5, &[0x36, 0x08, 1]),
        (11, &[]),
        (12, &[0x3C, 0x08, 1]),
        (19, &[0x00, 0x08, 1]),
        (27, &[0x3B, 0x08, 1]),
        (31, &[]),
        (32, &[0x48, 0x2A, 1]),
        (35, &[]),
        (36, &[0x3E, 0x2A, 1, 0x37, 0x08, 1]),
        (41, &[]),
    ];
    let text = markdown(&[formatted(
        "Bold italic hidden deleted caps sup under\r",
        0,
        &runs,
    )]);
    assert_eq!(
        text,
        "**Bold** *italic* CAPS <sup>sup</sup> ~~<u>under</u>~~\n"
    );
}

fn formatting_styles() -> Vec<WordStyle<'static>> {
    let mut styles = styles();
    styles[1].character = &BOLD;
    styles.push(WordStyle {
        built_in: 0x0FFE,
        name: "Strong body",
        base: 0,
        sprms: &[],
        character: &BOLD,
    });
    for (name, character) in [("Strong", &FLIP_BOLD), ("Loud", &BOLD)] {
        styles.push(WordStyle {
            built_in: 0x0FFE,
            name,
            base: 0x0FFF,
            sprms: &[],
            character,
        });
    }
    styles
}

const FLIP_BOLD: [u8; 3] = [0x35, 0x08, 0x81];

#[test]
fn character_styles_toggle_against_the_paragraph_style() {
    let strong: &[u8] = &[0x30, 0x4A, 5, 0];
    let loud: &[u8] = &[0x30, 0x4A, 6, 0];
    let mixed: [(usize, &[u8]); 4] = [(0, &[]), (2, strong), (8, &[]), (9, loud)];
    let plain: [(usize, &[u8]); 2] = [(0, strong), (6, &[])];
    let paragraphs = [
        formatted("A strong loud\r", 4, &mixed),
        formatted("Strong here\r", 0, &plain),
    ];
    let file = word_97(&paragraphs, &formatting_styles(), &[]);
    assert_eq!(
        crate::to_markdown(&file).unwrap(),
        "**A** strong **loud**\n\n**Strong** here\n"
    );
}

#[test]
fn toggles_follow_the_paragraph_style() {
    let runs: [(usize, &[u8]); 3] = [(0, &[]), (5, &[0x35, 0x08, 0x81]), (9, &[0x35, 0x08, 0x80])];
    let paragraphs = [
        formatted("Head line\r", 1, &[]),
        formatted("Bold flip same\r", 4, &runs),
        formatted("Plain\r", 0, &[]),
    ];
    let file = word_97(&paragraphs, &formatting_styles(), &[]);
    assert_eq!(
        crate::to_markdown(&file).unwrap(),
        "# Head line\n\n**Bold** flip **same**\n\nPlain\n"
    );
}

#[test]
fn a_heading_drops_its_style_emphasis_before_direct_toggles() {
    let mut styles = formatting_styles();
    styles[1].character = &[0x35, 0x08, 1, 0x3E, 0x2A, 1];
    let runs: [(usize, &[u8]); 3] = [(0, &[]), (5, &FLIP_BOLD), (10, &BOLD)];
    let file = word_97(&[formatted("Head flip on\r", 1, &runs)], &styles, &[]);
    assert_eq!(crate::to_markdown(&file).unwrap(), "# Head flip **on**\n");
}

#[test]
fn a_heading_in_a_cell_keeps_its_style_emphasis() {
    let paragraphs = [
        styled("Head\u{7}", 1, &IN_TABLE),
        styled("\u{7}", 0, &ROW_END),
    ];
    let file = word_97(&paragraphs, &formatting_styles(), &[]);
    assert_eq!(
        crate::to_markdown(&file).unwrap(),
        "| **Head** |\n| --- |\n"
    );
}

#[test]
fn headings_past_level_six_read_as_level_six() {
    let text = markdown(&[
        styled("Deep\r", 0, &[0x40, 0x26, 8]),
        styled("Body\r", 0, &[0x40, 0x26, 9]),
    ]);
    assert_eq!(text, "###### Deep\n\nBody\n");
}

#[test]
fn many_runs_stay_linear() {
    let runs = |count: usize| -> usize {
        let text = "ab".repeat(count) + "\r";
        let runs: Vec<(usize, &[u8])> = (0..count)
            .map(|index| (index * 2, if index % 2 == 0 { &BOLD[..] } else { &[] }))
            .collect();
        count_with(&[formatted(&text, 0, &runs)])
    };
    let small = runs(500);
    let large = runs(2000);
    assert!(large <= 5 * small + 1000, "{small} {large}");
}

#[test]
fn symbol_characters_read_through_their_font_but_not_their_style() {
    let text = "5 ( and ( and (\r";
    let mu: &[u8] = &[0x09, 0x6A, 1, 0, 0x6D, 0xF0];
    let unknown: &[u8] = &[0x09, 0x6A, 9, 0, 0x41, 0x00];
    let private: &[u8] = &[0x09, 0x6A, 0, 0, 0x41, 0xF0];
    let runs: [(usize, &[u8]); 6] = [
        (2, mu),
        (3, &[]),
        (8, unknown),
        (9, &[]),
        (14, private),
        (15, &[]),
    ];
    let mut sheet = styles();
    sheet[0].character = mu;
    let (mut word, mut table) = word_streams(&[formatted(text, 0, &runs)], &sheet, &[]);
    let mut fonts = vec![2, 0, 0, 0];
    for name in ["Times New Roman", "Symbol"] {
        let mut entry = vec![0u8; 39];
        entry.extend(name.encode_utf16().chain([0]).flat_map(u16::to_le_bytes));
        fonts.push(u8::try_from(entry.len()).unwrap());
        fonts.extend(entry);
    }
    point_at(&mut word, &mut table, 30, &fonts);
    assert_eq!(
        crate::to_markdown(&word_file(&word, &table)).unwrap(),
        "5 μ and A and\n"
    );
}

#[test]
fn text_in_a_symbol_font_reads_as_its_characters() {
    let text = "x \u{F071}, q; \u{F061}q \u{F071}\u{E001}.\u{E9}\r";
    let ascii: &[u8] = &[0x4F, 0x4A, 1, 0];
    let other: &[u8] = &[0x51, 0x4A, 1, 0];
    let mixed: &[u8] = &[0x4F, 0x4A, 1, 0, 0x51, 0x4A, 0, 0];
    let runs: [(usize, &[u8]); 5] = [(2, ascii), (6, &[]), (8, other), (10, &[]), (14, mixed)];
    let mut sheet = styles();
    sheet[0].character = &[0x4F, 0x4A, 0, 0];
    let (mut word, mut table) = word_streams(&[formatted(text, 0, &runs)], &sheet, &[]);
    let mut fonts = vec![2, 0, 0, 0];
    for name in ["Times New Roman", "Symbol"] {
        let mut entry = vec![0u8; 39];
        entry.extend(name.encode_utf16().chain([0]).flat_map(u16::to_le_bytes));
        fonts.push(u8::try_from(entry.len()).unwrap());
        fonts.extend(entry);
    }
    point_at(&mut word, &mut table, 30, &fonts);
    assert_eq!(
        crate::to_markdown(&word_file(&word, &table)).unwrap(),
        "x θ, θ; αq .é\n"
    );
}

fn with_fonts(paragraphs: &[WordParagraph<'_>], sheet: &[WordStyle<'_>], names: &[&str]) -> String {
    let (mut word, mut table) = word_streams(paragraphs, sheet, &[]);
    let mut fonts = vec![u8::try_from(names.len()).unwrap(), 0, 0, 0];
    for name in names {
        let mut entry = vec![0u8; 39];
        entry.extend(name.encode_utf16().chain([0]).flat_map(u16::to_le_bytes));
        fonts.push(u8::try_from(entry.len()).unwrap());
        fonts.extend(entry);
    }
    point_at(&mut word, &mut table, 30, &fonts);
    crate::to_markdown(&word_file(&word, &table)).unwrap()
}

#[test]
fn code_and_quote_styles_and_monospace_fonts_read_as_in_docx() {
    let named = |name: &'static str, character: &'static [u8]| WordStyle {
        built_in: 0x0FFE,
        name,
        base: 0,
        sprms: &[],
        character,
    };
    let mut sheet = styles();
    sheet.extend([
        named("HTML Preformatted", &[]),
        named("Quote", &[]),
        named("HTML Code", &[]),
        named("Typed", &[0x4F, 0x4A, 1, 0]),
    ]);
    let courier: &[u8] = &[0x4F, 0x4A, 1, 0];
    let code_style: &[u8] = &[0x30, 0x4A, 6, 0];
    let runs: [(usize, &[u8]); 4] = [(4, courier), (8, &[]), (13, code_style), (19, &[])];
    let paragraphs = [
        styled("let x = 1;\r", 4, &[]),
        styled("Said.\r", 5, &[]),
        formatted("Run code and styled\r", 0, &runs),
        styled("Typed\r", 7, &[]),
    ];
    assert_eq!(
        with_fonts(&paragraphs, &sheet, &["Times New Roman", "Courier New"]),
        "```\nlet x = 1;\n```\n\n> Said.\n\nRun `code` and `styled`\n\n```\nTyped\n```\n"
    );
    sheet[0].character = courier;
    assert_eq!(
        with_fonts(
            &paragraphs[2..],
            &sheet,
            &["Times New Roman", "Courier New"]
        ),
        "Run code and `styled`\n\nTyped\n"
    );
}
