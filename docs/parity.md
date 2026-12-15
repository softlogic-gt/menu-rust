# Parity with `csgt/menu` `v9.0.2`

One row per PHP feature. Status: `todo`, `done`, `changed` (done, deliberately different), `moved` (belongs to another package), or `dropped` (with the reason).

`Csgt\Utils\Menu::tree()` comes from `csgt/utils` `v10.1.1` (installed in `parity/composer.json`).

## Names

| PHP | Rust |
|---|---|
| `Menu::getMenu($collection)` | `render_html(items, selected, url, label)` |
| `session('menu-selected')` | `selected: Option<&str>` argument |
| `route($name, $params)` | `url` closure |
| `__($name)` | `label` closure |
| `Utils\Menu::tree($items, $selected)` | `nodes(items, selected, url, label) -> Result<Vec<Node>, MenuError>` |
| array item with `id`/`parent_id` | `MenuItem::by_id(id, parent_id, name)` |
| array item with `route`/`parent_route`/`has_children` | `MenuItem::by_route(route, parent_route, name, has_children)` |
| `icon`, `params` keys | `.icon()`, `.params()` |

## Features

| PHP | Rust | Test | Status |
|---|---|---|---|
| Shape detected from the first item's `parent_route` key | shape of the first item | `names_nested_with_active_leaf`, `ids_nested_with_active_leaf` | done |
| Empty collection renders `''` | empty slice renders `""` | `empty_menu_renders_nothing` | done |
| Leaf markup, `active` + `aria-current="page"` | `Renderer::leaf` | `ids_flat_without_active_leaf`, `ids_nested_with_active_leaf` | done |
| Branch markup, `csgt-menu-branch-N` numbered depth first | `Renderer::branch` | `ids_three_levels_opens_every_ancestor_of_the_active_leaf` | done |
| `collapsed` / `show` / `aria-expanded`, open ancestors | `Renderer::branch` | `ids_three_levels_opens_every_ancestor_of_the_active_leaf` | done |
| `data-bs-parent` chain | `Renderer::level` | `ids_three_levels_opens_every_ancestor_of_the_active_leaf` | done |
| Ids shape: branch when children exist | `Renderer::level` | `ids_nested_with_active_leaf` | done |
| Names shape: `has_children` trusted (empty branch, or children dropped) | `Renderer::level` | `names_trust_has_children_flag` | done |
| Route params passed to `route()` | `url(route, params)` | `route_params_fill_the_url` | done |
| Icon `null` or `''` renders no `<i>` | `MenuItem::icon_classes` | `missing_icon_renders_no_icon_element`, `empty_icon_renders_no_icon_element` | done |
| Name and icon written raw | escaped, see [ADR 0002](decisions/0002-escape-menu-labels.md) | `labels_and_icons_are_escaped_unlike_php`, `plain_labels_match_php_although_we_escape` | changed |
| Leaf without a route: `route(null)` throws | `MenuError::MissingRoute` | `a_leaf_without_a_route_is_an_error` | changed |
| Items of the other shape, `parent_id` loose comparison (`null == 0`) | items of the other shape are ignored; ids are `u64` | none | dropped (PHP accident, not a feature) |
| `tree()`: `{label, icon, url, active, children}` | `Node` | `active_leaf_activates_its_branch` | done |
| `tree()`: branch `url` null, branch active when a child is | `nodes` | `every_ancestor_of_the_active_leaf_is_active` | done |
| `tree()`: nothing selected, nothing active | `nodes` | `nothing_selected_means_nothing_active` | done |
| `tree()`: `has_children` trusted, leaves still list children, icon `null` is `''` | `nodes` | `has_children_flag_decides_branch_or_leaf` | done |
| `tree()` ignores `params` | `url` takes the route only | `active_leaf_activates_its_branch` | done |
| `Utils\Menu::menu()`, `nodes()`, `json()`, `menuForRole()` (auth, cache, DB, request) | built on this crate | none | moved: → csgt-cancerbero, feature `menu` (phase 3) |
| Parent cycle recurses forever | `MenuError::Cycle`, see [ADR 0003](decisions/0003-detect-parent-cycles.md) | `repeated_id_in_a_branch_path_is_a_cycle`, `an_id_that_is_its_own_parent_is_a_cycle`, `a_route_that_is_its_own_parent_is_a_cycle`, `a_route_cycle_through_two_branches_is_a_cycle` (html); `a_route_that_is_its_own_parent_is_a_cycle`, `a_cycle_through_two_routes_is_a_cycle` (nodes) | changed |
