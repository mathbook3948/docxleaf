use crate::doc::read;
use crate::doc::tests::Shapes;
use crate::doc::tests::Stories;
use crate::doc::tests::blip_entry;
use crate::doc::tests::described_shape;
use crate::doc::tests::equation_native;
use crate::doc::tests::object_run;
use crate::doc::tests::place_shapes;
use crate::doc::tests::png_blip;
use crate::doc::tests::point_at;
use crate::doc::tests::record;
use crate::doc::tests::shape;
use crate::doc::tests::story_streams;
use crate::doc::tests::work;
use crate::fixture::compound::compound_streams;
use crate::fixture::word::word_file;
use crate::limits::Limits;

fn place_drawing(word: &mut [u8], table: &mut Vec<u8>, mut children: Vec<u8>, groups: &[&[u32]]) {
    for group in groups {
        let members: Vec<u8> = group.iter().flat_map(|id| shape(*id)).collect();
        children.extend(record(0x0F, 0xF003, &members));
    }
    let mut drawings = record(0x0F, 0xF000, &[]);
    drawings.push(0);
    drawings.extend(record(0x0F, 0xF002, &record(0x0F, 0xF003, &children)));
    point_at(word, table, 100, &drawings);
}

fn with_text_boxes(
    main: &str,
    boxes: &[(u32, &str)],
    anchors: &[(u32, u32)],
    groups: &[&[u32]],
) -> Vec<u8> {
    let texts: Vec<&str> = boxes.iter().map(|(_, text)| *text).collect();
    let (mut word, mut table) = story_streams(&Stories {
        main,
        boxes: &texts,
        ..Stories::default()
    });
    let shapes = Shapes {
        texts: 112,
        anchors_at: 80,
        boxes,
        anchors,
    };
    place_shapes(&mut word, &mut table, &shapes);
    place_drawing(&mut word, &mut table, shape(1024), groups);
    word_file(&word, &table)
}

#[test]
fn text_boxes_follow_the_paragraph_of_their_shape() {
    let file = with_text_boxes(
        "Before\u{8}after\r\u{8}Grouped\rLast\r",
        &[
            (2001, "In a group\r"),
            (1025, "Boxed\r"),
            (9999, "Unanchored\r"),
        ],
        &[(6, 1025), (13, 2000), (14, 1025)],
        &[&[2000, 2001]],
    );
    assert_eq!(
        crate::to_markdown(&file).unwrap(),
        "Beforeafter\n\nBoxed\n\nGrouped\n\nIn a group\n\nLast\n\nUnanchored\n"
    );
}

#[test]
fn an_ole_shape_whose_story_shows_the_object_drops_its_preview() {
    let equation = "\u{13} EMBED Equation.3 \u{14}\u{1}\u{15}\r";
    let object = object_run(7);
    let runs: [(usize, &[u8]); 2] = [(19, &object), (20, &[])];
    let boxes = [(1025, equation), (1026, "Caption\r"), (1027, "Label\r")];
    let texts: Vec<&str> = boxes.iter().map(|(_, text)| *text).collect();
    let (mut word, mut table) = story_streams(&Stories {
        main: "A\u{8}B\u{8}C\u{8}\r",
        boxes: &texts,
        first_box_runs: &runs,
        ..Stories::default()
    });
    let shapes = Shapes {
        texts: 112,
        anchors_at: 80,
        boxes: &boxes,
        anchors: &[(1, 1025), (3, 1026), (5, 1027)],
    };
    place_shapes(&mut word, &mut table, &shapes);
    let picture_shape = |id: u32, flags: u32| {
        let mut body = described_shape(id, Some(1), "");
        let fsp_flags = 8 + 8 + 4;
        body[fsp_flags..fsp_flags + 4].copy_from_slice(&flags.to_le_bytes());
        body
    };
    let store = record(0x0F | (1 << 4), 0xF001, &blip_entry(&png_blip()));
    let mut drawings = record(0x0F, 0xF000, &store);
    drawings.push(0);
    let mut children = picture_shape(1025, 0x0A10);
    children.extend(picture_shape(1026, 0x0A00));
    children.extend(picture_shape(1027, 0x0A10));
    drawings.extend(record(0x0F, 0xF002, &record(0x0F, 0xF003, &children)));
    point_at(&mut word, &mut table, 100, &drawings);
    let native = equation_native();
    let file = compound_streams(&[
        ("WordDocument", &word),
        ("1Table", &table),
        ("ObjectPool/_7/Equation Native", &native),
    ]);
    assert_eq!(
        crate::to_markdown(&file).unwrap(),
        "AB![]()C![]()\n\n$x^{2}$\n\nCaption\n\nLabel\n"
    );
}

