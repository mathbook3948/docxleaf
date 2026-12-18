use super::*;

use crate::fixture::word::WordParagraph;

use crate::fixture::word::WordStyle;

use crate::fixture::compound::compound_streams;

use crate::fixture::word::word_97;

use crate::fixture::word::word_file;

use crate::fixture::word::word_streams;

use crate::work::Work;

pub(super) const IN_TABLE: [u8; 3] = [0x16, 0x24, 1];

pub(super) const ROW_END: [u8; 6] = [0x16, 0x24, 1, 0x17, 0x24, 1];

pub(super) fn body(text: &str) -> WordParagraph<'_> {
    WordParagraph {
        text,
        style: 0,
        sprms: &[],
        runs: &[],
    }
}

pub(super) fn styled<'s>(text: &'s str, style: u16, sprms: &'s [u8]) -> WordParagraph<'s> {
    WordParagraph {
        text,
        style,
        sprms,
        runs: &[],
    }
}

pub(super) fn styles() -> Vec<WordStyle<'static>> {
    vec![
        WordStyle {
            built_in: 0,
            name: "Normal",
            base: 0x0FFF,
            sprms: &[],
            character: &[],
        },
        WordStyle {
            built_in: 1,
            name: "heading 1",
            base: 0,
            sprms: &[],
            character: &[],
        },
        WordStyle {
            built_in: 0x0FFE,
            name: "Chapter",
            base: 1,
            sprms: &[],
            character: &[],
        },
        WordStyle {
            built_in: 0x0FFE,
            name: "Breaking",
            base: 0,
            sprms: &[0x07, 0x24, 1],
            character: &[],
        },
    ]
}

