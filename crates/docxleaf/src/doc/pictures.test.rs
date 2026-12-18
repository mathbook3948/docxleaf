use crate::doc::tests::Shapes;
use crate::doc::tests::Stories;
use crate::doc::tests::blip_entry;
use crate::doc::tests::body;
use crate::doc::tests::described_shape;
use crate::doc::tests::formatted;
use crate::doc::tests::picture_run;
use crate::doc::tests::place_shapes;
use crate::doc::tests::png_blip;
use crate::doc::tests::point_at;
use crate::doc::tests::record;
use crate::doc::tests::shape;
use crate::doc::tests::story_streams;
use crate::doc::tests::with_pictures;
use crate::doc::tests::work;
use crate::fixture::word::word_file;
use crate::limits::Limits;

fn inline_picture(alt: &str) -> Vec<u8> {
    let mut rest = described_shape(1, None, alt);
    rest.extend(blip_entry(&png_blip()));
    let mut picture = vec![0u8; 0x44];
    picture[4..6].copy_from_slice(&0x44u16.to_le_bytes());
    picture.extend(rest);
    let length = u32::try_from(picture.len()).unwrap();
    picture[..4].copy_from_slice(&length.to_le_bytes());
    picture
}

#[test]
fn pictures_show_with_their_alternative_text() {
    let mut data = vec![0u8; 16];
    data.extend(inline_picture("A cat"));
    let run = picture_run(16);
    let runs: [(usize, &[u8]); 2] = [(4, &run), (5, &[])];
    let paragraphs = [formatted("See \u{1} here\r", 0, &runs), body("Then\u{8}\r")];
    let file = with_pictures(&paragraphs, &data, Some((15, "A dog")));
    assert_eq!(
        crate::to_markdown(&file).unwrap(),
        "See ![A cat]() here\n\nThen![A dog]()\n"
    );
    let embedded =
        crate::to_markdown_with(&file, &crate::Options::default().embed_images(true)).unwrap();
    assert_eq!(
        embedded,
        "See ![A cat][image-1] here\n\nThen![A dog][image-2]\n\n\
         [image-1]: data:image/png;base64,iVBORw0KGgpmYWtl\n\
         [image-2]: data:image/png;base64,iVBORw0KGgpmYWtl\n"
    );
}

#[test]
fn one_picture_named_many_times_stays_linear() {
    let alt = "a".repeat(2000);
    let picture = inline_picture(&alt);
    let run = picture_run(0);
    for count in [500usize, 2000] {
        let text = "\u{1}".repeat(count) + "\r";
        let runs: [(usize, &[u8]); 1] = [(0, &run)];
        let file = with_pictures(&[formatted(&text, 0, &runs)], &picture, None);
        let markdown = crate::to_markdown(&file).unwrap();
        assert!(
            markdown.len() <= 2 * file.len(),
            "{} {}",
            markdown.len(),
            file.len()
        );
    }
}

#[test]
fn pictures_inside_a_group_show_once_where_the_group_is_anchored() {
    let (mut word, mut table) = story_streams(&Stories {
        main: "Group\u{8}\rAgain\u{8}\r",
        ..Stories::default()
    });
    let shapes = Shapes {
        texts: 112,
        anchors_at: 80,
        boxes: &[],
        anchors: &[(5, 2000), (12, 2000)],
    };
    place_shapes(&mut word, &mut table, &shapes);
    let store = record(0x0F | (1 << 4), 0xF001, &blip_entry(&png_blip()));
    let mut drawings = record(0x0F, 0xF000, &store);
    drawings.push(0);
    let mut members = described_shape(2000, None, "");
    members.extend(described_shape(2001, Some(1), "First"));
    members.extend(described_shape(2002, Some(1), "Second"));
    let mut children = shape(1024);
    children.extend(record(0x0F, 0xF003, &members));
    drawings.extend(record(0x0F, 0xF002, &record(0x0F, 0xF003, &children)));
    point_at(&mut word, &mut table, 100, &drawings);
    let file = word_file(&word, &table);
    assert_eq!(
        crate::to_markdown(&file).unwrap(),
        "Group![First]()![Second]()\n\nAgain\n"
    );
}

fn nested_groups(depth: usize, siblings: usize, next: &mut u32) -> Vec<u8> {
    let mut members = Vec::new();
    for _ in 0..=siblings {
        members.extend(shape(*next));
        *next += 1;
    }
    if depth > 0 {
        members.extend(nested_groups(depth - 1, siblings, next));
    }
    record(0x0F, 0xF003, &members)
}

#[test]
fn deep_and_wide_shape_groups_stay_linear() {
    let work_for = |depth: usize, siblings: usize| -> usize {
        let (mut word, mut table) = story_streams(&Stories {
            main: "Group\u{8}\r",
            ..Stories::default()
        });
        let shapes = Shapes {
            texts: 112,
            anchors_at: 80,
            boxes: &[],
            anchors: &[(5, 2000)],
        };
        place_shapes(&mut word, &mut table, &shapes);
        let mut next = 2000;
        let mut children = shape(1024);
        for _ in 0..siblings {
            children.extend(nested_groups(depth, siblings, &mut next));
        }
        let mut drawings = record(0x0F, 0xF000, &[]);
        drawings.push(0);
        drawings.extend(record(0x0F, 0xF002, &record(0x0F, 0xF003, &children)));
        point_at(&mut word, &mut table, 100, &drawings);
        let file = word_file(&word, &table);
        let before = work();
        let _ = crate::to_markdown(&file).unwrap();
        work() - before
    };
    let small = work_for(30, 10);
    let large = work_for(30, 20);
    assert!(large <= 5 * small + 1000, "{small} {large}");
    let shallow = work_for(15, 10);
    let deep = work_for(60, 10);
    assert!(deep <= 5 * shallow + 1000, "{shallow} {deep}");
}

fn metafile_bomb(zeros: usize, claimed: u32) -> Vec<u8> {
    let raw = miniz_oxide::deflate::compress_to_vec_zlib(&vec![0u8; zeros], 10);
    let mut body = vec![0u8; 16 + 34];
    body[16..20].copy_from_slice(&claimed.to_le_bytes());
    body.extend(raw);
    let blip = record(0x3D40, 0xF01A, &body);
    let mut picture = vec![0u8; 0x44];
    picture[4..6].copy_from_slice(&0x44u16.to_le_bytes());
    picture.extend(blip_entry(&blip));
    let length = u32::try_from(picture.len()).unwrap();
    picture[..4].copy_from_slice(&length.to_le_bytes());
    picture
}

#[test]
fn pictures_inflate_no_more_than_the_byte_limit_in_all() {
    let bomb = metafile_bomb(8 << 20, 1 << 20);
    let limit: u64 = 6 << 20;
    let mut data = Vec::new();
    let mut runs = Vec::new();
    let mut text = String::new();
    for index in 0..16 {
        runs.push((index, picture_run(u32::try_from(data.len()).unwrap())));
        data.extend_from_slice(&bomb);
        text.push('\u{1}');
    }
    text.push('\r');
    let runs: Vec<(usize, &[u8])> = runs.iter().map(|(at, run)| (*at, run.as_slice())).collect();
    let file = with_pictures(&[formatted(&text, 0, &runs)], &data, None);
    let limits = Limits {
        max_total_bytes: limit,
        ..Limits::default()
    };
    let options = crate::Options::default().embed_images(true).limits(limits);
    let before = work();
    let _ = crate::to_markdown_with(&file, &options);
    let inflated = u64::try_from(work() - before).unwrap();
    assert!(inflated <= limit, "{inflated}");
}
