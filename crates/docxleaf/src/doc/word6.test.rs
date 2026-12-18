use crate::error::ErrorKind;
use crate::fixture::compound::compound_streams;
use crate::fixture::word::Word6;
use crate::fixture::word::Word6Paragraph;
use crate::fixture::word::WordStyle;
use crate::fixture::word::word_6;
use crate::fixture::word::word_6_stream;

const BOLD: [u8; 2] = [85, 1];
const ITALIC: [u8; 2] = [86, 1];
const IN_TABLE: [u8; 2] = [24, 1];

fn paragraph(text: &[u8]) -> Word6Paragraph<'_> {
    Word6Paragraph {
        text,
        style: 0,
        sprms: &[],
        runs: &[],
    }
}

fn styles() -> Vec<WordStyle<'static>> {
    vec![
        WordStyle {
            built_in: 0,
            name: "Normal",
            base: 0x0FFF,
            sprms: &[],
            character: &[93, 0, 0],
        },
        WordStyle {
            built_in: 1,
            name: "heading 1",
            base: 0,
            sprms: &[],
            character: &BOLD,
        },
    ]
}

fn file<'s>(
    paragraphs: &'s [Word6Paragraph<'s>],
    styles: &'s [WordStyle<'s>],
    fonts: &'s [(&'s str, u8)],
) -> Word6<'s> {
    Word6 {
        paragraphs,
        styles,
        fonts,
        sections: &[],
        header: &[],
        boxes: &[],
        language: 0x0409,
        macintosh: false,
        wide: false,
    }
}

fn markdown(file: &Word6<'_>) -> String {
    crate::to_markdown(&word_6(file)).unwrap()
}

#[test]
fn word_6_text_reads_with_styles_and_formatting() {
    let styles = styles();
    let paragraphs = [
        Word6Paragraph {
            text: b"Title\r",
            style: 1,
            sprms: &[],
            runs: &[],
        },
        Word6Paragraph {
            text: b"A bold and italic caf\xE9\r",
            style: 0,
            sprms: &[],
            runs: &[(2, &BOLD), (6, &[]), (11, &ITALIC), (17, &[])],
        },
    ];
    let text = markdown(&file(&paragraphs, &styles, &[("Times New Roman", 0)]));
    assert_eq!(text, "# Title\n\nA **bold** and *italic* café\n");
}

#[test]
fn word_6_text_takes_the_code_page_of_its_font() {
    let styles = styles();
    let paragraphs = [Word6Paragraph {
        text: b"\xCC\xEE\xF1\xEA\xE2\xE0 \xD7\r",
        style: 0,
        sprms: &[],
        runs: &[(7, &[93, 1, 0])],
    }];
    let fonts = [("Times New Roman Cyr", 204), ("Times New Roman", 0)];
    let text = markdown(&file(&paragraphs, &styles, &fonts));
    assert_eq!(text, "Москва ×\n");
}

#[test]
fn word_6_symbol_fonts_and_symbol_characters_read_as_unicode() {
    let styles = styles();
    let paragraphs = [Word6Paragraph {
        text: b"a m (\r",
        style: 0,
        sprms: &[],
        runs: &[
            (2, &[93, 1, 0]),
            (3, &[]),
            (4, &[74, 3, 1, 0, 0xB3]),
            (5, &[]),
        ],
    }];
    let fonts = [("Arial", 0), ("Symbol", 2)];
    let text = markdown(&file(&paragraphs, &styles, &fonts));
    assert_eq!(text, "a μ ≥\n");
}

#[test]
fn word_6_run_fonts_mark_code_and_keep_symbol_text_read_once() {
    let styles = styles();
    let paragraphs = [Word6Paragraph {
        text: b"a m (1)=2 code\r",
        style: 0,
        sprms: &[],
        runs: &[(2, &[93, 1, 0]), (9, &[]), (10, &[93, 2, 0]), (14, &[])],
    }];
    let fonts = [("Arial", 0), ("Symbol", 2), ("Courier New", 0)];
    let text = markdown(&file(&paragraphs, &styles, &fonts));
    assert_eq!(text, "a μ (1)=2 `code`\n");
}

#[test]
fn word_6_documents_follow_their_language_or_macintosh_origin() {
    let styles = styles();
    let paragraphs = [paragraph(b"\xC0\xE1\r")];
    let mut russian = file(&paragraphs, &styles, &[("Arial", 0)]);
    russian.language = 0x0419;
    assert_eq!(markdown(&russian), "Аб\n");
    let paragraphs = [paragraph(b"l\xD5\x8Ecole\r")];
    let mut macintosh = file(&paragraphs, &styles, &[("Times", 77)]);
    macintosh.macintosh = true;
    assert_eq!(markdown(&macintosh), "l’école\n");
}