pub(super) fn markdown(paragraphs: &[WordParagraph<'_>]) -> String {
    crate::to_markdown(&word_97(paragraphs, &styles(), &[])).unwrap()
}

fn table_definition(edges: &[i16], flags: &[u16]) -> Vec<u8> {
    let mut operand = vec![u8::try_from(edges.len() - 1).unwrap()];
    for edge in edges {
        operand.extend_from_slice(&edge.to_le_bytes());
    }
    for flag in flags {
        let mut cell = [0u8; 20];
        cell[..2].copy_from_slice(&flag.to_le_bytes());
        operand.extend_from_slice(&cell);
    }
    let mut sprm = vec![0x08, 0xD6];
    sprm.extend_from_slice(&u16::try_from(operand.len() + 1).unwrap().to_le_bytes());
    sprm.extend(operand);
    sprm
}

#[test]
fn paragraphs_and_headings_read_from_styles() {
    let text = markdown(&[
        styled("Title\r", 1, &[]),
        body("First paragraph.\r"),
        styled("Inherited\r", 2, &[]),
        styled("Outlined\r", 0, &[0x40, 0x26, 1]),
        body("Line\u{b}break\r"),
    ]);
    assert_eq!(
        text,
        "# Title\n\nFirst paragraph.\n\n# Inherited\n\n## Outlined\n\nLine\\\nbreak\n"
    );
}

#[test]
fn cells_and_rows_make_a_table() {
    let text = markdown(&[
        body("Before\r"),
        styled("a\u{7}", 0, &IN_TABLE),
        styled("b\u{7}", 0, &IN_TABLE),
        styled("\u{7}", 0, &ROW_END),
        styled("c\u{7}", 0, &IN_TABLE),
        styled("d\u{7}", 0, &IN_TABLE),
        styled("\u{7}", 0, &ROW_END),
        body("After\r"),
    ]);
    assert_eq!(
        text,
        "Before\n\n| a | b |\n| --- | --- |\n| c | d |\n\nAfter\n"
    );
}

#[test]
fn merged_cells_follow_the_row_definition() {
    let mut first = ROW_END.to_vec();
    first.extend(table_definition(
        &[0, 100, 200, 300],
        &[0x0060, 0x0002, 0x0001],
    ));
    let mut second = ROW_END.to_vec();
    second.extend(table_definition(&[0, 100, 200, 300], &[0x0020, 0, 0]));
    let text = markdown(&[
        styled("tall\u{7}", 0, &IN_TABLE),
        styled("wide\u{7}", 0, &IN_TABLE),
        styled("\u{7}", 0, &IN_TABLE),
        styled("\u{7}", 0, &first),
        styled("\u{7}", 0, &IN_TABLE),
        styled("x\u{7}", 0, &IN_TABLE),
        styled("y\u{7}", 0, &IN_TABLE),
        styled("\u{7}", 0, &second),
    ]);
    assert_eq!(
        text,
        "| tall | wide |  |\n| --- | --- | --- |\n| tall | x | y |\n"
    );
}

#[test]
fn a_nested_table_stays_inside_its_cell() {
    let inner = [0x16, 0x24, 1, 0x49, 0x66, 2, 0, 0, 0, 0x4B, 0x24, 1];
    let inner_end = [
        0x16, 0x24, 1, 0x49, 0x66, 2, 0, 0, 0, 0x4B, 0x24, 1, 0x4C, 0x24, 1,
    ];
    let text = markdown(&[
        styled("outer\u{7}", 0, &IN_TABLE),
        styled("1\r", 0, &inner),
        styled("2\r", 0, &inner),
        styled("\r", 0, &inner_end),
        styled("\u{7}", 0, &IN_TABLE),
        styled("\u{7}", 0, &ROW_END),
    ]);
    assert_eq!(
        text,
        "| outer | <table><tr><th>1</th><th>2</th></tr></table> |\n| --- | --- |\n"
    );
}

#[test]
fn old_encrypted_and_damaged_files_are_refused() {
    let (word, table) = word_streams(&[body("x\r")], &styles(), &[]);
    let mut old = word.clone();
    old[2..4].copy_from_slice(&0x0021u16.to_le_bytes());
    let error = crate::to_markdown(&word_file(&old, &table)).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::CompoundFile);
    assert!(error.to_string().contains("older than Word 6"), "{error}");
    let mut locked = word.clone();
    locked[0x0A..0x0C].copy_from_slice(&0x0300u16.to_le_bytes());
    let error = crate::to_markdown(&word_file(&locked, &table)).unwrap_err();
    assert!(error.to_string().contains("password"), "{error}");
    let error = crate::to_markdown(&word_file(&word[..100], &table)).unwrap_err();
    assert!(error.to_string().contains("damaged"), "{error}");
    let error = crate::to_markdown(&compound_streams(&[("WordDocument", &word)])).unwrap_err();
    assert!(error.to_string().contains("damaged"), "{error}");
}