#[test]
fn many_shape_anchors_stay_linear() {
    let work_for = |count: usize| -> usize {
        let main = "\u{8}".repeat(count) + "\r";
        let anchors: Vec<(u32, u32)> = (0..count)
            .map(|index| (u32::try_from(index).unwrap(), 1025))
            .collect();
        let groups: Vec<u32> = (0..u32::try_from(count).unwrap())
            .map(|id| 3000 + id)
            .collect();
        let file = with_text_boxes(&main, &[(1025, "Box\r")], &anchors, &[&groups]);
        let before = work();
        let document = read(&file, &Limits::default(), false).unwrap();
        let _ = crate::markdown::render(&document);
        work() - before
    };
    let small = work_for(500);
    let large = work_for(2000);
    assert!(large <= 5 * small + 1000, "{small} {large}");
}

#[test]
fn text_box_ranges_that_go_back_share_no_text() {
    let count = 400u32;
    let long = "long words ".repeat(400) + "\r";
    let mut boxes: Vec<(u32, &str)> = (0..count).map(|index| (1025 + index, "b\r")).collect();
    boxes[0].1 = &long;
    let anchors: Vec<(u32, u32)> = (0..count).map(|index| (index, 1025 + index)).collect();
    let main = "\u{8}".repeat(400) + "\r";
    let mut file = with_text_boxes(&main, &boxes, &anchors, &[]);
    let length = |text: &str| u32::try_from(text.encode_utf16().count()).unwrap();
    let mut starts = vec![0u32];
    for (_, text) in &boxes {
        starts.push(starts.last().unwrap() + length(text));
    }
    starts.push(starts.last().unwrap() + 1);
    let total = starts[boxes.len()];
    let honest: Vec<u8> = starts.iter().flat_map(|cp| cp.to_le_bytes()).collect();
    let hostile: Vec<u8> = (0..starts.len())
        .map(|index| if index % 2 == 0 { 0 } else { total })
        .flat_map(u32::to_le_bytes)
        .collect();
    let at = file
        .windows(honest.len())
        .position(|window| window == honest.as_slice())
        .unwrap();
    file[at..at + honest.len()].copy_from_slice(&hostile);
    let output = crate::to_markdown(&file).unwrap().len();
    assert!(output <= 2 * file.len(), "{output} {}", file.len());
}

fn word_art_shape(id: u32, text: &str) -> Vec<u8> {
    let mut fsp = id.to_le_bytes().to_vec();
    fsp.extend_from_slice(&[0; 4]);
    let text: Vec<u8> = text
        .encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect();
    let mut table = 0x80C0u16.to_le_bytes().to_vec();
    table.extend_from_slice(&u32::try_from(text.len()).unwrap().to_le_bytes());
    table.extend(text);
    let mut body = record(0x02, 0xF00A, &fsp);
    body.extend(record(0x03 | (1 << 4), 0xF00B, &table));
    record(0x0F, 0xF004, &body)
}

const HEADER_BOXES: [(u32, &str); 3] = [
    (2001, "First box\r"),
    (2002, "Second box\r"),
    (2003, "Lost box\r"),
];

