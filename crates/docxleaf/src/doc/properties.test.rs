use crate::doc::read;
use crate::doc::tests::IN_TABLE;
use crate::doc::tests::ROW_END;
use crate::doc::tests::styled;
use crate::doc::tests::with_pictures;
use crate::doc::tests::work;
use crate::fixture::word::WordParagraph;
use crate::limits::Limits;

fn huge(offset: u32) -> Vec<u8> {
    let mut sprms = vec![0x46, 0x66];
    sprms.extend_from_slice(&offset.to_le_bytes());
    sprms
}

#[test]
fn large_paragraph_properties_read_from_the_data_stream() {
    let mut data = vec![0u8; 6];
    data.extend_from_slice(&u16::try_from(ROW_END.len()).unwrap().to_le_bytes());
    data.extend_from_slice(&ROW_END);
    let row_end = huge(6);
    let paragraphs = [
        styled("a\u{7}", 0, &IN_TABLE),
        styled("b\u{7}", 0, &IN_TABLE),
        styled("\u{7}", 0, &row_end),
        styled("c\u{7}", 0, &IN_TABLE),
        styled("d\u{7}", 0, &IN_TABLE),
        styled("\u{7}", 0, &ROW_END),
    ];
    let file = with_pictures(&paragraphs, &data, None);
    assert_eq!(
        crate::to_markdown(&file).unwrap(),
        "| a | b |\n| --- | --- |\n| c | d |\n"
    );
}

#[test]
fn large_paragraph_properties_keep_the_style_of_each_paragraph() {
    let mut data = vec![0u8; 6];
    data.extend_from_slice(&[3, 0, 0x03, 0x24, 1]);
    data.extend_from_slice(&[0xFF, 0xFF, 0x0A, 0x26, 0]);
    let shared = huge(6);
    let negative = huge(11);
    let paragraphs = [
        styled("Head\r", 1, &shared),
        styled("Body\r", 0, &shared),
        styled("Odd\r", 1, &negative),
    ];
    let file = with_pictures(&paragraphs, &data, None);
    assert_eq!(
        crate::to_markdown(&file).unwrap(),
        "# Head\n\nBody\n\nOdd\n"
    );
}

#[test]
fn large_paragraph_properties_cost_no_more_than_the_data_stream() {
    let count = |paragraphs: usize| -> (usize, usize) {
        let data: Vec<u8> = IN_TABLE.repeat(paragraphs * 10);
        let pointers: Vec<Vec<u8>> = (0..paragraphs)
            .map(|offset| huge(u32::try_from(offset).unwrap()))
            .collect();
        let shown: Vec<WordParagraph<'_>> = pointers
            .iter()
            .map(|sprms| styled("x\r", 0, sprms))
            .collect();
        let file = with_pictures(&shown, &data, None);
        let before = work();
        let document = read(&file, &Limits::default(), false).unwrap();
        let _ = crate::markdown::render(&document);
        (work() - before, file.len())
    };
    for paragraphs in [200, 800] {
        let (work, size) = count(paragraphs);
        assert!(work <= 2 * size, "{paragraphs} {work} {size}");
    }
}
