use super::*;
use crate::fixture::cases;

fn render(items: &[(u8, Option<u32>, &str)]) -> String {
    let mut list = CellList::default();
    for (depth, number, text) in items {
        list.push(*depth, *number, text);
    }
    list.finish()
}

cases! {
    render;
    a_flat_bullet_list_is_one_ul: &[(0, None, "a"), (0, None, "b")] => "<ul><li>a</li><li>b</li></ul>";
    a_numbered_list_starts_at_its_first_number_and_counts_on:
        &[(0, Some(1), "a"), (0, Some(2), "b")]
        => "<ol><li>a</li><li>b</li></ol>",
        &[(0, Some(3), "a"), (0, Some(4), "b")]
        => "<ol start=\"3\"><li>a</li><li>b</li></ol>";
    a_number_that_breaks_the_count_starts_a_new_list: &[(0, Some(1), "a"), (0, Some(1), "b")] => "<ol><li>a</li></ol><ol><li>b</li></ol>";
    a_change_of_kind_at_one_depth_starts_a_new_list: &[(0, None, "a"), (0, Some(1), "b")] => "<ul><li>a</li></ul><ol><li>b</li></ol>";
    deeper_items_nest_inside_the_open_item:
        &[(0, None, "a"), (1, Some(1), "b"), (0, None, "c")]
        => "<ul><li>a<ol><li>b</li></ol></li><li>c</li></ul>";
    a_jump_in_depth_opens_one_level:
        &[(0, None, "a"), (5, None, "b"), (2, None, "c")]
        => "<ul><li>a<ul><li>b</li></ul><ul><li>c</li></ul></li></ul>";
    a_list_that_starts_deep_has_no_wrapper_levels: &[(4, None, "a")] => "<ul><li>a</li></ul>";
}

#[test]
fn no_items_give_nothing() {
    assert!(CellList::default().is_empty());
    assert_eq!(CellList::default().finish(), "");
}

#[test]
fn many_items_and_levels_give_linear_output() {
    let count = 20_000usize;
    let flat: Vec<(u8, Option<u32>, &str)> = (0..count).map(|_| (0, None, "x")).collect();
    let flat_len = render(&flat).len();
    assert_eq!(flat_len, "<ul></ul>".len() + count * "<li>x</li>".len());

    let mut list = CellList::default();
    for index in 0..count {
        list.push(u8::try_from(index % 256).unwrap_or(0), None, "x");
    }
    let zigzag = list.finish();
    assert!(zigzag.len() <= count * ("<ul><li>x</li></ul>".len() + "</li>".len()));
}
