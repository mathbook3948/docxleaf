use crate::markdown::tests::body;
use crate::markdown::tests::body_of;
use crate::markdown::tests::cell;
use crate::markdown::tests::item;
use crate::markdown::tests::note;
use crate::markdown::tests::plain;
use crate::markdown::tests::render;
use crate::markdown::tests::render_inlines;
use crate::markdown::tests::row;
use crate::markdown::tests::table;
use crate::model::Block;
use crate::model::Comment;
use crate::model::Document;
use crate::model::Inline;
use crate::model::Marker;

#[test]
fn note_reference_renders_footnote_marker() {
    assert_eq!(
        render_inlines(vec![plain("x"), Inline::NoteRef(0), Inline::NoteRef(11)]),
        "x[^1][^12]\n"
    );
}

#[test]
fn notes_follow_the_body() {
    let document = Document {
        blocks: vec![body_of(vec![
            plain("x"),
            Inline::NoteRef(0),
            Inline::NoteRef(1),
        ])],
        notes: vec![note(vec![body("first")]), note(vec![body("second")])],
        ..Document::default()
    };
    assert_eq!(
        render(&document),
        "x[^1][^2]\n\n[^1]: first\n[^2]: second\n"
    );
}

#[test]
fn multi_block_note_indents_later_blocks() {
    let document = Document {
        blocks: vec![body("x")],
        notes: vec![
            note(vec![
                body("first"),
                body("second"),
                item(0, Marker::Bullet, "a"),
                item(0, Marker::Bullet, "b"),
            ]),
            note(vec![body("next")]),
        ],
        ..Document::default()
    };
    assert_eq!(
        render(&document),
        "x\n\n[^1]: first\n\n    second\n\n    - a\n    - b\n\n[^2]: next\n"
    );
}

#[test]
fn note_line_break_is_indented() {
    let document = Document {
        blocks: Vec::new(),
        notes: vec![note(vec![body_of(vec![
            plain("a"),
            Inline::LineBreak,
            plain("b"),
        ])])],
        ..Document::default()
    };
    assert_eq!(render(&document), "[^1]: a\\\n    b\n");
}

#[test]
fn empty_note_has_no_trailing_space() {
    let document = Document {
        blocks: vec![body("x")],
        notes: vec![note(Vec::new()), note(vec![body(" ")])],
        ..Document::default()
    };
    assert_eq!(render(&document), "x\n\n[^1]:\n[^2]:\n");
}

#[test]
fn note_starting_with_non_paragraph_goes_below_the_label() {
    let document = Document {
        blocks: Vec::new(),
        notes: vec![note(vec![item(0, Marker::Bullet, "a"), body("b")])],
        ..Document::default()
    };
    assert_eq!(render(&document), "[^1]:\n    - a\n\n    b\n");
}

#[test]
fn page_break_in_note_and_cell_renders_nothing() {
    let document = Document {
        blocks: vec![Block::Table(table(vec![row(vec![cell(
            vec![body("a"), Block::PageBreak, body("b")],
            1,
        )])]))],
        notes: vec![note(vec![body("n"), Block::PageBreak, body("m")])],
        ..Document::default()
    };
    assert_eq!(
        render(&document),
        "| a<br>b |\n| --- |\n\n[^1]: n\n\n    m\n"
    );
}

fn comment_with(author: &str, text: &str) -> Comment {
    Comment {
        author: author.to_string(),
        blocks: vec![body(text)],
        ..Comment::default()
    }
}

#[test]
fn comment_definitions_follow_the_notes() {
    let document = Document {
        blocks: vec![body_of(vec![
            plain("x"),
            Inline::NoteRef(0),
            Inline::CommentRef(0),
            Inline::CommentRef(1),
        ])],
        notes: vec![note(vec![body("n")])],
        comments: vec![comment_with("Ann", "first"), comment_with("", "second")],
        ..Document::default()
    };

    assert_eq!(
        render(&document),
        "x[^1][^c1][^c2]\n\n[^1]: n\n[^c1]: **Ann**: first\n[^c2]: second\n"
    );
}

#[test]
fn replies_and_further_paragraphs_are_indented_under_the_comment() {
    let document = Document {
        blocks: vec![body_of(vec![plain("x"), Inline::CommentRef(0)])],
        comments: vec![Comment {
            author: "Ann".to_string(),
            blocks: vec![body("one"), body("two")],
            resolved: true,
            replies: vec![
                crate::model::Reply {
                    author: "Bob".to_string(),
                    blocks: vec![body("reply"), body("more")],
                },
                crate::model::Reply {
                    author: String::new(),
                    blocks: vec![body("anonymous")],
                },
            ],
        }],
        ..Document::default()
    };

    assert_eq!(
        render(&document),
        "x[^c1]\n\n[^c1]: **Ann (resolved)**: one\n\n    two\n\n    **Bob**: reply\n\n    more\n\n    anonymous\n"
    );
}

#[test]
fn comment_authors_are_escaped_as_text() {
    let document = Document {
        blocks: vec![body_of(vec![Inline::CommentRef(0)])],
        comments: vec![comment_with("a*b", "t")],
        ..Document::default()
    };

    assert_eq!(render(&document), "[^c1]\n\n[^c1]: **a\\*b**: t\n");
}
