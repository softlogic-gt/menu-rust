# Using csgt-menu

The crate has no router and no translator. You pass two closures: one resolves a route name (and its params) to a URL, the other translates an item name.

## Items

A menu is a flat `Vec<MenuItem>`. The first item decides the shape of the whole list.

```rust
use csgt_menu::MenuItem;

// ids shape: roots have parent_id 0; an item is a branch when others point at its id.
let items = vec![
    MenuItem::by_id(1, 0, "Home").route("index.index").icon("fas fa-home"),
    MenuItem::by_id(2, 0, "Catalogs").icon("fa fa-book"),
    MenuItem::by_id(3, 2, "Users").route("users.show").params([("id".to_string(), "5".to_string())]),
];

// routes shape: roots have no parent_route; has_children is trusted, not derived.
let items = vec![
    MenuItem::by_route("catalogs", None, "Catalogs", true),
    MenuItem::by_route("catalogs.users.index", Some("catalogs".to_string()), "Users", false),
];
```

## HTML

```rust
use csgt_menu::render_html;

let html = render_html(
    &items,
    Some("catalogs.users.index"),               // route of the active leaf
    |route, params| my_router.url(route, params), // route + params -> URL
    |name| my_translator.get(name),              // name -> label
)?;
```

Render `html` inside `<ul data-csgt-sidebar-menu>`. The active leaf gets `active` and `aria-current="page"`; its ancestors get `show` and `aria-expanded="true"`. Labels and icons are escaped ([ADR 0002](decisions/0002-escape-menu-labels.md)). A leaf without a route returns `MenuError::MissingRoute`; an item that is its own ancestor returns `MenuError::Cycle` ([ADR 0003](decisions/0003-detect-parent-cycles.md)).

## JSON for `<csgt-layout :menu>`

```rust
use csgt_menu::nodes;

let tree = nodes(&items, Some("catalogs.users.index"), |route| my_router.url(route), |name| name.to_string())?;
let json = serde_json::to_string(&tree)?; // [{label, icon, url, active, children}]
```

Only routes-shape items take part. Branches have `url: null`. `nodes` returns `Result` and fails with `MenuError::Cycle` like `render_html`.
