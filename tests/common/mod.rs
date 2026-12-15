use std::path::PathBuf;

/// The `output` that `parity/run.sh` recorded from the PHP package for this case.
#[allow(dead_code)]
pub fn fixture(case: &str) -> serde_json::Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("parity/fixtures/{case}.json"));
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("missing fixture {}: {error}. Run parity/run.sh", path.display()));
    let mut fixture: serde_json::Value = serde_json::from_str(&text).expect("fixture is valid JSON");

    fixture["output"].take()
}

use csgt_menu::{MenuItem, Params};

/// Route templates of the Laravel apps the parity cases ran in.
const ROUTES: &[(&str, &str)] = &[
    ("users.show", "/users/{id}"),
    ("roles.edit", "/roles/{role}/edit"),
    ("index.index", "/home"),
    ("catalogs.users.index", "/catalogs/users"),
    ("catalogs.roles.index", "/catalogs/roles"),
    ("reports.sales.index", "/reports/sales"),
    ("reports.2024.index", "/reports/2024"),
    ("users.index", "/users"),
    ("roles.index", "/roles"),
    ("tools.index", "/tools"),
    ("lonely.index", "/lonely"),
    ("parent.index", "/parent"),
    ("child.index", "/child"),
    ("a1a.index", "/a1a"),
    ("a1b.index", "/a1b"),
    ("a2.index", "/a2"),
    ("b1.index", "/b1"),
    ("c.index", "/c"),
];

/// Laravel's `route($name, $params)` for the cases: fills `{placeholders}`, appends the rest as a query string.
#[allow(dead_code)]
pub fn url(route: &str, params: &Params) -> String {
    let (_, template) = ROUTES
        .iter()
        .find(|(name, _)| *name == route)
        .unwrap_or_else(|| panic!("unknown route {route}"));
    let mut path = (*template).to_string();
    let mut query = Vec::new();
    for (key, value) in params {
        let placeholder = format!("{{{key}}}");
        if path.contains(&placeholder) {
            path = path.replace(&placeholder, value);
        } else {
            query.push(format!("{key}={value}"));
        }
    }
    let query = if query.is_empty() {
        String::new()
    } else {
        format!("?{}", query.join("&"))
    };

    format!("http://localhost{path}{query}")
}

/// `__($name)` with no translations loaded.
#[allow(dead_code)]
pub fn label(name: &str) -> String {
    name.to_string()
}

/// Builds the items a case recorded, in the shape its first item has.
#[allow(dead_code)]
pub fn items(value: &serde_json::Value) -> Vec<MenuItem> {
    value.as_array().expect("items array").iter().map(item).collect()
}

fn item(value: &serde_json::Value) -> MenuItem {
    let text = |key: &str| value[key].as_str().map(str::to_string);
    let name = text("name").expect("name");
    let mut item = if value.get("parent_route").is_some() {
        let parent = text("parent_route");
        MenuItem::by_route(
            text("route").expect("route"),
            parent,
            name,
            value["has_children"].as_bool().expect("has_children"),
        )
    } else {
        let mut item = MenuItem::by_id(
            value["id"].as_u64().expect("id"),
            value["parent_id"].as_u64().expect("parent_id"),
            name,
        );
        if let Some(route) = text("route") {
            item = item.route(route);
        }
        item
    };
    if let Some(icon) = text("icon") {
        item = item.icon(icon);
    }
    if let Some(params) = value["params"].as_object() {
        item = item.params(
            params
                .iter()
                .map(|(key, value)| (key.clone(), value.as_str().expect("param").to_string())),
        );
    }

    item
}
