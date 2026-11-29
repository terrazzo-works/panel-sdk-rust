//! Terrazzo Panel plugin SDK (Rust).
//!
//! The bindings are generated from `wit/panel-plugin.wit` at compile time, so
//! `DisplayBlock` / `BadgeStatus` here are **the contract types**, not copies.
//! A plugin only implements [`Plugin`] and calls [`export_plugin!`].
//!
//! ```ignore
//! use panel_sdk::{DisplayBlock, Plugin};
//!
//! struct MyPlugin;
//!
//! impl Plugin for MyPlugin {
//!     fn fetch(&self) -> Vec<DisplayBlock> {
//!         vec![DisplayBlock::Text("Hello from plugin".into())]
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

pub use terrazzo_works::plugin::types::{BadgeStatus, BadgeView, DisplayBlock};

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

/// The trait every plugin implements. Kept deliberately tiny: one pure function
/// of the environment, so the host can call it on a throwaway instance.
pub trait Plugin: Default {
    fn fetch(&self) -> Vec<DisplayBlock>;
}

/// Re-exported so `export_plugin!` can name the guest trait without the plugin
/// crate knowing the generated module layout.
pub mod __private {
    pub use crate::exports::terrazzo_works::plugin::plugin::Guest;
}

/// Exports a [`Plugin`] implementation as the component's `plugin.fetch`.
#[macro_export]
macro_rules! export_plugin {
    ($ty:ty) => {
        const _: () = {
            struct TerrazzoPanelPlugin;

            impl $crate::__private::Guest for TerrazzoPanelPlugin {
                fn fetch() -> ::std::vec::Vec<$crate::DisplayBlock> {
                    <$ty as ::core::default::Default>::default().fetch()
                }
            }

            $crate::export!(TerrazzoPanelPlugin);
        };
    };
}
