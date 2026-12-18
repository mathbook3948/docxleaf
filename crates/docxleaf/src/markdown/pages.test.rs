use crate::markdown::tests::body;
use crate::markdown::tests::body_of;
use crate::markdown::tests::item;
use crate::markdown::tests::note;
use crate::markdown::tests::plain;
use crate::markdown::tests::render;
use crate::model::Marker;
use crate::model::Note;
use crate::model::NoteKind;

use super::*;
use crate::model::Block;
use crate::model::Inline;
use crate::model::Paragraph;
use crate::model::Role;
use crate::model::TextStyle;

#[test]
fn a_header_part_is_rendered_once_however_many_pages_show_it() {
    let blocks = vec![vec![Block::Paragraph(Paragraph {
        role: Role::Body,
        inlines: vec![Inline::Text {
            text: "Head".to_string(),
            style: TextStyle::default(),
        }],
    })]];
    let mut renderings = 0usize;
    let mut running = Running::new(&blocks, |blocks| {
        renderings += 1;
        render_running(blocks, 0)
    });

    for number in 1..=1000u32 {
        let mut filler = Filler::new(Numbers {
            page: number,
            count: 1000,
            section_pages: 1000,
            format: "decimal",
            chapter: None,
        });
        assert_eq!(
            running.showing(0, usize::MAX, &mut filler).as_deref(),
            Some("Head")
        );
    }

    assert_eq!(renderings, 1);
}

fn with_running(
    blocks: Vec<Block>,
    running: Vec<Vec<Block>>,
    sections: Vec<crate::model::Section>,
) -> Document {
    Document {
        blocks,
        running,
        sections,
        ..Document::default()
    }
}

fn slots(default: Option<usize>, first: Option<usize>, even: Option<usize>) -> crate::model::Slots {
    crate::model::Slots {
        default,
        first,
        even,
    }
}

fn section(
    title_page: bool,
    headers: crate::model::Slots,
    footers: crate::model::Slots,
) -> crate::model::Section {
    crate::model::Section {
        title_page,
        headers,
        footers,
        ..crate::model::Section::default()
    }
}

fn numbered_section(
    headers: crate::model::Slots,
    footers: crate::model::Slots,
    format: Option<&str>,
    start: Option<u32>,
) -> crate::model::Section {
    crate::model::Section {
        number_format: format.map(str::to_string),
        number_start: start,
        ..section(false, headers, footers)
    }
}

fn page(value: PageValue) -> Inline {
    let format = match value {
        PageValue::Page => PageFormat::Section,
        PageValue::Count | PageValue::SectionPages => PageFormat::Decimal,
    };
    page_in(value, format)
}

fn page_in(value: PageValue, format: PageFormat) -> Inline {
    Inline::Page(PageField { value, format })
}

fn footer_only(index: usize) -> (crate::model::Slots, crate::model::Slots) {
    (slots(None, None, None), slots(Some(index), None, None))
}

fn section_ending(blocks: &mut Vec<Block>, texts: &[&str]) {
    for (index, text) in texts.iter().enumerate() {
        if index > 0 {
            blocks.push(Block::PageBreak);
        }
        blocks.push(body(text));
    }
    blocks.push(Block::SectionEnd);
    blocks.push(Block::PageBreak);
}

fn pages(texts: &[&str]) -> Vec<Block> {
    let mut blocks = Vec::new();
    for (index, text) in texts.iter().enumerate() {
        if index > 0 {
            blocks.push(Block::PageBreak);
        }
        blocks.push(body(text));
    }
    blocks
}

#[test]
fn header_and_footer_surround_a_one_page_document() {
    let document = with_running(
        vec![body("text")],
        vec![vec![body("Head")], vec![body("Foot")]],
        vec![section(
            false,
            slots(Some(0), None, None),
            slots(Some(1), None, None),
        )],
    );

    assert_eq!(
        render(&document),
        "<!-- header -->\n\nHead\n\n<!-- /header -->\n\ntext\n\n<!-- footer -->\n\nFoot\n\n<!-- /footer -->\n"
    );
}

