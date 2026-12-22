use crate::fixture::cases;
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

cases! {
    render_inlines;
    note_reference_renders_footnote_marker: vec![plain("x"), Inline::NoteRef(0), Inline::NoteRef(11)] => "x[^1][^12]\n";
}

cases! {
    render;
    notes_follow_the_body:
        &(Document {
            blocks: vec![body_of(vec![
                plain("x"),
                Inline::NoteRef(0),
                Inline::NoteRef(1),
            ])],
            notes: vec![note(vec![body("first")]), note(vec![body("second")])],
            ..Document::default()
        })
        => "x[^1][^2]\n\n[^1]: first\n[^2]: second\n";
    multi_block_note_indents_later_blocks:
        &(Document {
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
        })
        => "x\n\n[^1]: first\n\n    second\n\n    - a\n    - b\n\n[^2]: next\n";
    note_line_break_is_indented:
        &(Document {
            blocks: Vec::new(),
            notes: vec![note(vec![body_of(vec![
                plain("a"),
                Inline::LineBreak,
                plain("b"),
            ])])],
            ..Document::default()
        })
        => "[^1]: a\\\n    b\n";
    empty_note_has_no_trailing_space:
        &(Document { blocks: vec![body("x")], notes: vec![note(Vec::new()), note(vec![body(" ")])], ..Document::default() })
        => "x\n\n[^1]:\n[^2]:\n";
    note_starting_with_non_paragraph_goes_below_the_label:
        &(Document { blocks: Vec::new(), notes: vec![note(vec![item(0, Marker::Bullet, "a"), body("b")])], ..Document::default() })
        => "[^1]:\n    - a\n\n    b\n";
    page_break_in_note_and_cell_renders_nothing:
        &(Document {
            blocks: vec![Block::Table(table(vec![row(vec![cell(
                vec![body("a"), Block::PageBreak, body("b")],
                1,
            )])]))],
            notes: vec![note(vec![body("n"), Block::PageBreak, body("m")])],
            ..Document::default()
        })
        => "| a<br>b |\n| --- |\n\n[^1]: n\n\n    m\n";
    comment_definitions_follow_the_notes:
        &(Document {
            blocks: vec![body_of(vec![
                plain("x"),
                Inline::NoteRef(0),
                Inline::CommentRef(0),
                Inline::CommentRef(1),
            ])],
            notes: vec![note(vec![body("n")])],
            comments: vec![comment_with("Ann", "first"), comment_with("", "second")],
            ..Document::default()
        })
        => "x[^1][^c1][^c2]\n\n[^1]: n\n[^c1]: **Ann**: first\n[^c2]: second\n";
    replies_and_further_paragraphs_are_indented_under_the_comment:
        &(Document {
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
        })
        => "x[^c1]\n\n[^c1]: **Ann (resolved)**: one\n\n    two\n\n    **Bob**: reply\n\n    more\n\n    anonymous\n";
    comment_authors_are_escaped_as_text:
        &(Document { blocks: vec![body_of(vec![Inline::CommentRef(0)])], comments: vec![comment_with("a*b", "t")], ..Document::default() })
        => "[^c1]\n\n[^c1]: **a\\*b**: t\n";
}

fn comment_with(author: &str, text: &str) -> Comment {
    Comment {
        author: author.to_string(),
        blocks: vec![body(text)],
        ..Comment::default()
    }
}
