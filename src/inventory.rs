//! Core inventory data model.
//!
//! An [`Inventory`] is a flat list of public [`Item`]s extracted from a crate's
//! rustdoc JSON. It is the input to all coverage and drift analyses.

use serde::{Deserialize, Serialize};

/// All public items from one crate.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Inventory {
    pub crate_name: String,
    pub crate_version: String,
    pub items: Vec<Item>,
}

impl Inventory {
    /// All items of a specific kind.
    pub fn items_of_kind(&self, kind: ItemKind) -> impl Iterator<Item = &Item> {
        self.items.iter().filter(move |i| i.kind == kind)
    }

    /// All type-like items (Struct, Enum, TypeAlias).
    pub fn type_items(&self) -> impl Iterator<Item = &Item> {
        self.items.iter().filter(|i| i.kind.is_type())
    }
}

/// A single public item in a crate.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct Item {
    /// Fully-qualified path segments, e.g. `["std", "collections", "HashMap"]`.
    pub path: Vec<String>,
    pub kind: ItemKind,
    pub name: String,
    /// Whether this item is generic (has type parameters).
    pub is_generic: bool,
    /// Lifetime parameter names if generic, e.g. `["'a"]`.
    pub lifetime_params: Vec<String>,
    /// Type parameter names if generic, e.g. `["T", "K", "V"]`.
    pub type_params: Vec<String>,
    /// For `TypeAlias` items: the path string of the underlying type as recorded
    /// in rustdoc JSON (e.g. `"chrono::TimeDelta"` for `type Duration = TimeDelta`).
    /// `None` for all non-alias items.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alias_target: Option<String>,
    /// Whether this item is on stable Rust, or gated behind an unstable
    /// feature. Sourced from rustdoc JSON's `#[stable]`/`#[unstable]`
    /// tracking, which is populated for standard-library items but rarely
    /// for third-party crates (see `rustdoc_types::Item::stability`) — for
    /// crates that don't set it, treat items as [`Stability::Stable`].
    #[serde(default)]
    pub stability: Stability,
}

impl Item {
    /// Dot-joined path string, e.g. `"std::collections::HashMap"`.
    pub fn path_str(&self) -> String {
        self.path.join("::")
    }
}

/// Whether an item is available on a stable Rust toolchain, or requires
/// opting into an unstable feature gate.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Stability {
    #[default]
    Stable,
    /// Gated behind `#![feature(feature_name)]`, not nameable from a
    /// stable toolchain.
    Unstable {
        /// The feature-gate name, e.g. `"sync_unsafe_cell"`.
        feature_name: String,
    },
}

/// The kind of a public item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ItemKind {
    Struct,
    Enum,
    Trait,
    TypeAlias,
    Method,
    Function,
    Macro,
    Constant,
    Module,
    /// A built-in scalar (`bool`, `i8`, `char`, ...). Rustdoc JSON documents
    /// these as their own item kind (`core::primitive::bool`'s own page,
    /// for instance) — distinct from `Struct`/`Enum`, and not covered by
    /// [`ItemKind::is_type`], since existing impl-coverage consumers treat
    /// "type items" as struct/enum/alias only. Callers that specifically
    /// want scalars too (e.g. std-lib carrier coverage) filter for this
    /// variant explicitly.
    Primitive,
    Other,
}

impl ItemKind {
    /// True for Struct, Enum, TypeAlias — the "type" items.
    pub fn is_type(self) -> bool {
        matches!(self, Self::Struct | Self::Enum | Self::TypeAlias)
    }

    /// True when this item counts toward shadow/API surface coverage (modules excluded).
    pub fn counts_toward_api_surface(self) -> bool {
        !matches!(self, Self::Module)
    }
}

impl Item {
    /// Whether this item is part of the assessable public API surface.
    pub fn counts_toward_api_surface(&self) -> bool {
        self.kind.counts_toward_api_surface()
    }
}

impl std::fmt::Display for ItemKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Struct => write!(f, "Struct"),
            Self::Enum => write!(f, "Enum"),
            Self::Trait => write!(f, "Trait"),
            Self::TypeAlias => write!(f, "TypeAlias"),
            Self::Method => write!(f, "Method"),
            Self::Function => write!(f, "Function"),
            Self::Macro => write!(f, "Macro"),
            Self::Constant => write!(f, "Constant"),
            Self::Module => write!(f, "Module"),
            Self::Primitive => write!(f, "Primitive"),
            Self::Other => write!(f, "Other"),
        }
    }
}