#[test]
fn word_6_tables_read_with_their_cells() {
    let styles = styles();
    let mut row = vec![24, 1, 25, 1, 190];
    let definition = [2u8, 0, 0, 0x10, 0x0E, 0x20, 0x1C];
    let mut operand = definition.to_vec();
    operand.extend_from_slice(&[0; 20]);
    row.extend_from_slice(&u16::try_from(operand.len() + 1).unwrap().to_le_bytes());
    row.extend(operand);
    let paragraphs = [
        Word6Paragraph {
            text: b"a\x07",
            style: 0,
            sprms: &IN_TABLE,
            runs: &[],
        },
        Word6Paragraph {
            text: b"b\x07",
            style: 0,
            sprms: &IN_TABLE,
            runs: &[],
        },
        Word6Paragraph {
            text: b"\x07",
            style: 0,
            sprms: &row,
            runs: &[],
        },
        paragraph(b"after\r"),
    ];
    let text = markdown(&file(&paragraphs, &styles, &[("Arial", 0)]));
    assert_eq!(text, "| a | b |\n| --- | --- |\n\nafter\n");
}

#[test]
fn word_6_wide_text_reads_as_is() {
    let styles = styles();
    let text: Vec<u8> = "Wide ünïcode\r"
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    let paragraphs = [Word6Paragraph {
        text: &text,
        style: 0,
        sprms: &[],
        runs: &[(5, &BOLD)],
    }];
    let mut wide = file(&paragraphs, &styles, &[("Arial", 0)]);
    wide.wide = true;
    assert_eq!(markdown(&wide), "Wide **ünïcode**\n");
}

#[test]
fn word_6_sections_keep_their_breaks() {
    let styles = styles();
    let paragraphs = [
        paragraph(b"one\r"),
        paragraph(b"two\x0C"),
        paragraph(b"three\r"),
    ];
    let mut sections = file(&paragraphs, &styles, &[("Arial", 0)]);
    let next_page: &[u8] = &[142, 2];
    let ends = [(8, next_page), (14, next_page)];
    sections.sections = &ends;
    let text = markdown(&sections);
    assert!(text.contains("two"), "{text}");
    assert!(text.contains("<!-- page 2 -->"), "{text}");
}

#[test]
fn word_6_headers_follow_the_flags_of_their_section() {
    let styles = styles();
    let paragraphs = [paragraph(b"body\r")];
    let mut headed = file(&paragraphs, &styles, &[("Arial", 0)]);
    headed.header = b"Odd header";
    let odd_header: &[u8] = &[153, 0x02];
    let ends = [(5, odd_header)];
    headed.sections = &ends;
    let text = markdown(&headed);
    assert_eq!(
        text,
        "<!-- header -->\n\nOdd header\n\n<!-- /header -->\n\nbody\n"
    );
    let footer: &[u8] = &[153, 0x08];
    let ends = [(5, footer)];
    headed.sections = &ends;
    let text = markdown(&headed);
    assert_eq!(
        text,
        "body\n\n<!-- footer -->\n\nOdd header\n\n<!-- /footer -->\n"
    );
}

#[test]
fn word_6_text_boxes_read_after_the_body() {
    let styles = styles();
    let paragraphs = [paragraph(b"body\r")];
    let mut boxed = file(&paragraphs, &styles, &[("Arial", 0)]);
    let boxes: [&[u8]; 2] = [b"first box\r", b"second box\r"];
    boxed.boxes = &boxes;
    assert_eq!(markdown(&boxed), "body\n\nfirst box\n\nsecond box\n");
}

#[test]
fn older_and_locked_word_6_files_are_refused() {
    let styles = styles();
    let paragraphs = [paragraph(b"x\r")];
    let mut word = word_6_stream(&file(&paragraphs, &styles, &[]));
    word[0x0A] = 0x00;
    word[0x0B] = 0x01;
    let error = crate::to_markdown(&compound_streams(&[("WordDocument", &word)])).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::CompoundFile);
    assert!(error.to_string().contains("password"), "{error}");
}

