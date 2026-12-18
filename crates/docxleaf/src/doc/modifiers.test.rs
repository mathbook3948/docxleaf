use crate::doc::CLX;
use crate::doc::read;
use crate::doc::tests::BOLD;
use crate::doc::tests::body;
use crate::doc::tests::styles;
use crate::doc::tests::work;
use crate::doc::u32_at;
use crate::fixture::word::WordParagraph;
use crate::fixture::word::word_file;
use crate::fixture::word::word_streams;
use crate::limits::Limits;

fn with_modifiers(word: &mut [u8], table: &mut Vec<u8>, groups: &[&[u8]], modifier: u16) {
    let blob = 154 + CLX * 4;
    let at = usize::try_from(u32_at(word, blob).unwrap()).unwrap();
    let length = usize::try_from(u32_at(word, blob + 4).unwrap()).unwrap();
    let mut clx = Vec::new();
    for group in groups {
        clx.push(1);
        clx.extend_from_slice(&u16::try_from(group.len()).unwrap().to_le_bytes());
        clx.extend_from_slice(group);
    }
    let mut pieces = table[at..at + length].to_vec();
    let last = pieces.len() - 2;
    pieces[last..].copy_from_slice(&modifier.to_le_bytes());
    clx.extend(pieces);
    word[blob..blob + 4].copy_from_slice(&u32::try_from(table.len()).unwrap().to_le_bytes());
    word[blob + 4..blob + 8].copy_from_slice(&u32::try_from(clx.len()).unwrap().to_le_bytes());
    table.extend(clx);
}

#[test]
fn a_large_piece_group_costs_its_size_once() {
    let count = |paragraphs: usize| -> (usize, usize) {
        let texts: Vec<String> = (0..paragraphs).map(|index| format!("p{index}\r")).collect();
        let shown: Vec<WordParagraph<'_>> = texts.iter().map(|text| body(text)).collect();
        let (mut word, mut table) = word_streams(&shown, &styles(), &[]);
        let group = BOLD.repeat(20_000);
        with_modifiers(&mut word, &mut table, &[&group], 1);
        let file = word_file(&word, &table);
        let before = work();
        let document = read(&file, &Limits::default(), false).unwrap();
        let _ = crate::markdown::render(&document);
        (work() - before, file.len())
    };
    let (small, _) = count(500);
    let (large, size) = count(2000);
    assert!(large <= 2 * size, "{large} {size}");
    assert!(large <= 5 * small, "{small} {large}");
}

#[test]
fn piece_modifiers_apply_over_runs_and_paragraphs() {
    let (mut word, mut table) = word_streams(&[body("Piece\r")], &styles(), &[]);
    let groups: [&[u8]; 2] = [&[0x36, 0x08, 1], &[0x35, 0x08, 1, 0x00, 0x46, 1, 0]];
    with_modifiers(&mut word, &mut table, &groups, (1 << 1) | 1);
    assert_eq!(
        crate::to_markdown(&word_file(&word, &table)).unwrap(),
        "# **Piece**\n"
    );
    let (mut word, mut table) = word_streams(&[body("Piece\r")], &styles(), &[]);
    with_modifiers(&mut word, &mut table, &groups, 1);
    assert_eq!(
        crate::to_markdown(&word_file(&word, &table)).unwrap(),
        "*Piece*\n"
    );
    let (mut word, mut table) = word_streams(&[body("Piece\r")], &styles(), &[]);
    with_modifiers(&mut word, &mut table, &groups, (9 << 1) | 1);
    assert_eq!(
        crate::to_markdown(&word_file(&word, &table)).unwrap(),
        "Piece\n"
    );
    let (mut word, mut table) = word_streams(&[body("Piece\r")], &styles(), &[]);
    with_modifiers(
        &mut word,
        &mut table,
        &[],
        u16::from_le_bytes([0x56 << 1, 1]),
    );
    assert_eq!(
        crate::to_markdown(&word_file(&word, &table)).unwrap(),
        "*Piece*\n"
    );
    let (mut word, mut table) = word_streams(&[body("Piece\r")], &styles(), &[]);
    with_modifiers(
        &mut word,
        &mut table,
        &[],
        u16::from_le_bytes([0x58 << 1, 1]),
    );
    assert_eq!(
        crate::to_markdown(&word_file(&word, &table)).unwrap(),
        "Piece\n"
    );
}
