use crate::doc::read;
use crate::doc::tests::equation_native;
use crate::doc::tests::formatted;
use crate::doc::tests::object_run;
use crate::doc::tests::styles;
use crate::doc::tests::work;
use crate::fixture::compound::compound_streams;
use crate::fixture::word::word_streams;
use crate::limits::Limits;

#[test]
fn equation_objects_read_as_latex() {
    let text = "Area \u{13} EMBED Equation.3 \u{14}\u{1}\u{15} and \u{13} EMBED Equation.3 \u{14}again\u{15} and \u{13} EMBED Paint \u{14}paint\u{15}\r";
    let first = text.find('\u{14}').unwrap();
    let units = |end: usize| text[..end].encode_utf16().count();
    let separators: Vec<usize> = text
        .match_indices('\u{14}')
        .map(|(at, _)| units(at))
        .collect();
    assert_eq!(units(first), separators[0]);
    let equation = object_run(7);
    let other = object_run(9);
    let runs: [(usize, &[u8]); 6] = [
        (separators[0], &equation),
        (separators[0] + 1, &[]),
        (separators[1], &equation),
        (separators[1] + 1, &[]),
        (separators[2], &other),
        (separators[2] + 1, &[]),
    ];
    let (word, table) = word_streams(&[formatted(text, 0, &runs)], &styles(), &[]);
    let native = equation_native();
    let file = compound_streams(&[
        ("WordDocument", &word),
        ("1Table", &table),
        ("ObjectPool/_7/Equation Native", &native),
        ("ObjectPool/_9/\u{1}Ole", &[0; 20]),
    ]);
    assert_eq!(
        crate::to_markdown(&file).unwrap(),
        "Area $x^{2}$ and $x^{2}$ and paint\n"
    );
}

#[test]
fn equation_editor_1_objects_read_as_latex() {
    let text =
        "F \u{13} EMBED Equation \u{14}\u{1}\u{15} and \u{13} EMBED Paint \u{14}\u{1}\u{15}\r";
    let units = |end: usize| text[..end].encode_utf16().count();
    let separators: Vec<usize> = text
        .match_indices('\u{14}')
        .map(|(at, _)| units(at))
        .collect();
    let equation = object_run(7);
    let other = object_run(9);
    let runs: [(usize, &[u8]); 4] = [
        (separators[0], &equation),
        (separators[0] + 1, &[]),
        (separators[1], &other),
        (separators[1] + 1, &[]),
    ];
    let (word, table) = word_streams(&[formatted(text, 0, &runs)], &styles(), &[]);
    let program = |name: &[u8]| {
        let mut bytes = u32::try_from(name.len() + 1)
            .unwrap()
            .to_le_bytes()
            .to_vec();
        bytes.extend_from_slice(name);
        bytes.push(0);
        bytes
    };
    let body = [2, 0, 1, 1, 0, 10, 1, 0x12, 0x83, b'x', 2, 0x84, b'q', 0, 0];
    let mut native = u32::try_from(body.len()).unwrap().to_le_bytes().to_vec();
    native.extend_from_slice(&body);
    let file = compound_streams(&[
        ("WordDocument", &word),
        ("1Table", &table),
        ("ObjectPool/_7/\u{1}Ole10FmtProgID", &program(b"Equation")),
        ("ObjectPool/_7/\u{1}Ole10Native", &native),
        ("ObjectPool/_9/\u{1}Ole10FmtProgID", &program(b"PBrush")),
        ("ObjectPool/_9/\u{1}Ole10Native", &native),
    ]);
    assert_eq!(crate::to_markdown(&file).unwrap(), "F $x\\theta$ and\n");
}

#[test]
fn equations_in_hidden_or_deleted_text_stay_hidden() {
    let with = |extra: &[u8]| -> String {
        let text = "A \u{13} EMBED Equation.3 \u{14}\u{1}\u{15} B \u{13} EMBED Equation.3 \u{14}\u{1}\u{15}\r";
        let first = text.find('\u{14}').unwrap();
        let second = text.rfind('\u{14}').unwrap();
        let mut hidden = object_run(7);
        hidden.extend_from_slice(extra);
        let shown = object_run(7);
        let runs: [(usize, &[u8]); 4] = [
            (2, &hidden),
            (first + 1, &hidden),
            (first + 4, &[]),
            (second, &shown),
        ];
        let (word, table) = word_streams(&[formatted(text, 0, &runs)], &styles(), &[]);
        let native = equation_native();
        let file = compound_streams(&[
            ("WordDocument", &word),
            ("1Table", &table),
            ("ObjectPool/_7/Equation Native", &native),
        ]);
        crate::to_markdown(&file).unwrap()
    };
    assert_eq!(with(&[0x3C, 0x08, 1]), "A B $x^{2}$\n");
    assert_eq!(with(&[0x00, 0x08, 1]), "A B $x^{2}$\n");
}