#[test]
fn damaged_word_6_files_never_panic() {
    let styles = styles();
    let paragraphs = [
        Word6Paragraph {
            text: b"Title\r",
            style: 1,
            sprms: &[],
            runs: &[],
        },
        Word6Paragraph {
            text: b"bold \xE9 text\r",
            style: 0,
            sprms: &IN_TABLE,
            runs: &[(2, &BOLD), (6, &[74, 3, 1, 0, 0xB3])],
        },
    ];
    let word = word_6_stream(&file(&paragraphs, &styles, &[("Arial", 0), ("Symbol", 2)]));
    let mut state = 0x2545_F491_4F6C_DD1Du64;
    for _ in 0..400 {
        let mut damaged = word.clone();
        for _ in 0..8 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let at = usize::try_from(state % u64::try_from(damaged.len()).unwrap()).unwrap();
            damaged[at] = u8::try_from(state >> 56).unwrap();
        }
        let _ = crate::to_markdown(&compound_streams(&[("WordDocument", &damaged)]));
    }
}

fn work_for(count: usize, text: &[u8], runs: &[(usize, &[u8])]) -> usize {
    let styles = styles();
    let paragraphs: Vec<Word6Paragraph<'_>> = (0..count)
        .map(|_| Word6Paragraph {
            text,
            style: 0,
            sprms: &IN_TABLE,
            runs,
        })
        .collect();
    let bytes = word_6(&file(&paragraphs, &styles, &[("Arial", 0), ("Symbol", 2)]));
    let before = super::super::tests::work();
    let _ = crate::to_markdown(&bytes);
    super::super::tests::work() - before
}

#[test]
fn word_6_reading_stays_linear() {
    let runs: &[(usize, &[u8])] = &[(1, &BOLD), (2, &[93, 1, 0]), (3, &[74, 3, 1, 0, 0xB3])];
    let small = work_for(200, b"abcd\x07", runs);
    let large = work_for(800, b"abcd\x07", runs);
    assert!(large <= 5 * small + 1000, "{small} {large}");
}

fn complex(word: &mut Vec<u8>, groups: &[&[u8]], modifier: u16) {
    let start = u32::from_le_bytes(word[0x18..0x1C].try_into().unwrap());
    let end = u32::from_le_bytes(word[0x1C..0x20].try_into().unwrap());
    let mut clx = Vec::new();
    for group in groups {
        clx.push(1);
        clx.extend_from_slice(&u16::try_from(group.len()).unwrap().to_le_bytes());
        clx.extend_from_slice(group);
    }
    clx.push(2);
    clx.extend_from_slice(&16u32.to_le_bytes());
    clx.extend_from_slice(&0u32.to_le_bytes());
    clx.extend_from_slice(&(end - start).to_le_bytes());
    clx.extend_from_slice(&[0, 0]);
    clx.extend_from_slice(&start.to_le_bytes());
    clx.extend_from_slice(&modifier.to_le_bytes());
    let at = u32::try_from(word.len()).unwrap();
    word[0x58 + 33 * 8..0x58 + 33 * 8 + 4].copy_from_slice(&at.to_le_bytes());
    word[0x58 + 33 * 8 + 4..0x58 + 33 * 8 + 8]
        .copy_from_slice(&u32::try_from(clx.len()).unwrap().to_le_bytes());
    word[0x0A] |= 0x04;
    word.extend(clx);
}

#[test]
fn word_6_piece_modifiers_apply() {
    let styles = styles();
    let paragraphs = [paragraph(b"Piece\r")];
    let source = file(&paragraphs, &styles, &[("Arial", 0)]);
    let mut word = word_6_stream(&source);
    complex(&mut word, &[], u16::from_le_bytes([86 << 1, 1]));
    let text = crate::to_markdown(&compound_streams(&[("WordDocument", &word)])).unwrap();
    assert_eq!(text, "*Piece*\n");
    let mut word = word_6_stream(&source);
    complex(&mut word, &[&[85, 1, 86, 1]], 1);
    let text = crate::to_markdown(&compound_streams(&[("WordDocument", &word)])).unwrap();
    assert_eq!(text, "***Piece***\n");
}

fn old_picture(metafile: &[u8]) -> Vec<u8> {
    let mut picture = vec![0u8; 0x3A];
    picture[4..6].copy_from_slice(&0x3Au16.to_le_bytes());
    picture[6..8].copy_from_slice(&8u16.to_le_bytes());
    picture.extend_from_slice(metafile);
    let length = u32::try_from(picture.len()).unwrap();
    picture[..4].copy_from_slice(&length.to_le_bytes());
    picture
}