#[test]
fn header_follows_the_page_marker_and_footer_precedes_the_next_one() {
    let document = with_running(
        pages(&["first page body", "second page body"]),
        vec![vec![body("H")], vec![body("F")]],
        vec![section(
            false,
            slots(Some(0), None, None),
            slots(Some(1), None, None),
        )],
    );

    assert_eq!(
        render(&document),
        "<!-- page 1 -->\n\n<!-- header -->\n\nH\n\n<!-- /header -->\n\nfirst page body\n\n<!-- footer -->\n\nF\n\n<!-- /footer -->\n\n<!-- page 2 -->\n\n<!-- header -->\n\nH\n\n<!-- /header -->\n\nsecond page body\n\n<!-- footer -->\n\nF\n\n<!-- /footer -->\n"
    );
}

#[test]
fn the_footer_comes_before_the_notes() {
    let document = Document {
        blocks: vec![body_of(vec![plain("x"), Inline::NoteRef(0)])],
        notes: vec![note(vec![body("n")])],
        running: vec![vec![body("F")]],
        sections: vec![section(
            false,
            slots(None, None, None),
            slots(Some(0), None, None),
        )],
        ..Document::default()
    };

    assert_eq!(
        render(&document),
        "x[^1]\n\n<!-- footer -->\n\nF\n\n<!-- /footer -->\n\n[^1]: n\n"
    );
}

#[test]
fn the_first_page_of_a_title_page_section_uses_the_first_header() {
    let document = with_running(
        pages(&["page one body", "page two body"]),
        vec![vec![body("Default")], vec![body("First")]],
        vec![section(
            true,
            slots(Some(0), Some(1), None),
            slots(None, None, None),
        )],
    );

    let text = render(&document);

    assert_eq!(text.matches("First").count(), 1);
    assert_eq!(text.matches("Default").count(), 1);
    assert!(text.find("First") < text.find("Default"));
}

#[test]
fn a_title_page_section_without_a_first_header_shows_none_on_its_first_page() {
    let document = with_running(
        pages(&["page one body", "page two body"]),
        vec![vec![body("Default")]],
        vec![section(
            true,
            slots(Some(0), None, None),
            slots(None, None, None),
        )],
    );

    assert_eq!(
        render(&document),
        "<!-- page 1 -->\n\npage one body\n\n<!-- page 2 -->\n\n<!-- header -->\n\nDefault\n\n<!-- /header -->\n\npage two body\n"
    );
}

#[test]
fn the_first_header_is_unused_without_a_title_page() {
    let document = with_running(
        pages(&["page one body"]),
        vec![vec![body("Default")], vec![body("First")]],
        vec![section(
            false,
            slots(Some(0), Some(1), None),
            slots(None, None, None),
        )],
    );

    let text = render(&document);

    assert!(text.contains("Default"));
    assert!(!text.contains("First"));
}

#[test]
fn every_section_starts_its_own_first_page() {
    let mut blocks = pages(&["one is long enough", "two is long enough"]);
    blocks.push(Block::SectionEnd);
    blocks.push(Block::PageBreak);
    blocks.push(body("three is long enough"));
    let document = with_running(
        blocks,
        vec![vec![body("First")], vec![body("Default")]],
        vec![
            section(true, slots(Some(1), Some(0), None), slots(None, None, None)),
            section(true, slots(Some(1), Some(0), None), slots(None, None, None)),
        ],
    );

    let text = render(&document);

    assert_eq!(text.matches("First").count(), 2);
    assert_eq!(text.matches("Default").count(), 1);
}

#[test]
fn even_pages_use_the_even_header_when_even_and_odd_headers_are_on() {
    let document = Document {
        blocks: pages(&["page one body", "page two body", "page three body"]),
        running: vec![vec![body("Odd")], vec![body("Even")]],
        sections: vec![section(
            false,
            slots(Some(0), None, Some(1)),
            slots(None, None, None),
        )],
        even_and_odd_headers: true,
        ..Document::default()
    };

    let text = render(&document);

    let headers: Vec<&str> = text
        .lines()
        .filter(|line| matches!(*line, "Odd" | "Even"))
        .collect();
    assert_eq!(headers, ["Odd", "Even", "Odd"]);
}

