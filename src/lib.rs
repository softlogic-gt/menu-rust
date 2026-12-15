//! Builds the CSGT sidebar menu from a flat list of menu items.
//!
//! Port of `csgt/menu` `v9.0.2` and of `Csgt\Utils\Menu::tree()` (`csgt/utils` `v10.1.1`).
//! The crate has no router or translator: callers pass closures that resolve URLs and labels.
mod html;
mod item;
mod nodes;

pub use html::{MenuError, render_html};
pub use item::{MenuItem, Params};
pub use nodes::{Node, nodes};
