use std::collections::BTreeMap;

/// Route parameters, as Laravel's `route($name, $params)` takes them.
pub type Params = BTreeMap<String, String>;

/// One row of the flat menu list.
///
/// A list uses one of two tree shapes, chosen by its first item (as in PHP):
/// [`MenuItem::by_id`] links children to parents by `id`/`parent_id`,
/// [`MenuItem::by_route`] by `route`/`parent_route`. Items of the other shape are ignored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuItem {
    pub(crate) name: String,
    pub(crate) route: Option<String>,
    pub(crate) icon: Option<String>,
    pub(crate) params: Params,
    pub(crate) shape: Shape,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Shape {
    Ids {
        id: u64,
        parent_id: u64,
    },
    Routes {
        parent_route: Option<String>,
        has_children: bool,
    },
}

impl MenuItem {
    /// An item of the ids shape. Roots have `parent_id` 0. Set its [`route`](Self::route) unless it is a branch.
    pub fn by_id(id: u64, parent_id: u64, name: impl Into<String>) -> Self {
        Self::new(name.into(), None, Shape::Ids { id, parent_id })
    }

    /// An item of the routes shape. Roots have no `parent_route`.
    /// `has_children` is trusted, not derived from the list.
    pub fn by_route(
        route: impl Into<String>,
        parent_route: Option<String>,
        name: impl Into<String>,
        has_children: bool,
    ) -> Self {
        Self::new(
            name.into(),
            Some(route.into()),
            Shape::Routes {
                parent_route,
                has_children,
            },
        )
    }

    fn new(name: String, route: Option<String>, shape: Shape) -> Self {
        Self {
            name,
            route,
            icon: None,
            params: Params::new(),
            shape,
        }
    }

    /// The route name the item links to (ids shape; the routes shape sets it in the constructor).
    pub fn route(mut self, route: impl Into<String>) -> Self {
        self.route = Some(route.into());
        self
    }

    /// The icon's CSS classes, e.g. `fa fa-users`. Empty means no icon.
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Parameters passed to the URL resolver together with the route name.
    pub fn params(mut self, params: impl IntoIterator<Item = (String, String)>) -> Self {
        self.params = params.into_iter().collect();
        self
    }

    /// What identifies the item in its tree: the id, or the route.
    pub(crate) fn key(&self) -> String {
        match (&self.shape, &self.route) {
            (Shape::Ids { id, .. }, _) => id.to_string(),
            (Shape::Routes { .. }, route) => route.clone().unwrap_or_default(),
        }
    }

    pub(crate) fn icon_classes(&self) -> Option<&str> {
        self.icon.as_deref().filter(|icon| !icon.is_empty())
    }
}
