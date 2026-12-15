# Changelog

All notable changes to this package are documented here. Versions follow the `laravel-rust` minor they support (`0.3.x` ↔ `laravel-rust 0.3`).

## Unreleased

- Repository created from the csgt package template.
- Add `MenuItem` (ids and routes shapes), `render_html` (parity with `Menu::getMenu()`), `nodes`/`Node` (parity with `Utils\Menu::tree()`), `Params` and `MenuError`.
- `render_html` and `nodes` return `MenuError::Cycle` instead of recursing forever on a parent cycle; `nodes` returns `Result<Vec<Node>, MenuError>` ([ADR 0003](docs/decisions/0003-detect-parent-cycles.md)).
- Labels and icons are HTML-escaped, unlike PHP ([ADR 0002](docs/decisions/0002-escape-menu-labels.md)).
- Parity harness also installs `csgt/utils` `10.1.1`; 14 new parity cases.
