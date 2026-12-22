use super::*;
use crate::fixture::cases;

fn tokens(text: &str) -> Vec<Token<'_>> {
    Tokens::new(text).collect()
}

fn start(name: &str, attributes: &[(&str, &str)]) -> Token<'static> {
    Token::Start(Tag {
        name: name.to_string(),
        attributes: attributes
            .iter()
            .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
            .collect(),
    })
}

cases! {
    tokens;
    tags_lower_their_names_and_keep_the_first_duplicate_attribute:
        r#"<P Class="a" class='b' hidden data-x=y>hi</P>"#
        => vec![ start("p", &[("class", "a"), ("hidden", ""), ("data-x", "y")]), Token::Text("hi"), Token::End("p".to_string()), ];
    comments_and_declarations_are_skipped: "<!DOCTYPE html><!-- <p>no</p> --><?xml x?>yes" => vec![Token::Text("yes")];
    raw_text_runs_to_its_own_end_tag:
        "<script>if (a < b) { x = '</p>'; }</SCRIPT>after"
        => vec![ start("script", &[]), Token::Text("if (a < b) { x = '</p>'; }"), Token::End("script".to_string()), Token::Text("after"), ];
}

#[test]
fn a_stray_angle_bracket_is_text() {
    let text: String = tokens("a < b <3")
        .into_iter()
        .filter_map(|token| match token {
            Token::Text(text) => Some(text),
            _ => None,
        })
        .collect();
    assert_eq!(text, "a < b <3");
}

cases! {
    decode_entities;
    entities_decode_by_name_and_number: "&lt;&#65;&#x42;&#150;&nbsp;&AElig;&bogus;&amp" => "<AB\u{2013}\u{a0}Æ&bogus;&amp";
    a_null_or_out_of_range_reference_becomes_a_replacement: "&#0;&#x110000;&#x0E;&#31;" => "\u{fffd}\u{fffd}\u{fffd}\u{fffd}";
    an_overlong_number_is_one_replacement: "&#1234567890123;x&#x00000000000041;" => "\u{fffd}xA";
}
