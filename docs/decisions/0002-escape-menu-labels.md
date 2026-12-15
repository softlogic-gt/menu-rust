# 0002. Escape menu labels and icons

- Status: accepted
- Date: 2026-12-15

## Context

`Csgt\Menu\Menu::getMenu()` (`v9.0.2`) writes `__($level['name'])` and `$level['icon']` into the markup without escaping (case `labels-unescaped-in-php`). Names normally come from seeders, but translations and database edits can contain `<`, `&` or quotes, and an icon is placed inside a `class="..."` attribute. Unescaped, a stray `"` breaks the markup and a hostile value injects HTML.

## Decision

`render_html` escapes the translated label and the icon (`&`, `<`, `>`, `"`, `'` become `&amp;`, `&lt;`, `&gt;`, `&quot;`, `&#39;`). The label is escaped after the caller's translator runs. Output is identical to PHP whenever the text has none of those characters (case `names-plain-labels`). `nodes` does not escape: its output is JSON data and the consumer (`@csgt/sidebar`) decides how to render it.

URLs are not escaped; they come from the caller's router, which percent-encodes.

## Consequences

- Labels that deliberately carry markup (for example `Q&A` written as `Q&amp;A`, or an inline `<b>`) are shown literally. Such a label must be changed in the data.
- The output differs from PHP for those inputs; the difference is a `changed` row in [parity.md](../parity.md).
