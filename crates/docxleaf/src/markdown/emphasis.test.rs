use crate::markdown::tests::body_of;
use crate::markdown::tests::cell;
use crate::markdown::tests::code_of;
use crate::markdown::tests::code_style;
use crate::markdown::tests::plain;
use crate::markdown::tests::render_blocks;
use crate::markdown::tests::render_inlines;
use crate::markdown::tests::style;
use crate::markdown::tests::styled;
use crate::model::Block;
use crate::model::Row;
use crate::model::Table;
use crate::model::TextStyle;
use crate::model::Vertical;

#[test]
fn bold_italic_strike_delimiters() {
    assert_eq!(
        render_inlines(vec![styled("x", style(true, false, false))]),
        "**x**\n"
    );
    assert_eq!(
        render_inlines(vec![styled("x", style(false, true, false))]),
        "*x*\n"
    );
    assert_eq!(
        render_inlines(vec![styled("x", style(true, true, false))]),
        "***x***\n"
    );
    assert_eq!(
        render_inlines(vec![styled("x", style(false, false, true))]),
        "~~x~~\n"
    );
    assert_eq!(
        render_inlines(vec![styled("x", style(true, true, true))]),
        "~~***x***~~\n"
    );
}

#[test]
fn whitespace_moves_outside_delimiters() {
    let bold = style(true, false, false);
    assert_eq!(
        render_inlines(vec![plain("a"), styled(" b ", bold), plain("c")]),
        "a **b** c\n"
    );
}

#[test]
fn whitespace_only_run_gets_no_delimiters() {
    let bold = style(true, false, false);
    assert_eq!(
        render_inlines(vec![
            styled("a", bold),
            styled(" ", style(false, true, false)),
            styled("b", bold)
        ]),
        "**a** **b**\n"
    );
}

#[test]
fn adjacent_equal_styles_are_merged() {
    let bold = style(true, false, false);
    assert_eq!(
        render_inlines(vec![styled("a", bold), styled("b", bold), plain("c")]),
        "**ab**c\n"
    );
}

#[test]
fn adjacent_different_styles_never_share_a_delimiter_run() {
    assert_eq!(
        render_inlines(vec![
            styled("a", style(true, false, false)),
            styled("b", style(false, true, false)),
        ]),
        "<strong>a</strong>*b*\n"
    );
}

#[test]
fn emphasis_that_cannot_flank_its_punctuation_uses_tags() {
    assert_eq!(
        render_inlines(vec![
            styled("\"quoted\"", style(true, false, false)),
            plain("word "),
            styled("(aside)", style(false, true, false)),
            plain("x"),
        ]),
        "<strong>\"quoted\"</strong>word <em>(aside)</em>x\n"
    );
    assert_eq!(
        render_inlines(vec![
            plain("中文"),
            styled("（注）", style(true, false, false)),
            plain("中文"),
        ]),
        "中文<strong>（注）</strong>中文\n"
    );
}

#[test]
fn emphasis_inside_a_word_keeps_its_delimiters() {
    assert_eq!(
        render_inlines(vec![
            plain("mid"),
            styled("dle", style(true, false, false)),
            plain("word "),
            styled("\"q\"", style(true, false, false)),
            plain(" end"),
        ]),
        "mid**dle**word **\"q\"** end\n"
    );
}

#[test]
fn emphasis_stays_open_across_runs_that_add_to_it() {
    let bold = style(true, false, false);
    assert_eq!(
        render_inlines(vec![
            styled("bold ", bold),
            styled("both", style(true, true, false)),
            styled(" more", bold),
        ]),
        "**bold *both* more**\n"
    );
    let lowered = TextStyle {
        bold: true,
        vertical: Vertical::Subscript,
        ..TextStyle::default()
    };
    assert_eq!(
        render_inlines(vec![styled("F", bold), styled("UL", lowered), plain(" x")]),
        "**F<sub>UL</sub>** x\n"
    );
}

#[test]
fn overlapping_emphasis_splits_without_merging_delimiters() {
    assert_eq!(
        render_inlines(vec![
            styled("bold", style(true, false, false)),
            styled("both", style(true, true, false)),
            styled("italic", style(false, true, false)),
        ]),
        "<strong>bold*both*</strong><em>italic</em>\n"
    );
}

