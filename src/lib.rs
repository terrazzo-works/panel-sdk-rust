//! Terrazzo Panel plugin SDK (Rust).
//!
//! The bindings are generated from `wit/panel-plugin.wit` at compile time, so
//! `DisplayBlock` / `BadgeStatus` here are **the contract types**, not copies.
//! A plugin only implements [`Plugin`] and calls [`export_plugin!`].
//!
//! ```ignore
//! use panel_sdk::{Align, BadgeStatus, Plugin, Ui, UiBuilder};
//!
//! #[derive(Default)]
//! struct MyPlugin;
//!
//! impl Plugin for MyPlugin {
//!     fn render(&self) -> Ui {
//!         let mut ui = UiBuilder::new();
//!         let title = ui.text("Hello from plugin");
//!         let badge = ui.badge(BadgeStatus::Ok, "live");
//!         let header = ui.row(&[title, badge], 8, Align::Center);
//!         ui.finish(header)
//!     }
//! }
//!
//! panel_sdk::export_plugin!(MyPlugin);
//! ```

// Bindings generated from the WIT contract.
//
// `pub_export_macro` re-exports the generated export macro as `panel_sdk::export!`;
// the plugin crate must expand it because it owns the component's export symbols.
wit_bindgen::generate!({
    path: "wit/panel-plugin.wit",
    world: "panel-plugin",
    pub_export_macro: true,
    // Plugins expand the export macro in *their* crate; point the generated
    // glue back at this SDK crate instead of the caller's root.
    default_bindings_module: "panel_sdk",
});

pub use terrazzo_works::plugin::types::{
    Align, BadgeStatus, BadgeView, GridLayout, Layout, Node, Ui,
};

/// Host capabilities, i.e. the only way a plugin may touch the outside world.
pub mod host_functions {
    pub use crate::terrazzo_works::plugin::host::{get_config, get_credential, http_get};
    pub use crate::terrazzo_works::plugin::types::{
        ConfigEntry, Header, HttpError, HttpStatusError,
    };

    /// Builds a request header for [`http_get`].
    pub fn header(name: &str, value: &str) -> Header {
        Header {
            name: name.to_owned(),
            value: value.to_owned(),
        }
    }

    /// Looks a single config value up by key.
    pub fn config(key: &str) -> Option<String> {
        get_config()
            .into_iter()
            .find(|entry: &ConfigEntry| entry.key == key)
            .map(|entry| entry.value)
    }

    /// Same lookup with a fallback for optional settings.
    pub fn config_or(key: &str, default: &str) -> String {
        config(key).unwrap_or_else(|| default.to_owned())
    }

    /// Reads a credential declared in `plugin.json` (host reads the keychain).
    pub fn credential(key: &str) -> Option<String> {
        get_credential(key)
    }
}

/// Builds a plugin's UI tree.
///
/// The contract stores a flat arena with index-based children, so hand-writing
/// offsets is error-prone; push nodes bottom-up and hand the root to
/// [`UiBuilder::finish`].
#[derive(Default)]
pub struct UiBuilder {
    nodes: Vec<Node>,
}

impl UiBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn text(&mut self, value: impl Into<String>) -> u32 {
        self.push(Node::Text(value.into()))
    }

    pub fn list(&mut self, items: Vec<String>) -> u32 {
        self.push(Node::List(items))
    }

    pub fn badge(&mut self, status: BadgeStatus, text: impl Into<String>) -> u32 {
        self.push(Node::Badge(BadgeView {
            status,
            text: text.into(),
        }))
    }

    pub fn divider(&mut self) -> u32 {
        self.push(Node::Divider)
    }

    pub fn row(&mut self, children: &[u32], gap: u16, align: Align) -> u32 {
        self.push(Node::Row(Layout {
            children: children.to_vec(),
            gap,
            align,
        }))
    }

    pub fn column(&mut self, children: &[u32], gap: u16, align: Align) -> u32 {
        self.push(Node::Column(Layout {
            children: children.to_vec(),
            gap,
            align,
        }))
    }

    pub fn grid(&mut self, children: &[u32], gap: u16, columns: u16) -> u32 {
        self.push(Node::Grid(GridLayout {
            children: children.to_vec(),
            gap,
            columns,
        }))
    }

    fn push(&mut self, node: Node) -> u32 {
        self.nodes.push(node);
        (self.nodes.len() - 1) as u32
    }

    /// Wraps the arena into the contract type with `root` as the entry point.
    pub fn finish(self, root: u32) -> Ui {
        Ui {
            root,
            nodes: self.nodes,
        }
    }
}

/// The trait every plugin implements. Kept deliberately tiny: one pure function
/// of the environment, so the host can call it on a throwaway instance.
pub trait Plugin: Default {
    /// Returns the whole UI as **one tree**: every node is reachable from the
    /// returned root, and containers may nest arbitrarily deep.
    fn render(&self) -> Ui;
}

/// Re-exported so `export_plugin!` can name the guest trait without the plugin
/// crate knowing the generated module layout.
pub mod __private {
    pub use crate::exports::terrazzo_works::plugin::plugin::Guest;
}

/// Exports a [`Plugin`] implementation as the component's `plugin.render`.
#[macro_export]
macro_rules! export_plugin {
    ($ty:ty) => {
        const _: () = {
            struct TerrazzoPanelPlugin;

            impl $crate::__private::Guest for TerrazzoPanelPlugin {
                fn render() -> $crate::Ui {
                    <$ty as ::core::default::Default>::default().render()
                }
            }

            $crate::export!(TerrazzoPanelPlugin);
        };
    };
}
