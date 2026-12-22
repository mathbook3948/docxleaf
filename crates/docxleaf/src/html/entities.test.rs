use super::*;
use crate::fixture::cases;

#[test]
fn the_table_is_sorted_for_binary_search() {
    assert!(NAMED.windows(2).all(|pair| match pair {
        [first, second] => first.0 < second.0,
        _ => true,
    }));
}

cases! {
    named;
    names_are_case_sensitive: "Eacute" => Some('É'), "eacute" => Some('é'), "EACUTE" => None, "apos" => Some('\'');
}