#[test]
fn emphasis_beside_a_strike_delimiter_does_not_lean_on_it() {
    assert_eq!(
        render_inlines(vec![
            styled("x", style(false, false, true)),
            styled(".a", style(true, false, false)),
        ]),
        "~~x~~<strong>.a</strong>\n"
    );
}

#[test]
fn many_runs_of_changing_emphasis_cost_bounded_output_each() {
    let runs = 4000;
    let inlines = (0..runs)
        .map(|index| {
            let style = TextStyle {
                bold: index % 2 == 0,
                italic: index % 3 == 0,
                strike: index % 5 == 0,
                underline: index % 7 == 0,
                ..TextStyle::default()
            };
            styled(["\"a\"", "b", "(c)"][index % 3], style)
        })
        .collect();
    let output = render_inlines(inlines);
    assert!(output.len() < 80 * runs);
}

#[test]
fn superscript_and_subscript_nest_inside_emphasis() {
    let raised = TextStyle {
        bold: true,
        vertical: Vertical::Superscript,
        ..TextStyle::default()
    };
    let lowered = TextStyle {
        strike: true,
        vertical: Vertical::Subscript,
        ..TextStyle::default()
    };

    let text = render_blocks(vec![body_of(vec![
        plain("a "),
        styled("b", raised),
        plain(" "),
        styled("c", lowered),
    ])]);

    assert_eq!(text, "a **<sup>b</sup>** ~~<sub>c</sub>~~\n");
}

#[test]
fn underline_sits_inside_emphasis_and_outside_raised_text() {
    let both = TextStyle {
        bold: true,
        underline: true,
        vertical: Vertical::Superscript,
        ..TextStyle::default()
    };
    let only = TextStyle {
        underline: true,
        ..TextStyle::default()
    };

    let text = render_blocks(vec![body_of(vec![
        styled("a", only),
        plain(" "),
        styled("b", both),
    ])]);

    assert_eq!(text, "<u>a</u> **<u><sup>b</sup></u>**\n");
}

#[test]
fn highlight_sits_inside_underline_and_outside_raised_text() {
    let both = TextStyle {
        bold: true,
        underline: true,
        highlight: true,
        vertical: Vertical::Superscript,
        ..TextStyle::default()
    };
    let only = TextStyle {
        highlight: true,
        ..TextStyle::default()
    };

    let text = render_blocks(vec![body_of(vec![
        styled("a", only),
        plain(" "),
        styled("b", both),
    ])]);

    assert_eq!(
        text,
        "<mark>a</mark> **<u><mark><sup>b</sup></mark></u>**\n"
    );
}

#[test]
fn adjacent_code_runs_join_into_one_span_and_drop_emphasis() {
    let bold_code = TextStyle {
        bold: true,
        code: true,
        ..TextStyle::default()
    };

    let text = render_blocks(vec![body_of(vec![
        plain("x "),
        styled("a_", code_style()),
        styled("b", bold_code),
        plain(" y"),
    ])]);

    assert_eq!(text, "x `a_b` y\n");
}

#[test]
fn a_code_span_with_backticks_is_longer_and_padded_and_keeps_outer_spaces_outside() {
    let text = render_blocks(vec![
        body_of(vec![styled("a`b``c", code_style())]),
        body_of(vec![styled("`x", code_style())]),
        body_of(vec![styled("x ", code_style()), plain("z")]),
        body_of(vec![plain("hi"), styled(" code()", code_style())]),
    ]);

    assert_eq!(text, "```a`b``c```\n\n`` `x ``\n\n`x` z\n\nhi `code()`\n");
}

#[test]
fn code_in_a_table_cell_escapes_pipes() {
    let table = Table {
        rows: vec![Row {
            cells: vec![cell(
                vec![body_of(vec![styled("a|b", code_style())]), code_of("c|d")],
                1,
            )],
        }],
    };

    let text = render_blocks(vec![Block::Table(table)]);

    assert!(text.contains("`a\\|b`<br>`c\\|d`"), "{text}");
}