#[test]
fn even_pages_without_an_even_header_show_none() {
    let document = Document {
        blocks: pages(&["page one body", "page two body"]),
        running: vec![vec![body("Odd")]],
        sections: vec![section(
            false,
            slots(Some(0), None, None),
            slots(None, None, None),
        )],
        even_and_odd_headers: true,
        ..Document::default()
    };

    assert_eq!(render(&document).matches("Odd").count(), 1);
}

#[test]
fn page_numbers_and_the_page_count_are_filled_in() {
    let footer = body_of(vec![
        plain("Page "),
        page(PageValue::Page),
        plain(" of "),
        page(PageValue::Count),
    ]);
    let document = with_running(
        pages(&[
            "page one body text",
            "page two body text",
            "page three body text",
        ]),
        vec![vec![footer]],
        vec![section(
            false,
            slots(None, None, None),
            slots(Some(0), None, None),
        )],
    );

    let text = render(&document);

    for expected in ["Page 1 of 3", "Page 2 of 3", "Page 3 of 3"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
}

#[test]
fn page_fields_in_the_body_are_filled_in_too() {
    let document = Document {
        blocks: vec![
            body_of(vec![
                page(PageValue::Page),
                plain("/"),
                page(PageValue::Count),
            ]),
            Block::PageBreak,
            body_of(vec![
                page(PageValue::Page),
                plain("/"),
                page(PageValue::Count),
            ]),
        ],
        ..Document::default()
    };

    assert_eq!(
        render(&document),
        "<!-- page 1 -->\n\n1/2\n\n<!-- page 2 -->\n\n2/2\n"
    );
}

#[test]
fn manual_page_breaks_count_blank_pages_that_are_not_shown() {
    let numbered = || {
        body_of(vec![
            page(PageValue::Page),
            plain("/"),
            page(PageValue::Count),
        ])
    };
    let document = Document {
        blocks: vec![
            Block::ManualPageBreak,
            numbered(),
            Block::ManualPageBreak,
            Block::PageBreak,
            Block::ManualPageBreak,
            Block::PageBreak,
            numbered(),
            Block::ManualPageBreak,
        ],
        ..Document::default()
    };

    assert_eq!(
        render(&document),
        "<!-- page 2 -->\n\n2/5\n\n<!-- page 4 -->\n\n4/5\n"
    );
}

#[test]
fn a_section_that_ends_on_a_blank_page_after_a_manual_break_keeps_that_page() {
    let numbered = || {
        body_of(vec![
            page(PageValue::Page),
            plain("/"),
            page(PageValue::Count),
        ])
    };
    let document = Document {
        blocks: vec![
            numbered(),
            Block::ManualPageBreak,
            Block::SectionEnd,
            Block::PageBreak,
            numbered(),
        ],
        ..Document::default()
    };

    assert_eq!(
        render(&document),
        "<!-- page 1 -->\n\n1/3\n\n<!-- page 3 -->\n\n3/3\n"
    );
}

#[test]
fn a_header_that_renders_to_no_text_is_left_out_with_its_markers() {
    let document = with_running(
        vec![body("text")],
        vec![vec![body("  ")], vec![]],
        vec![section(
            false,
            slots(Some(0), None, None),
            slots(Some(1), None, None),
        )],
    );

    assert_eq!(render(&document), "text\n");
}

#[test]
fn a_header_with_a_list_and_a_table_renders_like_the_body() {
    let document = with_running(
        vec![body("text")],
        vec![vec![
            item(0, Marker::Bullet, "a"),
            item(0, Marker::Bullet, "b"),
            body("tail"),
        ]],
        vec![section(
            false,
            slots(Some(0), None, None),
            slots(None, None, None),
        )],
    );

    assert_eq!(
        render(&document),
        "<!-- header -->\n\n- a\n- b\n\ntail\n\n<!-- /header -->\n\ntext\n"
    );
}

#[test]
fn a_document_with_only_a_header_still_shows_it() {
    let document = with_running(
        Vec::new(),
        vec![vec![body("Head")]],
        vec![section(
            false,
            slots(Some(0), None, None),
            slots(None, None, None),
        )],
    );

    assert_eq!(
        render(&document),
        "<!-- header -->\n\nHead\n\n<!-- /header -->\n"
    );
}

#[test]
fn repeated_showings_stay_within_the_body_rendered_so_far_and_an_allowance() {
    let header = "H".repeat(REPEAT_ALLOWANCE / 2 + 4);
    let document = with_running(
        pages(&["a", "b", "c", "d"]),
        vec![vec![body(&header)]],
        vec![section(
            false,
            slots(Some(0), None, None),
            slots(None, None, None),
        )],
    );

    let text = render(&document);

    assert_eq!(text.matches(header.as_str()).count(), 2);
}

fn footer_of(inlines: Vec<Inline>) -> Vec<Vec<Block>> {
    vec![vec![body_of(inlines)]]
}

fn footers_of(text: &str) -> Vec<String> {
    text.lines()
        .filter(|line| !line.is_empty() && !line.starts_with("<!--") && !line.starts_with("body"))
        .map(str::to_string)
        .collect()
}

#[test]
fn roman_front_matter_then_a_decimal_section_restarting_at_one() {
    let mut blocks = Vec::new();
    section_ending(&mut blocks, &["body a", "body b"]);
    blocks.push(body("body c"));
    blocks.push(Block::PageBreak);
    blocks.push(body("body d"));
    let (headers, footers) = footer_only(0);
    let document = with_running(
        blocks,
        footer_of(vec![page(PageValue::Page)]),
        vec![
            numbered_section(headers, footers, Some("lowerRoman"), None),
            numbered_section(headers, footers, None, Some(1)),
        ],
    );

    assert_eq!(footers_of(&render(&document)), ["i", "ii", "1", "2"]);
}

#[test]
fn a_restart_in_the_middle_of_a_document_continues_from_the_new_number() {
    let mut blocks = Vec::new();
    section_ending(&mut blocks, &["body a", "body b", "body c"]);
    blocks.push(body("body d"));
    blocks.push(Block::PageBreak);
    blocks.push(body("body e"));
    let (headers, footers) = footer_only(0);
    let document = with_running(
        blocks,
        footer_of(vec![page(PageValue::Page)]),
        vec![
            numbered_section(headers, footers, None, None),
            numbered_section(headers, footers, None, Some(10)),
        ],
    );

    assert_eq!(footers_of(&render(&document)), ["1", "2", "3", "10", "11"]);
}

#[test]
fn a_format_switch_overrides_the_section_format() {
    let (headers, footers) = footer_only(0);
    let document = with_running(
        pages(&["body a", "body b", "body c", "body d"]),
        footer_of(vec![
            page_in(PageValue::Page, PageFormat::LowerRoman),
            plain(" "),
            page_in(PageValue::Page, PageFormat::UpperRoman),
            plain(" "),
            page_in(PageValue::Page, PageFormat::Decimal),
        ]),
        vec![numbered_section(
            headers,
            footers,
            Some("upperLetter"),
            None,
        )],
    );

    assert_eq!(
        footers_of(&render(&document)),
        ["i I 1", "ii II 2", "iii III 3", "iv IV 4"]
    );
}

#[test]
fn alphabetic_formats_write_letters_and_repeat_past_z() {
    let (headers, footers) = footer_only(0);
    let document = with_running(
        pages(&["body a", "body b"]),
        footer_of(vec![
            page_in(PageValue::Page, PageFormat::UpperLetter),
            plain(" "),
            page_in(PageValue::Page, PageFormat::LowerLetter),
        ]),
        vec![numbered_section(headers, footers, None, Some(26))],
    );

    assert_eq!(footers_of(&render(&document)), ["Z z", "AA aa"]);
}

#[test]
fn number_in_dash_wraps_the_number_in_dashes() {
    let (headers, footers) = footer_only(0);
    let document = with_running(
        pages(&["body a", "body b"]),
        footer_of(vec![page(PageValue::Page)]),
        vec![numbered_section(
            headers,
            footers,
            Some("numberInDash"),
            None,
        )],
    );

    assert_eq!(footers_of(&render(&document)), ["- 1 -", "- 2 -"]);
}

#[test]
fn a_number_a_format_cannot_express_falls_back_to_decimal() {
    let (headers, footers) = footer_only(0);
    let document = with_running(
        pages(&["body a"]),
        footer_of(vec![page(PageValue::Page)]),
        vec![numbered_section(
            headers,
            footers,
            Some("upperRoman"),
            Some(4000),
        )],
    );

    assert_eq!(footers_of(&render(&document)), ["4000"]);
}

#[test]
fn page_count_and_section_pages_count_pages_and_section_pages() {
    let mut blocks = Vec::new();
    section_ending(
        &mut blocks,
        &["body a with plenty of text", "body b with plenty of text"],
    );
    blocks.push(body("body c with plenty of text"));
    blocks.push(Block::PageBreak);
    blocks.push(body("body d with plenty of text"));
    blocks.push(Block::PageBreak);
    blocks.push(body("body e with plenty of text"));
    let (headers, footers) = footer_only(0);
    let document = with_running(
        blocks,
        footer_of(vec![
            page(PageValue::Page),
            plain("/"),
            page(PageValue::SectionPages),
            plain("/"),
            page(PageValue::Count),
            plain("/"),
            page_in(PageValue::SectionPages, PageFormat::UpperRoman),
        ]),
        vec![
            numbered_section(headers, footers, None, None),
            numbered_section(headers, footers, None, Some(1)),
        ],
    );

    assert_eq!(
        footers_of(&render(&document)),
        [
            "1/2/5/II",
            "2/2/5/II",
            "1/3/5/III",
            "2/3/5/III",
            "3/3/5/III"
        ]
    );
}

#[test]
fn even_and_odd_headers_are_chosen_by_the_restarted_number() {
    let mut blocks = Vec::new();
    section_ending(&mut blocks, &["body a", "body b"]);
    blocks.push(body("body c"));
    blocks.push(Block::PageBreak);
    blocks.push(body("body d"));
    let both = slots(Some(0), None, Some(1));
    let document = Document {
        even_and_odd_headers: true,
        ..with_running(
            blocks,
            vec![vec![body("Odd")], vec![body("Even")]],
            vec![
                numbered_section(both, slots(None, None, None), None, None),
                numbered_section(both, slots(None, None, None), None, Some(4)),
            ],
        )
    };

    let text = render(&document);

    assert_eq!(footers_of(&text), ["Odd", "Even", "Even", "Odd"]);
}

#[test]
fn a_note_shows_the_last_pages_values() {
    let mut blocks = Vec::new();
    section_ending(&mut blocks, &["body a", "body b"]);
    blocks.push(body_of(vec![Inline::NoteRef(0)]));
    let (headers, footers) = footer_only(0);
    let document = Document {
        notes: vec![Note {
            kind: NoteKind::Footnote,
            blocks: vec![body_of(vec![
                page(PageValue::Page),
                plain(" "),
                page(PageValue::Count),
                plain(" "),
                page(PageValue::SectionPages),
            ])],
        }],
        ..with_running(
            blocks,
            footer_of(vec![plain("f")]),
            vec![
                numbered_section(headers, footers, None, None),
                numbered_section(headers, footers, Some("lowerRoman"), Some(7)),
            ],
        )
    };

    assert!(render(&document).ends_with("[^1]: vii 3 1\n"));
}

#[test]
fn a_watermark_in_the_header_shows_on_every_page() {
    let document = with_running(
        pages(&["body a", "body b", "body c"]),
        vec![vec![body("DRAFT")]],
        vec![section(
            false,
            slots(Some(0), None, None),
            slots(None, None, None),
        )],
    );

    assert_eq!(render(&document).matches("DRAFT").count(), 3);
}
