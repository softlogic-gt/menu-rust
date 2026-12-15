# 0003. Fail on parent cycles instead of recursing forever

- Status: accepted
- Date: 2026-12-15

## Context

Both PHP builders recurse over `id`/`parent_id` or `route`/`parent_route`. With a repeated id or route in an ancestor chain (for example a route that is its own parent) the recursion never ends. In PHP that fails one request; in a Rust server a stack overflow aborts the whole process.

## Decision

`render_html` and `nodes` track the keys (id or route) of the branches on the current path and stop on a repeat with `MenuError::Cycle { route_or_id }`. `nodes` therefore returns `Result<Vec<Node>, MenuError>`. Cycles not reachable from a root are never visited, as in PHP.

## Consequences

- Callers handle one more error; a bad menu row yields an error response, not a crash.
- The check costs a scan of the current path per branch, which is at most the tree depth.
