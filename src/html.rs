use crate::item::{MenuItem, Params, Shape};

/// Why a menu could not be rendered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuError {
    /// A leaf has no route to link to (PHP fails inside `route()` here).
    MissingRoute { name: String },
    /// An item is its own ancestor (duplicate id or route in a parent chain).
    Cycle { route_or_id: String },
}

impl std::fmt::Display for MenuError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingRoute { name } => write!(f, "menu item `{name}` has no route"),
            Self::Cycle { route_or_id } => write!(f, "menu item `{route_or_id}` is its own ancestor"),
        }
    }
}

impl std::error::Error for MenuError {}

/// Renders the items as the `<li>` markup `@csgt/sidebar` expects, byte for byte like `Menu::getMenu()`
/// except that labels and icons are escaped (see ADR 0002).
///
/// `selected` is the route of the active leaf. `url` resolves a route name and its params to a URL,
/// `label` translates an item name.
pub fn render_html(
    items: &[MenuItem],
    selected: Option<&str>,
    url: impl Fn(&str, &Params) -> String,
    label: impl Fn(&str) -> String,
) -> Result<String, MenuError> {
    let mut renderer = Renderer {
        items,
        selected,
        url,
        label,
        branches: 0,
        path: Vec::new(),
    };
    let mut active = false;

    renderer.level(&roots(items), "[data-csgt-sidebar-menu]", &mut active)
}

/// Roots are the items whose parent is 0 (ids) or none (routes), in the shape of the first item.
fn roots(items: &[MenuItem]) -> Vec<&MenuItem> {
    let by_route = matches!(items.first().map(|item| &item.shape), Some(Shape::Routes { .. }));
    items
        .iter()
        .filter(|item| match &item.shape {
            Shape::Ids { parent_id, .. } => !by_route && *parent_id == 0,
            Shape::Routes { parent_route, .. } => by_route && parent_route.is_none(),
        })
        .collect()
}

struct Renderer<'a, U, L> {
    items: &'a [MenuItem],
    selected: Option<&'a str>,
    url: U,
    label: L,
    branches: usize,
    /// Keys of the branches being rendered, outermost first.
    path: Vec<String>,
}

impl<'a, U: Fn(&str, &Params) -> String, L: Fn(&str) -> String> Renderer<'a, U, L> {
    fn level(&mut self, level: &[&MenuItem], parent_selector: &str, active: &mut bool) -> Result<String, MenuError> {
        let mut html = String::new();
        for item in level {
            let children = self.children_of(item);
            let is_branch = match &item.shape {
                Shape::Routes { has_children, .. } => *has_children,
                Shape::Ids { .. } => !children.is_empty(),
            };
            html += &if is_branch {
                self.branch(item, &children, parent_selector, active)?
            } else {
                self.leaf(item, active)?
            };
        }

        Ok(html)
    }

    fn children_of(&self, parent: &MenuItem) -> Vec<&'a MenuItem> {
        self.items
            .iter()
            .filter(|item| match (&parent.shape, &item.shape) {
                (Shape::Ids { id, .. }, Shape::Ids { parent_id, .. }) => parent_id == id,
                (Shape::Routes { .. }, Shape::Routes { parent_route, .. }) => {
                    parent.route.is_some() && parent_route == &parent.route
                }
                _ => false,
            })
            .collect()
    }

    fn leaf(&self, item: &MenuItem, active: &mut bool) -> Result<String, MenuError> {
        let route = item.route.as_deref().ok_or_else(|| MenuError::MissingRoute {
            name: item.name.clone(),
        })?;
        let is_active = self.selected == Some(route);
        *active |= is_active;
        let state = if is_active {
            r#" active" aria-current="page"#
        } else {
            ""
        };

        Ok(format!(
            r#"<li class="nav-item"><a href="{}" class="nav-link d-flex align-items-baseline gap-2{state}">{}</a></li>"#,
            (self.url)(route, &item.params),
            self.label(item),
        ))
    }

    fn branch(
        &mut self,
        item: &MenuItem,
        children: &[&MenuItem],
        parent_selector: &str,
        active: &mut bool,
    ) -> Result<String, MenuError> {
        let key = item.key();
        if self.path.contains(&key) {
            return Err(MenuError::Cycle { route_or_id: key });
        }
        self.path.push(key);
        self.branches += 1;
        let id = format!("csgt-menu-branch-{}", self.branches);
        let mut has_active = false;
        let children = self.level(children, &format!("#{id}"), &mut has_active)?;
        self.path.pop();
        *active |= has_active;
        let (collapsed, expanded, show) = if has_active {
            ("", "true", " show")
        } else {
            (" collapsed", "false", "")
        };

        Ok(format!(
            r##"<li class="nav-item"><button type="button" class="nav-link w-100 text-start d-flex align-items-baseline gap-2{collapsed}" data-bs-toggle="collapse" data-bs-target="#{id}" aria-controls="{id}" aria-expanded="{expanded}">{}<span class="dropdown-toggle ms-auto" aria-hidden="true"></span></button><ul id="{id}" class="nav flex-column flex-nowrap collapse{show} ms-3 ps-2 border-start" data-bs-parent="{parent_selector}">{children}</ul></li>"##,
            self.label(item),
        ))
    }

    fn label(&self, item: &MenuItem) -> String {
        let icon = item.icon_classes().map_or_else(String::new, |icon| {
            format!(r#"<i class="nav-icon {}"></i>"#, escape(icon))
        });

        format!("{icon}<span>{}</span>", escape(&(self.label)(&item.name)))
    }
}

fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            other => escaped.push(other),
        }
    }

    escaped
}