fn count(paragraphs: &[WordParagraph<'_>]) -> usize {
    count_with(paragraphs)
}

pub(super) fn count_with(paragraphs: &[WordParagraph<'_>]) -> usize {
    let file = word_97(paragraphs, &styles(), &[]);
    let before = work();
    let document = read(&file, &Limits::default(), false).unwrap();
    let _ = crate::markdown::render(&document);
    work() - before
}

pub(super) fn assert_linear(build: impl Fn(usize) -> String, sprms: &[u8]) {
    let small_text = build(500);
    let large_text = build(2000);
    let small = count(&[styled(&small_text, 0, sprms)]);
    let large = count(&[styled(&large_text, 0, sprms)]);
    assert!(large <= 5 * small + 1000, "{small} {large}");
}

#[test]
fn unclosed_fields_stay_linear() {
    assert_linear(|count| format!("{}x\r", "\u{13}".repeat(count)), &[]);
    assert_linear(|count| format!("{}x\r", "\u{13}\u{14}".repeat(count)), &[]);
}

#[test]
fn deep_tables_stay_linear() {
    let deep = [0x16, 0x24, 1, 0x49, 0x66, 0xFF, 0xFF, 0xFF, 0x7F];
    assert_linear(|count| "x\r\u{7}".repeat(count), &deep);
    let paragraphs = |count: usize| -> usize {
        let marks: Vec<WordParagraph<'_>> = (0..count)
            .map(|index| {
                if index % 2 == 0 {
                    styled("x\r", 0, &deep)
                } else {
                    body("y\r")
                }
            })
            .collect();
        super::tests::count(&marks)
    };
    let small = paragraphs(200);
    let large = paragraphs(800);
    assert!(large <= 5 * small + 1000, "{small} {large}");
}

#[test]
fn text_pieces_cannot_repeat_past_the_stream() {
    let (mut word, mut table) = word_streams(&[body("abcdefgh\r")], &styles(), &[]);
    let pieces = 4000u32;
    let mut clx = vec![2u8];
    clx.extend_from_slice(&(4 + pieces * 12).to_le_bytes());
    for index in 0..=pieces {
        clx.extend_from_slice(&(index * 9).to_le_bytes());
    }
    for _ in 0..pieces {
        clx.extend_from_slice(&[0, 0]);
        clx.extend_from_slice(&1024u32.to_le_bytes());
        clx.extend_from_slice(&[0, 0]);
    }
    let at = u32::try_from(table.len()).unwrap();
    let length = u32::try_from(clx.len()).unwrap();
    table.extend(clx);
    word[154 + 66 * 4..154 + 67 * 4].copy_from_slice(&at.to_le_bytes());
    word[154 + 67 * 4..154 + 68 * 4].copy_from_slice(&length.to_le_bytes());
    word[64 + 12..64 + 16].copy_from_slice(&u32::MAX.to_le_bytes());
    let text = crate::to_markdown(&word_file(&word, &table)).unwrap();
    assert!(text.len() <= 2 * word.len(), "{}", text.len());
}

#[test]
fn a_style_loop_ends() {
    let looped = vec![
        WordStyle {
            built_in: 0x0FFE,
            name: "A",
            base: 1,
            sprms: &[],
            character: &[],
        },
        WordStyle {
            built_in: 0x0FFE,
            name: "B",
            base: 0,
            sprms: &[],
            character: &[],
        },
    ];
    let file = word_97(&[body("x\r")], &looped, &[]);
    assert_eq!(crate::to_markdown(&file).unwrap(), "x\n");
}

#[test]
fn a_stream_past_the_limits_is_refused() {
    let file = word_97(&[body("x\r")], &styles(), &[]);
    let part = Limits {
        max_part_bytes: 1000,
        ..Limits::default()
    };
    let error = read(&file, &part, false).err().unwrap();
    assert_eq!(error.kind(), ErrorKind::LimitExceeded);
    let total = Limits {
        max_total_bytes: 2100,
        ..Limits::default()
    };
    let error = read(&file, &total, false).err().unwrap();
    assert_eq!(error.kind(), ErrorKind::LimitExceeded);
    assert!(read(&file, &Limits::default(), false).is_ok());
}

pub(super) fn work() -> usize {
    Work::Doc.count() + Work::Grid.count()
}

pub(super) fn record(version: u16, kind: u16, body: &[u8]) -> Vec<u8> {
    let mut bytes = version.to_le_bytes().to_vec();
    bytes.extend_from_slice(&kind.to_le_bytes());
    bytes.extend_from_slice(&u32::try_from(body.len()).unwrap().to_le_bytes());
    bytes.extend_from_slice(body);
    bytes
}

pub(super) fn formatted<'s>(
    text: &'s str,
    style: u16,
    runs: &'s [(usize, &'s [u8])],
) -> WordParagraph<'s> {
    WordParagraph {
        text,
        style,
        sprms: &[],
        runs,
    }
}