fn with_old_pictures(text: &[u8], pictures: impl Fn(u32) -> (Vec<u32>, Vec<u8>)) -> Vec<u8> {
    let styles = styles();
    let build = |base: u32| {
        let (locations, bytes) = pictures(base);
        let all: Vec<Vec<u8>> = locations
            .iter()
            .map(|fc| {
                let mut sprms = vec![117, 1, 68, 4];
                sprms.extend_from_slice(&fc.to_le_bytes());
                sprms
            })
            .collect();
        let mut runs: Vec<(usize, &[u8])> = Vec::new();
        let mut at = 0;
        for (index, sprms) in all.iter().enumerate() {
            at = text[at..].iter().position(|&byte| byte == 1).unwrap() + at;
            runs.push((at, sprms));
            at += 1;
            if index + 1 == all.len() || text.get(at) != Some(&1) {
                runs.push((at, &[]));
            }
        }
        let paragraphs = [Word6Paragraph {
            text,
            style: 0,
            sprms: &[],
            runs: &runs,
        }];
        let mut word = word_6_stream(&file(&paragraphs, &styles, &[("Arial", 0)]));
        word.extend(bytes);
        word
    };
    let base = u32::try_from(build(0).len() - pictures(0).1.len()).unwrap();
    compound_streams(&[("WordDocument", &build(base))])
}

#[test]
fn word_6_pictures_read_from_the_main_stream() {
    let file = with_old_pictures(b"See \x01 here\r", |base| {
        (vec![base], old_picture(b"\x01\x00\x09\x00wmf"))
    });
    assert_eq!(crate::to_markdown(&file).unwrap(), "See ![]() here\n");
    let embedded =
        crate::to_markdown_with(&file, &crate::Options::default().embed_images(true)).unwrap();
    assert_eq!(
        embedded,
        "See ![][image-1] here\n\n[image-1]: data:image/wmf;base64,AQAJAHdtZg==\n"
    );
}

#[test]
fn word_6_pictures_that_overlap_copy_no_more_than_the_stream() {
    let count = |pictures: usize| -> (usize, usize) {
        let text = [vec![1u8; pictures], b"\r".to_vec()].concat();
        let file = with_old_pictures(&text, |base| {
            let end = 8 * pictures + 4096;
            let mut bytes = vec![0u8; end];
            let mut locations = Vec::new();
            for index in 0..pictures {
                let at = 8 * index;
                let length = u32::try_from(end - at).unwrap();
                bytes[at..at + 4].copy_from_slice(&length.to_le_bytes());
                bytes[at + 4..at + 6].copy_from_slice(&8u16.to_le_bytes());
                bytes[at + 6..at + 8].copy_from_slice(&8u16.to_le_bytes());
                locations.push(base + u32::try_from(at).unwrap());
            }
            (locations, bytes)
        });
        let before = super::super::tests::work();
        crate::to_markdown(&file).unwrap();
        (super::super::tests::work() - before, file.len())
    };
    for pictures in [200, 800] {
        let (work, size) = count(pictures);
        assert!(work <= 3 * size, "{pictures} {work} {size}");
    }
}

#[test]
fn many_tiny_word_6_pictures_rebuild_no_more_data_than_the_stream() {
    let pictures = 2000;
    let text = [vec![1u8; pictures], b"\r".to_vec()].concat();
    let file = with_old_pictures(&text, |base| {
        let mut bytes = Vec::new();
        let mut locations = Vec::new();
        for _ in 0..pictures {
            locations.push(base + u32::try_from(bytes.len()).unwrap());
            bytes.extend(old_picture(b"w"));
        }
        (locations, bytes)
    });
    let shown = crate::to_markdown(&file).unwrap();
    assert!(shown.contains("![]()"));
    let word = crate::cfb::stream(&file, "WordDocument", usize::MAX).unwrap();
    let upgraded = super::upgrade(&word).unwrap();
    assert!(
        upgraded.data.len() <= word.len(),
        "{} {}",
        upgraded.data.len(),
        word.len()
    );
}

#[test]
fn word_6_runs_that_fill_a_page_keep_their_formatting() {
    let styles = styles();
    let text = [b"ab".repeat(100), b"\r".to_vec()].concat();
    let runs: Vec<(usize, &[u8])> = (0..100)
        .flat_map(|index| [(2 * index + 1, &BOLD[..]), (2 * index + 2, &[][..])])
        .collect();
    let paragraphs = [Word6Paragraph {
        text: &text,
        style: 0,
        sprms: &[],
        runs: &runs,
    }];
    let text = markdown(&file(&paragraphs, &styles, &[("Arial", 0)]));
    assert_eq!(text, "a**b**".repeat(100) + "\n");
}