fn with_header_shapes(headers: &[&str], anchors: &[(u32, u32)], art: &str) -> Vec<u8> {
    let texts: Vec<&str> = HEADER_BOXES.iter().map(|(_, text)| *text).collect();
    let title_page: &[u8] = &[0x0A, 0x30, 1];
    let (mut word, mut table) = story_streams(&Stories {
        main: "Body\u{c}Next\r",
        headers,
        header_boxes: &texts,
        sections: &[(10, title_page)],
        ..Stories::default()
    });
    let shapes = Shapes {
        texts: 116,
        anchors_at: 82,
        boxes: &HEADER_BOXES,
        anchors,
    };
    place_shapes(&mut word, &mut table, &shapes);
    let art = word_art_shape(3000, art);
    place_drawing(&mut word, &mut table, art, &[&[2000, 2001, 2002]]);
    word_file(&word, &table)
}

#[test]
fn header_shapes_show_in_their_header() {
    let mut headers = vec![""; 6];
    headers.extend(["", "Head\u{8}\u{8}\r", "", "", "Title\u{8}\r", ""]);
    let file = with_header_shapes(&headers, &[(4, 2000), (5, 3000), (12, 2000)], " DRAFT ");
    assert_eq!(
        crate::to_markdown(&file).unwrap(),
        "<!-- page 1 -->\n\n<!-- header -->\n\nTitle\n\n<!-- /header -->\n\nBody\n\n\
         <!-- page 2 -->\n\n<!-- header -->\n\nHead\n\nFirst box\n\nSecond box\n\nDRAFT\n\n\
         <!-- /header -->\n\nNext\n\nLost box\n"
    );
}

#[test]
fn one_word_art_named_many_times_stays_linear() {
    let count = 2000;
    let main = "\u{8}".repeat(count) + "\r";
    let (mut word, mut table) = story_streams(&Stories {
        main: &main,
        ..Stories::default()
    });
    let anchors: Vec<(u32, u32)> = (0..count)
        .map(|index| (u32::try_from(index).unwrap(), 3000))
        .collect();
    let shapes = Shapes {
        texts: 112,
        anchors_at: 80,
        boxes: &[],
        anchors: &anchors,
    };
    place_shapes(&mut word, &mut table, &shapes);
    let art = word_art_shape(3000, &"w".repeat(4000));
    place_drawing(&mut word, &mut table, art, &[]);
    let file = word_file(&word, &table);
    let output = crate::to_markdown(&file).unwrap().len();
    assert!(output <= 2 * file.len(), "{output} {}", file.len());
}

#[test]
fn every_text_box_of_a_group_follows_its_anchor() {
    let file = with_text_boxes(
        "Before\u{8}after\rLast\r",
        &[(2001, "First box\r"), (2002, "Second box\r")],
        &[(6, 2000)],
        &[&[2000, 2001, 2002]],
    );
    assert_eq!(
        crate::to_markdown(&file).unwrap(),
        "Beforeafter\n\nFirst box\n\nSecond box\n\nLast\n"
    );
}

#[test]
fn a_text_box_anchored_in_hidden_text_stays_hidden() {
    let file = with_text_boxes(
        "A\u{13} SET x \u{8}\u{14}\u{15}b\rLast\r",
        &[(1025, "Secret box\r")],
        &[(8, 1025)],
        &[],
    );
    assert_eq!(crate::to_markdown(&file).unwrap(), "Ab\n\nLast\n");
}

#[test]
fn many_anchors_to_a_group_of_many_boxes_stay_linear() {
    let count = |boxes: u32| -> usize {
        let main = format!("{}\r", "\u{8}".repeat(boxes as usize));
        let boxes_of: Vec<(u32, &str)> = (0..boxes).map(|index| (3000 + index, "b\r")).collect();
        let anchors: Vec<(u32, u32)> = (0..boxes).map(|index| (index, 2000)).collect();
        let mut group = vec![2000u32];
        group.extend((0..boxes).map(|index| 3000 + index));
        let file = with_text_boxes(&main, &boxes_of, &anchors, &[&group]);
        let before = work();
        crate::to_markdown(&file).unwrap();
        work() - before
    };
    let small = count(500);
    let large = count(2000);
    assert!(large <= 5 * small, "{small} {large}");
}
