use super::*;
use crate::fixture::cases;
use crate::model::Cell;
use crate::model::Inline;
use crate::model::Note;
use crate::model::NoteKind;
use crate::model::Row;
use crate::model::Table;
use crate::model::TextStyle;

pub(super) fn style(bold: bool, italic: bool, strike: bool) -> TextStyle {
    TextStyle {
        bold,
        italic,
        strike,
        ..TextStyle::default()
    }
}

pub(super) fn plain(text: &str) -> Inline {
    Inline::Text {
        text: text.to_string(),
        style: TextStyle::default(),
    }
}

pub(super) fn styled(text: &str, style: TextStyle) -> Inline {
    Inline::Text {
        text: text.to_string(),
        style,
    }
}

pub(super) fn link(target: &str, inlines: Vec<Inline>) -> Inline {
    Inline::Link {
        target: target.to_string(),
        inlines,
    }
}

pub(super) fn paragraph(role: Role, inlines: Vec<Inline>) -> Block {
    Block::Paragraph(Paragraph { role, inlines })
}

pub(super) fn body(text: &str) -> Block {
    paragraph(Role::Body, vec![plain(text)])
}

pub(super) fn body_of(inlines: Vec<Inline>) -> Block {
    paragraph(Role::Body, inlines)
}

pub(super) fn heading(level: u8, text: &str) -> Block {
    paragraph(Role::Heading { level, label: None }, vec![plain(text)])
}

pub(super) fn item(depth: u8, marker: Marker, text: &str) -> Block {
    paragraph(Role::ListItem { depth, marker }, vec![plain(text)])
}

pub(super) fn cell(blocks: Vec<Block>, columns: u32) -> Cell {
    Cell {
        blocks,
        columns,
        rows: 1,
    }
}

pub(super) fn text_cell(text: &str) -> Cell {
    cell(vec![body(text)], 1)
}

pub(super) fn row(cells: Vec<Cell>) -> Row {
    Row { cells }
}

pub(super) fn table(rows: Vec<Row>) -> Table {
    Table { rows }
}

pub(super) fn note(blocks: Vec<Block>) -> Note {
    Note {
        kind: NoteKind::Footnote,
        blocks,
    }
}

pub(super) fn render(document: &Document) -> String {
    super::render(document).text
}

pub(super) fn render_blocks(blocks: Vec<Block>) -> String {
    render(&doc(blocks))
}

pub(super) fn render_inlines(inlines: Vec<Inline>) -> String {
    render_blocks(vec![body_of(inlines)])
}

pub(super) fn code_of(text: &str) -> Block {
    paragraph(Role::Code, vec![plain(text)])
}

pub(super) fn code_style() -> TextStyle {
    TextStyle {
        code: true,
        ..TextStyle::default()
    }
}

fn doc(blocks: Vec<Block>) -> Document {
    Document {
        blocks,
        notes: Vec::new(),
        ..Document::default()
    }
}

cases! {
    render;
    empty_document_renders_empty_string: &Document::default() => "";
    full_document_mixing_everything:
        &(Document {
            blocks: vec![
                paragraph(Role::Title, vec![plain("Title")]),
                body_of(vec![
                    plain("Some "),
                    styled("bold", style(true, false, false)),
                    plain(" and "),
                    styled("italic ", style(false, true, false)),
                    plain("text"),
                    Inline::NoteRef(0),
                    plain(" see "),
                    link("https://x.y/a b", vec![plain("here")]),
                    Inline::LineBreak,
                    plain("1. next"),
                ]),
                item(0, Marker::Bullet, "alpha"),
                item(1, Marker::Number(1), "beta"),
                body(""),
                Block::PageBreak,
                heading(2, "Second"),
                Block::Table(table(vec![
                    row(vec![text_cell("h1"), text_cell("h2")]),
                    row(vec![cell(vec![body("a|b"), body("c")], 2)]),
                ])),
                Block::PageBreak,
            ],
            notes: vec![note(vec![body("Note text"), body("more")])],
            ..Document::default()
        })
        => [
            "<!-- page 1 -->",
            "",
            "# Title",
            "",
            "Some **bold** and *italic* text[^1] see [here](<https://x.y/a b>)\\",
            "1\\. next",
            "",
            "- alpha",
            "  1. beta",
            "",
            "<!-- page 2 -->",
            "",
            "### Second",
            "",
            "| h1 | h2 |",
            "| --- | --- |",
            "| a\\|b<br>c |",
            "",
            "[^1]: Note text",
            "",
            "    more",
            "",
        ]
        .join("\n");
}

