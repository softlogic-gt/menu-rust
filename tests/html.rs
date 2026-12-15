mod common;

use common::{fixture, items, label, url};
use csgt_menu::{MenuError, MenuItem, render_html};

/// Renders the case's recorded items and compares with the HTML PHP produced.
fn assert_parity(case: &str) {
    let fixture = fixture(case);
    let html = render_html(&items(&fixture["items"]), fixture["selected"].as_str(), url, label).expect("renders");

    assert_eq!(html, fixture["html"].as_str().expect("html"), "case {case}");
}

#[test]
fn ids_nested_with_active_leaf() {
    assert_parity("ids-nested-active");
}

#[test]
fn ids_flat_without_active_leaf() {
    assert_parity("ids-flat-no-active");
}

#[test]
fn ids_three_levels_opens_every_ancestor_of_the_active_leaf() {
    assert_parity("ids-three-levels-active-deep");
}

#[test]
fn names_nested_with_active_leaf() {
    assert_parity("names-nested-active");
}

#[test]
fn names_trust_has_children_flag() {
    assert_parity("names-has-children-without-children");
}

#[test]
fn route_params_fill_the_url() {
    assert_parity("params");
}

#[test]
fn empty_icon_renders_no_icon_element() {
    assert_parity("icon-empty-string");
}

#[test]
fn missing_icon_renders_no_icon_element() {
    assert_parity("icon-null");
}

#[test]
fn empty_menu_renders_nothing() {
    assert_parity("empty");
}

#[test]
fn plain_labels_match_php_although_we_escape() {
    assert_parity("names-plain-labels");
}

#[test]
fn labels_and_icons_are_escaped_unlike_php() {
    let php = fixture("labels-unescaped-in-php");
    let html = render_html(&items(&php["items"]), php["selected"].as_str(), url, label).expect("renders");

    assert!(
        php["html"]
            .as_str()
            .unwrap()
            .contains("<span>Q&A <b>\"tools\"</b> it's</span>"),
        "PHP writes the name raw"
    );
    assert!(html.contains("<span>Q&amp;A &lt;b&gt;&quot;tools&quot;&lt;/b&gt; it&#39;s</span>"));
    assert!(html.contains(r#"<i class="nav-icon fa&quot; onclick=&quot;x"></i>"#));
}

#[test]
fn the_label_is_escaped_after_translation() {
    let items = [MenuItem::by_id(1, 0, "greeting").route("index.index")];
    let html = render_html(&items, None, url, |_| "<b>".to_string()).expect("renders");

    assert!(html.contains("<span>&lt;b&gt;</span>"));
}

#[test]
fn a_leaf_without_a_route_is_an_error() {
    let items = [MenuItem::by_id(1, 0, "Broken")];

    assert_eq!(
        render_html(&items, None, url, label),
        Err(MenuError::MissingRoute {
            name: "Broken".to_string()
        })
    );
}

#[test]
fn a_branch_may_have_no_route() {
    let items = [
        MenuItem::by_id(1, 0, "Group"),
        MenuItem::by_id(2, 1, "Home").route("index.index"),
    ];

    assert!(render_html(&items, Some("index.index"), url, label).is_ok());
}

#[test]
fn the_missing_route_error_names_the_item() {
    let error = MenuError::MissingRoute {
        name: "Broken".to_string(),
    };

    assert_eq!(error.to_string(), "menu item `Broken` has no route");
}

fn cycle(id: &str) -> Result<String, MenuError> {
    Err(MenuError::Cycle {
        route_or_id: id.to_string(),
    })
}

#[test]
fn repeated_id_in_a_branch_path_is_a_cycle() {
    let items = [
        MenuItem::by_id(1, 0, "A"),
        MenuItem::by_id(2, 1, "B"),
        MenuItem::by_id(1, 2, "A again"),
    ];

    assert_eq!(render_html(&items, None, url, label), cycle("1"));
}

#[test]
fn an_id_that_is_its_own_parent_is_a_cycle() {
    let items = [MenuItem::by_id(1, 0, "A"), MenuItem::by_id(1, 1, "A itself")];

    assert_eq!(render_html(&items, None, url, label), cycle("1"));
}

#[test]
fn a_route_that_is_its_own_parent_is_a_cycle() {
    let items = [
        MenuItem::by_route("a", None, "A", true),
        MenuItem::by_route("a", Some("a".to_string()), "A itself", true),
    ];

    assert_eq!(render_html(&items, None, url, label), cycle("a"));
}

#[test]
fn a_route_cycle_through_two_branches_is_a_cycle() {
    let items = [
        MenuItem::by_route("a", None, "A", true),
        MenuItem::by_route("b", Some("a".to_string()), "B", true),
        MenuItem::by_route("a", Some("b".to_string()), "A again", true),
    ];

    assert_eq!(render_html(&items, None, url, label), cycle("a"));
}
