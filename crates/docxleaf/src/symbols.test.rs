use super::*;
use crate::fixture::cases;

cases! {
    to_unicode;
    symbol_alpha_is_greek_alpha: "Symbol", 0xF061 => Some('\u{3b1}'), "Symbol", 0x61 => Some('\u{3b1}');
    wingdings_checked_box: "Wingdings", 0xF0FE => Some('\u{2611}'), "Wingdings", 0xFE => Some('\u{2611}');
    the_font_name_ignores_case_and_surrounding_space: "  wingdings ", 0xF0FE => Some('\u{2611}'), "SYMBOL", 0xF061 => Some('\u{3b1}');
    an_unknown_glyph_maps_nothing:
        "Symbol", 0xF060
        => None,
        "Symbol", 0xF0F0
        => None,
        "Wingdings", 0xF0C0
        => None,
        "Symbol", 0x1F
        => None;
    codes_outside_the_glyph_range_map_nothing:
        "Symbol", 0x3b1
        => None,
        "Symbol", 0xF100
        => None,
        "Symbol", 0xF01F
        => None,
        "Symbol", u32::MAX
        => None;
    wingdings_2_check_boxes_and_bullets_read:
        "Wingdings 2", 0xF052
        => Some('\u{2611}'),
        "Wingdings 2", 0x54
        => Some('\u{2612}'),
        "Wingdings", 0x9F
        => Some('\u{2022}');
}

#[test]
fn an_unknown_font_maps_nothing() {
    assert_eq!(to_unicode("Calibri", 0xF061), None);
    assert!(!is_symbol_font("Wingdings 3"));
    assert!(is_symbol_font("Symbol"));
}

#[test]
fn the_tables_are_sorted_without_duplicates() {
    for table in [&SYMBOL[..], &WINGDINGS[..]] {
        assert!(table.windows(2).all(|pair| pair[0].0 < pair[1].0));
    }
}

#[test]
fn every_mapped_character_is_a_document_character() {
    for table in [&SYMBOL[..], &WINGDINGS[..]] {
        assert!(table.iter().all(|entry| is_document_char(entry.1)));
    }
}

cases! {
    convert_text;
    text_converts_character_by_character:
        "Symbol", "ab"
        => "\u{3b1}\u{3b2}",
        "Symbol", "a\u{f062}\u{20ac}`"
        => "\u{3b1}\u{3b2}\u{20ac}",
        "Calibri", "ab"
        => "ab";
    spaces_between_glyphs_stay: "Wingdings", "\u{fc} \u{fc}\u{f020}\u{fe}" => "\u{2713} \u{2713} \u{2611}";
}

cases! {
    without_private_use;
    private_use_characters_leave_text_in_other_fonts: "a\u{f0b7}b\u{e000}c".to_string() => "abc", "plain".to_string() => "plain";
}
