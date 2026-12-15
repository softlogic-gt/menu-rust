use serde::Serialize;

use crate::MenuError;
use crate::item::{MenuItem, Shape};

/// A menu entry for `<csgt-layout :menu="...">`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Node {
    pub label: String,
    pub icon: String,
    /// `None` (JSON `null`) for branches.
    pub url: Option<String>,
    pub active: bool,
    pub children: Vec<Node>,
}

/// Builds the JSON menu tree like `Csgt\Utils\Menu::tree()`. Only items of the routes shape
/// ([`MenuItem::by_route`]) take part. A leaf is active when its route is `selected`; a branch,
/// when any child is. Children are listed for leaves too, as in PHP.
///
/// Fails with [`MenuError::Cycle`] when a route is its own ancestor.
pub fn nodes(
    items: &[MenuItem],
    selected: Option<&str>,
    url: impl Fn(&str) -> String,
    label: impl Fn(&str) -> String,
) -> Result<Vec<Node>, MenuError> {
    let builder = Builder {
        items,
        selected,
        url,
        label,
    };

    builder.tree(None, &mut Vec::new())
}

struct Builder<'a, U, L> {
    items: &'a [MenuItem],
    selected: Option<&'a str>,
    url: U,
    label: L,
}

impl<U: Fn(&str) -> String, L: Fn(&str) -> String> Builder<'_, U, L> {
    /// `path` holds the routes of the ancestors of `parent`, outermost first.
    fn tree(&self, parent: Option<&str>, path: &mut Vec<String>) -> Result<Vec<Node>, MenuError> {
        let mut level = Vec::new();
        for item in self.items {
            let (
                Shape::Routes {
                    parent_route,
                    has_children,
                },
                Some(route),
            ) = (&item.shape, &item.route)
            else {
                continue;
            };
            if parent_route.as_deref() != parent {
                continue;
            }
            if path.contains(route) {
                return Err(MenuError::Cycle {
                    route_or_id: route.clone(),
                });
            }
            path.push(route.clone());
            let children = self.tree(Some(route), path)?;
            path.pop();

            level.push(Node {
                label: (self.label)(&item.name),
                icon: item.icon.clone().unwrap_or_default(),
                url: (!has_children).then(|| (self.url)(route)),
                active: if *has_children {
                    children.iter().any(|child| child.active)
                } else {
                    self.selected == Some(route)
                },
                children,
            });
        }

        Ok(level)
    }
}