pub(super) fn bookmark_streams(
    paragraphs: &[WordParagraph<'_>],
    bookmarks: &[(u32, &str)],
) -> (Vec<u8>, Vec<u8>) {
    let (mut word, mut table) = word_streams(paragraphs, &styles(), &[]);
    let mut names = vec![0xFF, 0xFF];
    names.extend_from_slice(&u16::try_from(bookmarks.len()).unwrap().to_le_bytes());
    names.extend_from_slice(&[0, 0]);
    let mut starts = Vec::new();
    for (cp, name) in bookmarks {
        names.extend_from_slice(
            &u16::try_from(name.encode_utf16().count())
                .unwrap()
                .to_le_bytes(),
        );
        names.extend(name.encode_utf16().flat_map(u16::to_le_bytes));
        starts.extend_from_slice(&cp.to_le_bytes());
    }
    starts.extend_from_slice(&u32::MAX.to_le_bytes());
    starts.extend(std::iter::repeat_n([0u8; 4], bookmarks.len()).flatten());
    point_at(&mut word, &mut table, 42, &names);
    point_at(&mut word, &mut table, 44, &starts);
    (word, table)
}

pub(super) fn blip_entry(blip: &[u8]) -> Vec<u8> {
    let mut entry = vec![0u8; 36];
    entry[20..24].copy_from_slice(&u32::try_from(blip.len()).unwrap().to_le_bytes());
    entry.extend_from_slice(blip);
    record(0x0062, 0xF007, &entry)
}

pub(super) fn shape(id: u32) -> Vec<u8> {
    let mut fsp = id.to_le_bytes().to_vec();
    fsp.extend_from_slice(&[0; 4]);
    record(0x0F, 0xF004, &record(0x02, 0xF00A, &fsp))
}

pub(super) fn described_shape(id: u32, picture: Option<u32>, alt: &str) -> Vec<u8> {
    let mut fsp = id.to_le_bytes().to_vec();
    fsp.extend_from_slice(&[0; 4]);
    let text: Vec<u8> = alt
        .encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect();
    let mut table = Vec::new();
    let mut count = 1u16;
    if let Some(picture) = picture {
        table.extend_from_slice(&0x4104u16.to_le_bytes());
        table.extend_from_slice(&picture.to_le_bytes());
        count += 1;
    }
    table.extend_from_slice(&0x8381u16.to_le_bytes());
    table.extend_from_slice(&u32::try_from(text.len()).unwrap().to_le_bytes());
    table.extend(text);
    let mut body = record(0x02, 0xF00A, &fsp);
    body.extend(record(0x03 | (count << 4), 0xF00B, &table));
    record(0x0F, 0xF004, &body)
}

pub(super) fn story_streams(stories: &Stories<'_>) -> (Vec<u8>, Vec<u8>) {
    let Stories {
        main,
        footnotes,
        endnotes,
        comments,
        headers,
        boxes,
        header_boxes,
        sections,
        first_box_runs,
    } = *stories;
    let comment_texts: Vec<&str> = comments.iter().map(|(_, text)| *text).collect();
    let mut header_texts: Vec<&str> = headers.to_vec();
    if !headers.is_empty() {
        header_texts.push("\r");
    }
    let mut box_texts: Vec<&str> = boxes.to_vec();
    if !boxes.is_empty() {
        box_texts.push("\r");
    }
    let mut header_box_texts: Vec<&str> = header_boxes.to_vec();
    if !header_boxes.is_empty() {
        header_box_texts.push("\r");
    }
    let mut paragraphs = vec![body(main)];
    paragraphs.extend(
        footnotes
            .iter()
            .chain(&header_texts)
            .chain(&comment_texts)
            .chain(endnotes)
            .map(|text| body(text)),
    );
    for (index, text) in box_texts.iter().enumerate() {
        paragraphs.push(if index == 0 {
            formatted(text, 0, first_box_runs)
        } else {
            body(text)
        });
    }
    paragraphs.extend(header_box_texts.iter().map(|text| body(text)));
    paragraphs.push(body("\r"));
    let (mut word, mut table) = word_streams(&paragraphs, &styles(), sections);
    let length = |text: &str| u32::try_from(text.encode_utf16().count()).unwrap();
    let total = |texts: &[&str]| texts.iter().map(|text| length(text)).sum::<u32>();
    let lengths = [
        (3, length(main)),
        (4, total(footnotes)),
        (5, total(&header_texts)),
        (9, total(&box_texts)),
        (10, total(&header_box_texts)),
        (7, total(&comment_texts)),
        (8, total(endnotes)),
    ];
    for (index, value) in lengths {
        word[64 + index * 4..68 + index * 4].copy_from_slice(&value.to_le_bytes());
    }
    let mut point = |slot: usize, data: Vec<u8>| {
        let at = u32::try_from(table.len()).unwrap();
        let size = u32::try_from(data.len()).unwrap();
        word[154 + slot * 4..158 + slot * 4].copy_from_slice(&at.to_le_bytes());
        word[158 + slot * 4..162 + slot * 4].copy_from_slice(&size.to_le_bytes());
        table.extend(data);
    };
    let marks = |mark: u16| -> Vec<u32> {
        main.encode_utf16()
            .enumerate()
            .filter(|(_, unit)| *unit == mark)
            .map(|(cp, _)| u32::try_from(cp).unwrap())
            .collect()
    };
    let note_marks = marks(2);
    let (foot_marks, end_marks) = note_marks.split_at(footnotes.len());
    let comment_marks = marks(5);
    let mut entries = Vec::new();
    for (author, _) in comments {
        let mut entry = [0u8; 30];
        entry[20..22].copy_from_slice(&author.to_le_bytes());
        entries.push(entry.to_vec());
    }
    let stories = [
        (
            4,
            6,
            foot_marks,
            footnotes,
            vec![vec![1, 0]; footnotes.len()],
        ),
        (
            92,
            94,
            end_marks,
            endnotes,
            vec![vec![1, 0]; endnotes.len()],
        ),
        (8, 10, &comment_marks[..], &comment_texts[..], entries),
    ];
    for (references, texts, marks, notes, entries) in stories {
        if notes.is_empty() {
            continue;
        }
        let mut plc = Vec::new();
        for mark in marks {
            plc.extend_from_slice(&mark.to_le_bytes());
        }
        plc.extend_from_slice(&length(main).to_le_bytes());
        plc.extend(entries.into_iter().flatten());
        point(references, plc);
        let mut starts = vec![0u32];
        for note in notes {
            starts.push(starts.last().unwrap() + length(note));
        }
        starts.push(starts.last().unwrap() + 1);
        point(
            texts,
            starts.iter().flat_map(|cp| cp.to_le_bytes()).collect(),
        );
    }
    if !headers.is_empty() {
        let mut starts = vec![0u32];
        for header in headers {
            starts.push(starts.last().unwrap() + length(header));
        }
        starts.push(starts.last().unwrap() + 1);
        point(22, starts.iter().flat_map(|cp| cp.to_le_bytes()).collect());
    }
    let long = "a".repeat(4000);
    let mut owners = Vec::new();
    for name in ["Ann", "Bo", &long, "B\u{e}o\u{1f}"] {
        owners.extend_from_slice(&u16::try_from(name.len()).unwrap().to_le_bytes());
        owners.extend(name.encode_utf16().flat_map(u16::to_le_bytes));
    }
    point(72, owners);
    (word, table)
}

pub(super) const BOLD: [u8; 3] = [0x35, 0x08, 1];

pub(super) fn object_run(id: u32) -> Vec<u8> {
    let mut sprms = vec![0x03, 0x6A];
    sprms.extend_from_slice(&id.to_le_bytes());
    sprms.extend_from_slice(&[0x0A, 0x08, 1, 0x55, 0x08, 1, 0x56, 0x08, 1]);
    sprms
}

pub(super) fn equation_native() -> Vec<u8> {
    let mut body = vec![5, 1, 0, 6, 9];
    body.extend_from_slice(b"DSMT6\0");
    body.push(0);
    body.extend_from_slice(&[
        1, 0, 2, 0, 0x83, b'x', 0, 3, 0, 28, 0, 0, 1, 1, 1, 0, 2, 0, 0x88, b'2', 0, 0, 0, 0,
    ]);
    body.push(0);
    let mut bytes = vec![0u8; 28];
    bytes[0] = 28;
    bytes[8..12].copy_from_slice(&u32::try_from(body.len()).unwrap().to_le_bytes());
    bytes.extend(body);
    bytes
}

pub(super) fn point_at(word: &mut [u8], table: &mut Vec<u8>, slot: usize, data: &[u8]) {
    let at = u32::try_from(table.len()).unwrap();
    let size = u32::try_from(data.len()).unwrap();
    word[154 + slot * 4..158 + slot * 4].copy_from_slice(&at.to_le_bytes());
    word[158 + slot * 4..162 + slot * 4].copy_from_slice(&size.to_le_bytes());
    table.extend_from_slice(data);
}

pub(super) fn with_pictures(
    paragraphs: &[WordParagraph<'_>],
    data: &[u8],
    floating: Option<(u32, &str)>,
) -> Vec<u8> {
    let (mut word, mut table) = word_streams(paragraphs, &styles(), &[]);
    if let Some((cp, alt)) = floating {
        let mut spa = cp.to_le_bytes().to_vec();
        spa.extend_from_slice(&u32::MAX.to_le_bytes());
        let mut entry = [0u8; 26];
        entry[..4].copy_from_slice(&1025u32.to_le_bytes());
        spa.extend_from_slice(&entry);
        point_at(&mut word, &mut table, 80, &spa);
        let store = record(0x0F | (1 << 4), 0xF001, &blip_entry(&png_blip()));
        let mut drawings = record(0x0F, 0xF000, &store);
        drawings.push(0);
        let children = described_shape(1025, Some(1), alt);
        drawings.extend(record(0x0F, 0xF002, &record(0x0F, 0xF003, &children)));
        point_at(&mut word, &mut table, 100, &drawings);
    }
    compound_streams(&[("WordDocument", &word), ("1Table", &table), ("Data", data)])
}

pub(super) fn with_stories(stories: &Stories<'_>) -> Vec<u8> {
    let (word, table) = story_streams(stories);
    word_file(&word, &table)
}

pub(super) fn place_shapes(word: &mut [u8], table: &mut Vec<u8>, shapes: &Shapes<'_>) {
    let mut plc = Vec::new();
    let mut cp = 0u32;
    for (_, text) in shapes.boxes {
        plc.extend_from_slice(&cp.to_le_bytes());
        cp += u32::try_from(text.encode_utf16().count()).unwrap();
    }
    plc.extend_from_slice(&cp.to_le_bytes());
    plc.extend_from_slice(&(cp + 1).to_le_bytes());
    for (lid, _) in shapes.boxes {
        let mut entry = [0u8; 22];
        entry[14..18].copy_from_slice(&lid.to_le_bytes());
        plc.extend_from_slice(&entry);
    }
    let mut last = [0u8; 22];
    last[8] = 1;
    plc.extend_from_slice(&last);
    point_at(word, table, shapes.texts, &plc);
    let mut spa = Vec::new();
    for (cp, _) in shapes.anchors {
        spa.extend_from_slice(&cp.to_le_bytes());
    }
    spa.extend_from_slice(&u32::MAX.to_le_bytes());
    for (_, id) in shapes.anchors {
        let mut entry = [0u8; 26];
        entry[..4].copy_from_slice(&id.to_le_bytes());
        spa.extend_from_slice(&entry);
    }
    point_at(word, table, shapes.anchors_at, &spa);
}

pub(super) fn picture_run(offset: u32) -> Vec<u8> {
    let mut sprms = vec![0x03, 0x6A];
    sprms.extend_from_slice(&offset.to_le_bytes());
    sprms.extend_from_slice(&[0x55, 0x08, 1]);
    sprms
}

pub(super) fn png_blip() -> Vec<u8> {
    let mut body = vec![0u8; 17];
    body.extend_from_slice(PNG);
    record(0x6E00, 0xF01E, &body)
}

pub(super) const PNG: &[u8] = b"\x89PNG\r\n\x1a\nfake";

#[derive(Default)]
pub(super) struct Stories<'s> {
    pub(super) main: &'s str,
    pub(super) footnotes: &'s [&'s str],
    pub(super) endnotes: &'s [&'s str],
    pub(super) comments: &'s [(u16, &'s str)],
    pub(super) headers: &'s [&'s str],
    pub(super) boxes: &'s [&'s str],
    pub(super) header_boxes: &'s [&'s str],
    pub(super) sections: &'s [(u32, &'s [u8])],
    pub(super) first_box_runs: &'s [(usize, &'s [u8])],
}

pub(super) struct Shapes<'s> {
    pub(super) texts: usize,
    pub(super) anchors_at: usize,
    pub(super) boxes: &'s [(u32, &'s str)],
    pub(super) anchors: &'s [(u32, u32)],
}