#[test]
fn many_objects_stay_linear() {
    let work_for = |count: usize| -> usize {
        let text = "\u{13} EMBED Equation.3 \u{14}x\u{15}".repeat(count) + "\r";
        let run = object_run(7);
        let runs: Vec<(usize, &[u8])> = (0..count)
            .flat_map(|index| [(index * 22 + 19, &run[..]), (index * 22 + 20, &[][..])])
            .collect();
        let (word, table) = word_streams(&[formatted(&text, 0, &runs)], &styles(), &[]);
        let native = equation_native();
        let file = compound_streams(&[
            ("WordDocument", &word),
            ("1Table", &table),
            ("ObjectPool/_7/Equation Native", &native),
        ]);
        let before = work();
        let document = read(&file, &Limits::default(), false).unwrap();
        let _ = crate::markdown::render(&document);
        work() - before
    };
    let small = work_for(200);
    let large = work_for(800);
    assert!(large <= 5 * small + 1000, "{small} {large}");
}

#[test]
fn a_long_equation_repeated_stops_at_the_object_budget() {
    let mut body = vec![5, 1, 0, 6, 9];
    body.extend_from_slice(b"DSMT6\0");
    body.extend_from_slice(&[0, 1, 0]);
    body.extend([2, 0, 0x83, b'a', 0].repeat(4000));
    body.extend_from_slice(&[0, 0]);
    let mut native = vec![0u8; 28];
    native[0] = 28;
    native[8..12].copy_from_slice(&u32::try_from(body.len()).unwrap().to_le_bytes());
    native.extend(body);
    let count = 2000;
    let text = "\u{13} EMBED Equation.3 \u{14}x\u{15}".repeat(count) + "\r";
    let run = object_run(7);
    let runs: Vec<(usize, &[u8])> = (0..count)
        .flat_map(|index| [(index * 22 + 19, &run[..]), (index * 22 + 20, &[][..])])
        .collect();
    let (word, table) = word_streams(&[formatted(&text, 0, &runs)], &styles(), &[]);
    let file = compound_streams(&[
        ("WordDocument", &word),
        ("1Table", &table),
        ("ObjectPool/_7/Equation Native", &native),
    ]);
    let markdown = crate::to_markdown(&file).unwrap();
    assert!(markdown.contains(&"a".repeat(4000)));
    assert!(
        markdown.len() <= 2 * file.len(),
        "{} {}",
        markdown.len(),
        file.len()
    );
}

#[test]
fn objects_outside_fields_show_their_equation_or_saved_picture() {
    let text = "A \u{1} B \u{1} C \u{1}\r";
    let objects: Vec<usize> = text
        .encode_utf16()
        .enumerate()
        .filter(|(_, unit)| *unit == 1)
        .map(|(at, _)| at)
        .collect();
    let (equation, drawn, missing) = (object_run(7), object_run(8), object_run(9));
    let runs: [(usize, &[u8]); 6] = [
        (objects[0], &equation),
        (objects[0] + 1, &[]),
        (objects[1], &drawn),
        (objects[1] + 1, &[]),
        (objects[2], &missing),
        (objects[2] + 1, &[]),
    ];
    let (word, table) = word_streams(&[formatted(text, 0, &runs)], &styles(), &[]);
    let native = equation_native();
    let mut metafile = vec![8, 0, 0, 0, 0, 0, 0, 0];
    metafile.extend_from_slice(&[1, 0, 9, 0, 0, 3]);
    let file = compound_streams(&[
        ("WordDocument", &word),
        ("1Table", &table),
        ("ObjectPool/_7/Equation Native", &native),
        ("ObjectPool/_8/\u{3}META", &metafile),
    ]);
    assert_eq!(
        crate::to_markdown(&file).unwrap(),
        "A $x^{2}$ B ![]() C ![]()\n"
    );
    let embedded =
        crate::to_markdown_with(&file, &crate::Options::default().embed_images(true)).unwrap();
    assert_eq!(
        embedded,
        "A $x^{2}$ B ![][image-1] C ![]()\n\n[image-1]: data:image/wmf;base64,AQAJAAAD\n"
    );
    let mut broken = vec![8, 0, 0, 0, 0, 0, 0, 0];
    broken.extend_from_slice(b"WMF!");
    let file = compound_streams(&[
        ("WordDocument", &word),
        ("1Table", &table),
        ("ObjectPool/_7/Equation Native", &native),
        ("ObjectPool/_8/\u{3}META", &broken),
    ]);
    let embedded =
        crate::to_markdown_with(&file, &crate::Options::default().embed_images(true)).unwrap();
    assert_eq!(embedded, "A $x^{2}$ B ![]() C ![]()\n");
}
