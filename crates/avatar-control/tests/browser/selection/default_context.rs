use avatar_control::browser::{PageTarget, select_default_context_page};

use super::super::support::page_in;

const MEET: &str = "meet.example/abc";
const MEET_ADDRESS: &str = "https://meet.example/abc";

fn chosen(targets: &[PageTarget], other_contexts: &[&str]) -> Option<String> {
    let others: Vec<String> = other_contexts
        .iter()
        .map(|context| (*context).to_owned())
        .collect();
    select_default_context_page(targets, MEET, &others).map(|found| found.id.clone())
}

#[test]
fn a_page_only_in_another_context_is_still_chosen() {
    let targets = [page_in("private", MEET_ADDRESS, "incognito")];
    assert_eq!(chosen(&targets, &["incognito"]).as_deref(), Some("private"));
}

#[test]
fn the_default_page_is_chosen_after_a_page_in_another_context() {
    let targets = [
        page_in("private", MEET_ADDRESS, "incognito"),
        page_in("host", MEET_ADDRESS, "default"),
    ];
    assert_eq!(chosen(&targets, &["incognito"]).as_deref(), Some("host"));
}

#[test]
fn the_first_of_several_default_pages_wins() {
    let targets = [
        page_in("private", MEET_ADDRESS, "incognito"),
        page_in("first", MEET_ADDRESS, "default"),
        page_in("second", MEET_ADDRESS, "default"),
    ];
    assert_eq!(chosen(&targets, &["incognito"]).as_deref(), Some("first"));
}

#[test]
fn the_first_of_several_pages_in_other_contexts_wins() {
    let targets = [
        page_in("first", MEET_ADDRESS, "one"),
        page_in("second", MEET_ADDRESS, "two"),
    ];
    assert_eq!(chosen(&targets, &["one", "two"]).as_deref(), Some("first"));
}

#[test]
fn pages_of_other_sites_never_count_as_default() {
    let targets = [
        page_in("elsewhere", "https://elsewhere.example/", "default"),
        page_in("private", MEET_ADDRESS, "incognito"),
    ];
    assert_eq!(chosen(&targets, &["incognito"]).as_deref(), Some("private"));
}

#[test]
fn without_a_matching_page_nothing_is_chosen() {
    let targets = [page_in(
        "elsewhere",
        "https://elsewhere.example/",
        "default",
    )];
    assert_eq!(chosen(&targets, &[]), None);
}
