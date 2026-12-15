mod common;

use common::{fixture, items, label};
use csgt_menu::nodes;

fn route_url(route: &str) -> String {
    common::url(route, &Default::default())
}

fn assert_parity(case: &str) {
    let fixture = fixture(case);
    let tree = nodes(
        &items(&fixture["items"]),
        fixture["selected"].as_str(),
        route_url,
        label,
    );

    assert_eq!(
        serde_json::to_value(tree.expect("no cycle")).expect("serializes"),
        fixture["nodes"],
        "case {case}"
    );
}

#[test]
fn active_leaf_activates_its_branch() {
    assert_parity("nodes-nested-active");
}

#[test]
fn nothing_selected_means_nothing_active() {
    assert_parity("nodes-no-selected");
}

#[test]
fn has_children_flag_decides_branch_or_leaf() {
    assert_parity("nodes-has-children-mismatch");
}

#[test]
fn every_ancestor_of_the_active_leaf_is_active() {
    assert_parity("nodes-three-levels-active-deep");
}

fn route_cycle(items: &[csgt_menu::MenuItem]) -> Result<Vec<csgt_menu::Node>, csgt_menu::MenuError> {
    nodes(items, None, route_url, label)
}

#[test]
fn a_route_that_is_its_own_parent_is_a_cycle() {
    use csgt_menu::{MenuError, MenuItem};
    let items = [
        MenuItem::by_route("a", None, "A", true),
        MenuItem::by_route("a", Some("a".to_string()), "A itself", true),
    ];

    assert_eq!(
        route_cycle(&items),
        Err(MenuError::Cycle {
            route_or_id: "a".to_string()
        })
    );
}

#[test]
fn a_cycle_through_two_routes_is_a_cycle() {
    use csgt_menu::{MenuError, MenuItem};
    let items = [
        MenuItem::by_route("a", None, "A", true),
        MenuItem::by_route("b", Some("a".to_string()), "B", true),
        MenuItem::by_route("a", Some("b".to_string()), "A again", true),
    ];

    assert_eq!(
        route_cycle(&items),
        Err(MenuError::Cycle {
            route_or_id: "a".to_string()
        })
    );
}
