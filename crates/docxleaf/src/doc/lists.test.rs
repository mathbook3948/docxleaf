use crate::doc::tests::IN_TABLE;
use crate::doc::tests::ROW_END;
use crate::doc::tests::body;
use crate::doc::tests::markdown;
use crate::doc::tests::styled;
use crate::doc::tests::styles;
use crate::fixture::word::WordLevel;
use crate::fixture::word::WordList;
use crate::fixture::word::WordParagraph;
use crate::fixture::word::word_97_with_lists;

fn listed<'s>(text: &'s str, sprms: &'s [u8]) -> WordParagraph<'s> {
    styled(text, 0, sprms)
}

#[test]
fn lists_show_their_labels_and_nest_by_level() {
    let numbers = [
        WordLevel {
            format: 0,
            start: 1,
            text: "\u{0}.",
            indent: 720,
        },
        WordLevel {
            format: 4,
            start: 1,
            text: "\u{0}.\u{1})",
            indent: 1440,
        },
    ];
    let bullets = [WordLevel {
        format: 0x17,
        start: 1,
        text: "\u{f0b7}",
        indent: 720,
    }];
    let lists = [
        WordList {
            id: 7,
            levels: &numbers,
            starts: &[],
        },
        WordList {
            id: 9,
            levels: &bullets,
            starts: &[],
        },
        WordList {
            id: 7,
            levels: &numbers,
            starts: &[(0, 5)],
        },
    ];
    let first = [0x0B, 0x46, 1, 0, 0x0A, 0x26, 0];
    let nested = [0x0B, 0x46, 1, 0, 0x0A, 0x26, 1];
    let bullet = [0x0B, 0x46, 2, 0];
    let restarted = [0x0B, 0x46, 3, 0, 0x0A, 0x26, 0];
    let negative = [0x0B, 0x46, 0xFE, 0xFF, 0x0A, 0x26, 0];
    let skipped = [0x0B, 0x46, 1, 0, 0x0A, 0x26, 0x0C];
    let paragraphs = [
        listed("One\r", &first),
        listed("Inner\r", &nested),
        listed("Two\r", &first),
        body("Between\r"),
        listed("Dot\r", &bullet),
        listed("Five\r", &restarted),
        listed("Again\r", &negative),
        listed("Plain\r", &skipped),
    ];
    let file = word_97_with_lists(&paragraphs, &styles(), &[], &lists);
    assert_eq!(
        crate::to_markdown(&file).unwrap(),
        "1. One\n   - 1.a) Inner\n2. Two\n\nBetween\n\n- Dot\n5. Five\n- Again\n\nPlain\n"
    );
}

#[test]
fn control_characters_in_a_label_are_dropped() {
    let levels = [WordLevel {
        format: 0,
        start: 1,
        text: "\u{0}\u{e}\u{1f}.",
        indent: 720,
    }];
    let lists = [WordList {
        id: 7,
        levels: &levels,
        starts: &[],
    }];
    let paragraphs = [listed("One\r", &[0x0B, 0x46, 1, 0, 0x0A, 0x26, 0])];
    let file = word_97_with_lists(&paragraphs, &styles(), &[], &lists);
    assert_eq!(crate::to_markdown(&file).unwrap(), "1. One\n");
}

#[test]
fn a_style_applied_after_a_tracked_change_clears_the_old_list() {
    let levels = [WordLevel {
        format: 0,
        start: 1,
        text: "\u{0}.",
        indent: 720,
    }];
    let lists = [WordList {
        id: 7,
        levels: &levels,
        starts: &[],
    }];
    let tracked = [
        0x0A, 0x26, 0, 0x0B, 0x46, 1, 0, 0x64, 0x26, 1, 0x00, 0x46, 0, 0,
    ];
    let paragraphs = [
        listed("One\r", &[0x0B, 0x46, 1, 0, 0x0A, 0x26, 0]),
        listed("Plain now\r", &tracked),
    ];
    let file = word_97_with_lists(&paragraphs, &styles(), &[], &lists);
    assert_eq!(crate::to_markdown(&file).unwrap(), "1. One\n\nPlain now\n");
}

#[test]
fn a_style_applied_after_a_tracked_change_keeps_the_table() {
    let mut cell = IN_TABLE.to_vec();
    cell.extend_from_slice(&[0x64, 0x26, 1, 0x00, 0x46, 0, 0]);
    let text = markdown(&[styled("a\u{7}", 0, &cell), styled("\u{7}", 0, &ROW_END)]);
    assert_eq!(text, "| a |\n| --- |\n");
}
