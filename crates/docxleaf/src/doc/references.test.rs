use crate::doc::read;
use crate::doc::tests::Stories;
use crate::doc::tests::with_stories;
use crate::doc::tests::work;
use crate::limits::Limits;

fn with_notes(main: &str, footnotes: &[&str], endnotes: &[&str]) -> Vec<u8> {
    with_stories(&Stories {
        main,
        footnotes,
        endnotes,
        ..Stories::default()
    })
}

#[test]
fn notes_follow_their_references() {
    let file = with_notes(
        "Text\u{2} more\u{2}.\r",
        &["\u{2} Foot note\r"],
        &["\u{2} End note\r"],
    );
    assert_eq!(
        crate::to_markdown(&file).unwrap(),
        "Text[^1] more[^2].\n\n[^1]: Foot note\n[^2]: End note\n"
    );
}

#[test]
fn a_hidden_reference_leaves_its_note_out() {
    let file = with_notes(
        "A\u{13}\u{2}\u{14}B\u{15}\u{2}\r",
        &["\u{2} First\r", "\u{2} Second\r"],
        &[],
    );
    assert_eq!(
        crate::to_markdown(&file).unwrap(),
        "AB[^1]\n\n[^1]: Second\n"
    );
}

#[test]
fn many_notes_stay_linear() {
    let work_for = |count: usize| -> usize {
        let main = "x\u{2}".repeat(count) + "\r";
        let notes = vec!["\u{2} n\r"; count];
        let file = with_notes(&main, &notes, &[]);
        let before = work();
        let document = read(&file, &Limits::default(), false).unwrap();
        assert_eq!(document.notes.len(), count);
        let _ = crate::markdown::render(&document);
        work() - before
    };
    let small = work_for(200);
    let large = work_for(800);
    assert!(large <= 5 * small + 1000, "{small} {large}");
}

#[test]
fn note_ranges_that_go_back_build_no_text_twice() {
    let count = 400;
    let main = "x\u{2}".repeat(count) + "\r";
    let long = format!("\u{2} {}\r", "long words ".repeat(count));
    let mut notes = vec!["\u{2} n\r"; count];
    notes[0] = &long;
    let mut file = with_notes(&main, &notes, &[]);
    let length = |text: &str| u32::try_from(text.encode_utf16().count()).unwrap();
    let mut starts = vec![0u32];
    for note in &notes {
        starts.push(starts.last().unwrap() + length(note));
    }
    starts.push(starts.last().unwrap() + 1);
    let total = starts[count];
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

#[test]
fn comments_show_beside_their_text_with_their_authors() {
    let file = with_stories(&Stories {
        main: "One\u{5} two\u{2} three\u{5}\r",
        footnotes: &["\u{2} Note\r"],
        comments: &[(1, "\u{5} Second\r"), (7, "\u{5}Unknown\r")],
        ..Stories::default()
    });
    assert_eq!(
        crate::to_markdown(&file).unwrap(),
        "One[^c1] two[^1] three[^c2]\n\n[^1]: Note\n[^c1]: **Bo**: Second\n[^c2]: Unknown\n"
    );
}

#[test]
fn one_long_author_is_not_repeated_past_the_file() {
    let main = "x\u{5}".repeat(2000) + "\r";
    let comments = vec![(2, "\u{5}c\r"); 2000];
    let file = with_stories(&Stories {
        main: &main,
        comments: &comments,
        ..Stories::default()
    });
    let text = crate::to_markdown(&file).unwrap();
    assert!(
        text.len() <= 2 * file.len(),
        "{} {}",
        text.len(),
        file.len()
    );
}

#[test]
fn control_characters_in_an_author_are_dropped() {
    let file = with_stories(&Stories {
        main: "One\u{5}\r",
        comments: &[(3, "\u{5} Text\r")],
        ..Stories::default()
    });
    assert_eq!(
        crate::to_markdown(&file).unwrap(),
        "One[^c1]\n\n[^c1]: **Bo**: Text\n"
    );
}
