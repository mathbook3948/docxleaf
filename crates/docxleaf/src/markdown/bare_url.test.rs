use crate::fixture::cases;
use crate::markdown::tests::link;
use crate::markdown::tests::plain;
use crate::markdown::tests::render_inlines;
use crate::markdown::tests::style;
use crate::markdown::tests::styled;
use crate::model::Inline;

use super::*;
use crate::work::Work;

fn linked(markdown: &str) -> Vec<&str> {
    github_links(markdown)
        .iter()
        .filter_map(|link| markdown.get(link.start..link.end))
        .collect()
}

#[test]
fn addresses_start_as_github_starts_them() {
    assert_eq!(linked("see http://a.com/x now"), ["http://a.com/x"]);
    assert_eq!(linked("1HTTPS://A.B/c"), ["HTTPS://A.B/c"]);
    assert_eq!(linked("(www.a.com/b) _www.c.d"), ["www.a.com/b", "www.c.d"]);
    assert!(linked("xhttp://a.com a.www.b.com -www.c.d Www.e.f WWW.g.h").is_empty());
}

#[test]
fn a_host_with_an_underscore_in_its_last_two_labels_is_not_linked() {
    assert!(linked("http://a_b.cd/x www.a.c_d http://_a.com http://-a.com").is_empty());
    assert_eq!(linked("http://a.b_c.d.com/x"), ["http://a.b_c.d.com/x"]);
    assert_eq!(linked("www.a.com\\~"), ["www.a.com\\"]);
    assert!(linked("www.a.com\\_b").is_empty());
}

cases! {
    linked;
    trailing_punctuation_parentheses_and_entities_are_left_out:
        "http://a.com/x_y.)"
        => ["http://a.com/x_y"],
        "http://a.com/(b))"
        => ["http://a.com/(b)"],
        "http://a.com/b&amp; x"
        => ["http://a.com/b"],
        "http://a.com/b\"> x<y"
        => ["http://a.com/b\">"];
}

#[test]
fn finding_links_is_linear_in_the_text() {
    for pattern in [
        "www.|",
        "http://\"",
        "www.a_",
        "(www.",
        "http://a)",
        "_www.a.b_",
    ] {
        let small = pattern.repeat(2000);
        let large = pattern.repeat(8000);
        let before = Work::BareUrl.count();
        github_links(&small);
        let small_work = Work::BareUrl.count().saturating_sub(before);
        let before = Work::BareUrl.count();
        github_links(&large);
        let large_work = Work::BareUrl.count().saturating_sub(before);
        assert!(
            large_work <= 5 * small_work + 64,
            "{pattern}: {small_work} then {large_work}"
        );
    }
}

cases! {
    render_inlines;
    a_bare_url_that_needs_escapes_is_written_as_a_link:
        vec![plain("see http://a.com/my_file. now")]
        => "see [http://a.com/my\\_file](http://a.com/my_file). now\n",
        vec![plain("(www.a.com/x_y)")]
        => "([www.a.com/x\\_y](http://www.a.com/x_y))\n";
    a_bare_url_after_text_already_written_is_written_as_a_link:
        vec![styled("a_b* ", style(true, false, false)), plain("at http://a.com/my_file!"), plain("[x]")]
        => "**a\\_b\\*** at [http://a.com/my\\_file\\!\\[x\\]](http://a.com/my_file![x])\n";
    a_bare_url_without_escapes_stays_text: vec![plain("see https://example.com/a/b. now")] => "see https://example.com/a/b. now\n";
    a_bare_url_before_an_escaped_character_is_written_as_a_link:
        vec![plain("http://a.b** and http://c.d<e>")]
        => "[http://a.b\\*](http://a.b*)\\* and [http://c.d](http://c.d)\\<e\\>\n";
    a_written_link_covers_what_github_would_link:
        vec![plain(r#"xmlns="http://x.org/a_b">"#)]
        => "xmlns=\"[http://x.org/a\\_b\"\\>](<http://x.org/a_b\"%3E>)\n",
        vec![plain("a.www.b.com/x_y see www.a_b.c_d/x_y")]
        => "a.www.b.com/x\\_y see www.a\\_b.c\\_d/x\\_y\n";
    a_bare_url_after_a_letter_or_inside_a_link_is_left_alone:
        vec![plain("xhttp://a.com/x_y")]
        => "xhttp://a.com/x\\_y\n",
        vec![link("http://t.org", vec![plain("http://a.com/x_y")])]
        => "[http://a.com/x\\_y](http://t.org)\n";
    a_mark_before_a_written_link_is_escaped:
        vec![plain("wow!http://a.com/x_y ^http://a.com/x_y")]
        => "wow\\![http://a.com/x\\_y](http://a.com/x_y) \\^[http://a.com/x\\_y](http://a.com/x_y)\n",
        vec![plain("a^"), link("http://t.org", vec![plain("b")])]
        => "a\\^[b](http://t.org)\n";
    an_entity_in_a_link_target_is_kept_as_written:
        vec![link("http://a.com/?a=1&amp;b=2&#65;", vec![plain("x")])]
        => "[x](http://a.com/?a=1&amp;amp;b=2&amp;#65;)\n",
        vec![plain("www.a.com/x_y?a=1&copy;b")]
        => "[www.a.com/x\\_y?a=1\\&copy;b](http://www.a.com/x_y?a=1&amp;copy;b)\n";
    a_line_break_after_an_address_does_not_join_github_s_link:
        vec![plain("visit http://a.org/"), Inline::LineBreak, plain("next")]
        => "visit http://a.org/  \nnext\n",
        vec![plain("a.b"), Inline::LineBreak, plain("c")]
        => "a.b\\\nc\n";
}

#[test]
fn a_bare_url_ending_in_many_parentheses_stays_linear() {
    let text = format!("http://a.com/x_y{}", ")".repeat(100_000));
    let output = render_inlines(vec![plain(&text)]);
    assert!(output.starts_with("[http://a.com/x\\_y](http://a.com/x_y)"));
    assert!(output.len() < 2 * text.len());
}