cases! {
    render_blocks;
    body_paragraphs_are_separated_by_blank_line_and_end_with_newline: vec![body("a"), body("b")] => "a\n\nb\n";
    body_paragraph_is_trimmed: vec![body("  \t hello \u{a0} ")] => "hello\n";
    headings_one_to_six:
        (1..=6).map(|n| heading(n, "T")).collect()
        => "# T\n\n## T\n\n### T\n\n#### T\n\n##### T\n\n###### T\n";
    heading_level_is_clamped: vec![heading(0, "a"), heading(9, "b")] => "# a\n\n###### b\n";
    empty_paragraph_and_heading_render_nothing:
        vec![
            body("a"),
            body("  \t "),
            paragraph(Role::Body, Vec::new()),
            heading(2, " "),
            paragraph(
                Role::ListItem {
                    depth: 0,
                    marker: Marker::Bullet,
                },
                Vec::new(),
            ),
            body("b"),
        ]
        => "a\n\nb\n";
    only_empty_blocks_render_empty_string: vec![body(" "), heading(1, "")] => "";
    tight_list_with_depths_numbers_and_labels:
        vec![
            body("intro"),
            item(0, Marker::Bullet, "one"),
            item(1, Marker::Number(1), "nested"),
            item(2, Marker::Label("(a)".to_string()), "deep"),
            item(0, Marker::Number(12), "twelve"),
            body("outro"),
        ]
        => "intro\n\n- one\n  1. nested\n     - (a) deep\n12. twelve\n\noutro\n";
    label_marker_is_escaped_as_text:
        vec![
            item(0, Marker::Label("1.2.".to_string()), "x"),
            item(0, Marker::Label("1)".to_string()), "y"),
            item(0, Marker::Label("*".to_string()), "z"),
        ]
        => "- 1.2. x\n- 1\\) y\n- \\* z\n";
    line_break_in_list_item_indents_to_content_column:
        vec![paragraph(Role::ListItem { depth: 1, marker: Marker::Number(3), }, vec![plain("a"), Inline::LineBreak, plain("b")])]
        => "3. a\\\n   b\n";
    line_break_in_heading_becomes_space:
        vec![paragraph(Role::Heading { level: 2, label: None }, vec![plain("a"), Inline::LineBreak, plain("b")])]
        => "## a b\n";
    page_breaks_number_pages_that_hold_content:
        vec![
            Block::PageBreak,
            body("a"),
            Block::PageBreak,
            Block::PageBreak,
            body("b"),
            Block::PageBreak,
            body(" "),
            Block::PageBreak,
            body("c"),
            Block::PageBreak,
        ]
        => "<!-- page 1 -->\n\na\n\n<!-- page 2 -->\n\nb\n\n<!-- page 3 -->\n\nc\n";
    page_marker_separates_list_items:
        vec![item(0, Marker::Bullet, "a"), Block::PageBreak, item(0, Marker::Bullet, "b")]
        => "<!-- page 1 -->\n\n- a\n\n<!-- page 2 -->\n\n- b\n";
    only_page_breaks_render_nothing: vec![Block::PageBreak, Block::PageBreak] => "";
    heading_text_starting_with_marker_is_not_escaped: vec![heading(1, "- x")] => "# - x\n";
    heading_closing_hashes_are_guarded: vec![heading(1, "a #")] => "# a \\#\n", vec![heading(1, "C#")] => "# C#\n";
    a_skipped_depth_nests_under_the_parent_content_column:
        vec![item(0, Marker::Number(10), "ten"), item(2, Marker::Bullet, "deep"), item(1, Marker::Bullet, "mid")]
        => "10. ten\n    - deep\n    - mid\n";
    a_title_is_the_top_heading_and_moves_headings_down_one_level:
        vec![paragraph(Role::Title, vec![plain("Report")]), heading(1, "Part"), heading(6, "Leaf")]
        => "# Report\n\n## Part\n\n###### Leaf\n";
    headings_keep_their_level_without_a_title: vec![heading(1, "Part"), heading(2, "Section")] => "# Part\n\n## Section\n";
    a_document_without_page_boundaries_has_no_page_markers: vec![body("a"), Block::PageBreak] => "a\n";
    a_quote_prefixes_every_line_and_joins_with_a_bare_marker_line:
        vec![paragraph(Role::Quote, vec![plain("a"), Inline::LineBreak, plain("b")]), quote_of("c"), body("d"), quote_of("e")]
        => "> a\\\n> b\n>\n> c\n\nd\n\n> e\n";
    a_quote_escapes_markers_at_the_start_of_each_line:
        vec![paragraph(Role::Quote, vec![plain("# a"), Inline::LineBreak, plain("- b")])]
        => "> \\# a\\\n> \\- b\n";
    code_lines_form_a_fence_longer_than_their_backticks:
        vec![code_of("```"), code_of(""), code_of("a < b *"), body("x"), code_of("y")]
        => "````\n```\n\na < b *\n````\n\nx\n\n```\ny\n```\n";
    blank_code_lines_alone_show_nothing: vec![body("a"), code_of(""), body("b")] => "a\n\nb\n";
    dollar_signs_are_escaped_but_not_in_code:
        vec![body("$5 and $6"), body_of(vec![styled("$x$", code_style())]), code_of("$y$")]
        => "\\$5 and \\$6\n\n`$x$`\n\n```\n$y$\n```\n";
    an_equation_in_a_code_line_is_its_latex:
        vec![paragraph(Role::Code, vec![plain("x = "), Inline::Math { latex: "\\frac{a}{b}".to_string(), display: false, }])]
        => "```\nx = \\frac{a}{b}\n```\n";
}

