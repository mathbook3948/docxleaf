use crate::fixture::cases;
use crate::markdown::tests::body_of;
use crate::markdown::tests::cell;
use crate::markdown::tests::item;
use crate::markdown::tests::link;
use crate::markdown::tests::plain;
use crate::markdown::tests::render_blocks;
use crate::markdown::tests::render_inlines;
use crate::markdown::tests::row;
use crate::markdown::tests::style;
use crate::markdown::tests::styled;
use crate::markdown::tests::table;
use crate::markdown::tests::text_cell;
use crate::model::Block;
use crate::model::ImageTarget;
use crate::model::Inline;
use crate::model::Marker;

cases! {
    render_inlines;
    text_special_characters_are_escaped: vec![plain("a\\b`c*d_e[f]g<h>i~j")] => "a\\\\b\\`c\\*d\\_e\\[f\\]g\\<h\\>i\\~j\n";
    bang_before_bracket_is_escaped: vec![plain("hi! ![x]")] => "hi! \\!\\[x\\]\n", vec![plain("wow!")] => "wow!\n";
    bang_before_link_is_escaped: vec![plain("a!"), link("u", vec![plain("t")])] => "a\\![t](u)\n";
    ampersand_is_escaped_only_when_entity_like:
        vec![plain("&amp; &#35; &#x41; & &x R&D a&b; &1;")]
        => "\\&amp; \\&#35; \\&#x41; & &x R&D a\\&b; &1;\n";
    line_start_inside_emphasis_is_not_escaped: vec![styled("- x", style(true, false, false))] => "**- x**\n";
    a_lone_text_loses_the_line_ends_and_spaces_around_it:
        vec![plain(" \n a_b \r\n")]
        => "a\\_b\n",
        vec![plain(" \r\n ")]
        => "",
        vec![plain("a\nb")]
        => "a\\\nb\n";
    tabs_and_nbsp_are_kept_inside_lines: vec![plain("a\tb\u{a0}c")] => "a\tb\u{a0}c\n";
    link_renders_text_and_destination: vec![link("https://a.b/c", vec![plain("site")])] => "[site](https://a.b/c)\n";
    link_destination_is_wrapped_for_spaces_parentheses_and_angles:
        vec![link("a b", vec![plain("t")])]
        => "[t](<a b>)\n",
        vec![link("a(b)", vec![plain("t")])]
        => "[t](<a(b)>)\n",
        vec![link("a<b>c", vec![plain("t")])]
        => "[t](<a%3Cb%3Ec>)\n";
    link_with_empty_text_uses_target:
        vec![link("http://x_y", vec![plain(" ")])]
        => "[http://x\\_y](http://x_y)\n",
        vec![link("", Vec::new())]
        => "";
    links_do_not_nest:
        vec![link("outer", vec![plain("a "), link("inner", vec![styled("b", style(true, false, false))]), plain(" c")])]
        => "[a **b** c](outer)\n";
    link_text_keeps_line_break_and_emphasis:
        vec![link("u", vec![styled("a", style(false, true, false)), Inline::LineBreak, plain("b")])]
        => "[*a*\\\nb](u)\n";
    an_image_renders_as_markdown_image_syntax:
        vec![image("A cat", Some("word/media/image1.png"))]
        => "![A cat](word/media/image1.png)\n";
    an_image_sits_between_text:
        vec![plain("see "), image("fig", Some("a.png")), plain(" here")]
        => "see ![fig](a.png) here\n";
    an_image_target_is_escaped_like_a_link_destination: vec![image("x", Some("my media/a (1).png"))] => "![x](<my media/a (1).png>)\n";
    an_image_without_a_target_has_an_empty_destination: vec![image("Chart", None)] => "![Chart]()\n";
    image_alt_text_is_escaped_like_link_text:
        vec![image("a [b] *c* \\ d\ne", Some("i.png"))]
        => "![a \\[b\\] \\*c\\* \\\\ d e](i.png)\n";
    an_image_inside_a_link_renders_in_the_link_text:
        vec![link("https://example.com/", vec![image("logo", Some("l.png"))])]
        => "[![logo](l.png)](https://example.com/)\n";
    only_a_period_right_after_leading_digits_is_escaped:
        vec![plain("12. a")]
        => "12\\. a\n",
        vec![plain("12.5 a. b")]
        => "12.5 a. b\n",
        vec![plain("3) x")]
        => "3\\) x\n";
}

#[test]
fn pipe_is_escaped_only_inside_tables() {
    assert_eq!(render_inlines(vec![plain("a|b")]), "a|b\n");
    let blocks = vec![Block::Table(table(vec![row(vec![text_cell("a|b")])]))];
    assert_eq!(render_blocks(blocks), "| a\\|b |\n| --- |\n");
}

#[test]
fn line_start_patterns_are_escaped() {
    let cases = [
        ("# x", "\\# x\n"),
        ("+ x", "\\+ x\n"),
        ("- x", "\\- x\n"),
        ("= x", "\\= x\n"),
        ("> x", "\\> x\n"),
        ("1. x", "1\\. x\n"),
        ("23) x", "23\\) x\n"),
        ("1.5 x", "1.5 x\n"),
        ("a - b # c 1. d", "a - b # c 1. d\n"),
        ("1x. y", "1x. y\n"),
    ];
    for (input, expected) in cases {
        assert_eq!(render_inlines(vec![plain(input)]), expected, "{input}");
    }
}

#[test]
fn line_start_is_escaped_after_a_line_break_and_a_list_marker() {
    let inlines = vec![plain("a"), Inline::LineBreak, plain("- b")];
    assert_eq!(render_inlines(inlines), "a\\\n\\- b\n");
    let blocks = vec![
        item(0, Marker::Bullet, "- x"),
        item(0, Marker::Number(1), "1. y"),
    ];
    assert_eq!(render_blocks(blocks), "- \\- x\n1. 1\\. y\n");
}

fn image(alt: &str, target: Option<&str>) -> Inline {
    Inline::Image {
        alt: alt.to_string(),
        target: target.map(|target| ImageTarget::Part(target.to_string())),
    }
}

#[test]
fn an_image_in_a_table_cell_escapes_pipes() {
    let table = table(vec![
        row(vec![text_cell("h")]),
        row(vec![cell(
            vec![body_of(vec![image("a|b", Some("m|n.png"))])],
            1,
        )]),
    ]);

    assert_eq!(
        render_blocks(vec![Block::Table(table)]),
        "| h |\n| --- |\n| ![a\\|b](m\\|n.png) |\n"
    );
}

#[test]
fn many_periods_after_a_long_number_render_in_one_pass() {
    let text = format!("{}{}", "1".repeat(200_000), ".".repeat(200_000));

    let output = render_inlines(vec![plain(&text)]);

    assert_eq!(output, format!("{text}\n"));
}