cases! {
    render_inlines;
    line_break_in_body_is_backslash_newline: vec![plain("a"), Inline::LineBreak, plain("b")] => "a\\\nb\n";
    literal_newlines_in_text_are_line_breaks: vec![plain("a\r\nb\rc\nd")] => "a\\\nb\\\nc\\\nd\n";
    line_endings_at_the_edges_of_a_text_and_in_a_row_each_break_once: vec![plain("a\n\r\nb\r\rc"), plain("\r\nd")] => "a\\\n\\\nb\\\n\\\nc\\\nd\n";
    texts_in_one_style_join_before_their_edges_are_trimmed: vec![plain("  a"), plain(" b "), plain("c  ")] => "a b c\n";
    leading_and_trailing_line_breaks_are_dropped: vec![Inline::LineBreak, plain(" "), plain("a"), Inline::LineBreak, plain(" ")] => "a\n";
    leading_whitespace_after_break_is_trimmed: vec![plain("a"), Inline::LineBreak, plain("    code")] => "a\\\ncode\n";
}

fn quote_of(text: &str) -> Block {
    paragraph(Role::Quote, vec![plain(text)])
}

#[test]
fn a_code_block_in_a_note_is_indented() {
    let document = Document {
        blocks: vec![body_of(vec![plain("a"), Inline::NoteRef(0)])],
        notes: vec![Note {
            kind: NoteKind::Footnote,
            blocks: vec![body("n"), code_of("c")],
        }],
        ..Document::default()
    };

    let text = render(&document);

    assert!(
        text.contains("[^1]: n\n\n    ```\n    c\n    ```\n"),
        "{text}"
    );
}
