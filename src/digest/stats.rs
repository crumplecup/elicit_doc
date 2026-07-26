//! Surface-area statistics derived from an [`Inventory`].

use std::collections::{HashMap, HashSet};
use tracing::instrument;

use serde::{Deserialize, Serialize};

use crate::inventory::{Inventory, Item, ItemKind};
use crate::pipeline::DocFingerprint;

/// Which wrapping paradigm applies when interpreting name-based stats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SurfaceParadigm {
    /// Upstream public API as seen through a dependency build.
    Upstream,
    /// `elicit_*` shadow crate mirroring upstream names in its own namespace.
    ShadowMirror,
    /// Elicitation core with distinct-name trenchcoat wrappers.
    ElicitationCore,
}

impl std::fmt::Display for SurfaceParadigm {
    #[instrument(skip(self, f))]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Upstream => write!(f, "upstream"),
            Self::ShadowMirror => write!(f, "shadow mirror"),
            Self::ElicitationCore => write!(f, "elicitation core"),
        }
    }
}

/// Per-`ItemKind` counts plus derived type totals.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct KindCounts {
    pub structs: usize,
    pub enums: usize,
    pub type_aliases: usize,
    pub traits: usize,
    pub functions: usize,
    pub macros: usize,
    pub constants: usize,
    pub modules: usize,
    pub other: usize,
}

impl KindCounts {
    #[instrument(skip(self))]
    pub fn types_total(&self) -> usize {
        self.structs + self.enums + self.type_aliases
    }

    #[instrument(skip(self))]
    pub fn assessable_total(&self) -> usize {
        self.structs
            + self.enums
            + self.type_aliases
            + self.traits
            + self.functions
            + self.macros
            + self.constants
            + self.other
    }
}

/// Breakdown of public `Function` items by API role.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct FunctionBreakdown {
    pub free_functions: usize,
    pub inherent_methods: usize,
    pub trait_methods: usize,
}

/// Summary statistics for one crate inventory.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InventorySurfaceStats {
    pub cache_key: String,
    pub paradigm: SurfaceParadigm,
    pub crate_name: String,
    pub crate_version: String,
    pub kinds: KindCounts,
    pub functions: FunctionBreakdown,
    pub generic_types: usize,
    pub lifetime_bound_types: usize,
    pub unique_bare_names: usize,
    /// Same bare name used by multiple items of different kinds within this crate.
    pub bare_name_kind_collisions: usize,
    /// Doc fingerprint for the rustdoc JSON this inventory was derived from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doc_fingerprint: Option<DocFingerprint>,
}

/// Build surface statistics for an inventory.
#[instrument(skip(inventory, cache_key, paradigm))]
pub fn inventory_surface_stats(
    inventory: &Inventory,
    cache_key: &str,
    paradigm: SurfaceParadigm,
) -> InventorySurfaceStats {
    let mut kinds = KindCounts::default();
    let mut generic_types = 0usize;
    let mut lifetime_bound_types = 0usize;
    let mut bare_names: HashMap<&str, HashSet<ItemKind>> = HashMap::new();

    for item in &inventory.items {
        if item.kind.is_type() {
            if item.is_generic {
                generic_types += 1;
            }
            if !item.lifetime_params.is_empty() {
                lifetime_bound_types += 1;
            }
        }

        if item.counts_toward_api_surface() {
            bare_names
                .entry(item.name.as_str())
                .or_default()
                .insert(item.kind);
        }

        match item.kind {
            ItemKind::Struct => kinds.structs += 1,
            ItemKind::Enum => kinds.enums += 1,
            ItemKind::TypeAlias => kinds.type_aliases += 1,
            ItemKind::Trait => kinds.traits += 1,
            ItemKind::Function => kinds.functions += 1,
            ItemKind::Macro => kinds.macros += 1,
            ItemKind::Constant => kinds.constants += 1,
            ItemKind::Module => kinds.modules += 1,
            ItemKind::Method | ItemKind::Other => kinds.other += 1,
        }
    }

    let bare_name_kind_collisions = bare_names.values().filter(|kinds| kinds.len() > 1).count();
    let unique_bare_names = bare_names.len();
    let functions = classify_functions(inventory);

    InventorySurfaceStats {
        cache_key: cache_key.to_string(),
        paradigm,
        crate_name: inventory.crate_name.clone(),
        crate_version: inventory.crate_version.clone(),
        kinds,
        functions,
        generic_types,
        lifetime_bound_types,
        unique_bare_names,
        bare_name_kind_collisions,
        doc_fingerprint: None,
    }
}

#[instrument(skip(inventory))]
fn classify_functions(inventory: &Inventory) -> FunctionBreakdown {
    let mut type_paths = HashSet::new();
    let mut trait_paths = HashSet::new();

    for item in &inventory.items {
        match item.kind {
            ItemKind::Struct | ItemKind::Enum | ItemKind::TypeAlias => {
                type_paths.insert(item.path_str());
            }
            ItemKind::Trait => {
                trait_paths.insert(item.path_str());
            }
            _ => {}
        }
    }

    let mut breakdown = FunctionBreakdown::default();
    for item in inventory.items_of_kind(ItemKind::Function) {
        classify_one_function(item, &type_paths, &trait_paths, &mut breakdown);
    }

    breakdown
}

#[instrument(skip(item, type_paths, trait_paths, breakdown))]
fn classify_one_function(
    item: &Item,
    type_paths: &HashSet<String>,
    trait_paths: &HashSet<String>,
    breakdown: &mut FunctionBreakdown,
) {
    if item.path.len() < 2 {
        breakdown.free_functions += 1;
        return;
    }

    let parent = item.path[..item.path.len() - 1].join("::");
    if trait_paths.contains(&parent) {
        breakdown.trait_methods += 1;
    } else if type_paths.contains(&parent) {
        breakdown.inherent_methods += 1;
    } else {
        breakdown.free_functions += 1;
    }
}

#[instrument]
pub fn paradigm_for_cache_key(cache_key: &str) -> SurfaceParadigm {
    if cache_key == "member-elicitation" {
        SurfaceParadigm::ElicitationCore
    } else if cache_key.starts_with("member-elicit_") {
        SurfaceParadigm::ShadowMirror
    } else {
        SurfaceParadigm::Upstream
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::{Item, ItemKind};

    #[instrument(skip(path, kind))]
    fn sample_item(path: &[&str], kind: ItemKind) -> Item {
        let path: Vec<String> = path.iter().map(|s| (*s).to_string()).collect();
        let name = path.last().cloned().unwrap_or_default();
        Item {
            path,
            kind,
            name,
            is_generic: false,
            lifetime_params: Vec::new(),
            type_params: Vec::new(),
            alias_target: None,
            is_unstable: false,
        }
    }

    #[instrument]
    #[test]
    fn classifies_functions_by_parent_path() {
        let inventory = Inventory {
            crate_name: "demo".to_string(),
            crate_version: "1".to_string(),
            items: vec![
                sample_item(&["demo", "free_fn"], ItemKind::Function),
                sample_item(&["demo", "Widget", "run"], ItemKind::Function),
                sample_item(&["demo", "WidgetTrait", "run"], ItemKind::Function),
                sample_item(&["demo", "Widget"], ItemKind::Struct),
                sample_item(&["demo", "WidgetTrait"], ItemKind::Trait),
            ],
        };

        let stats = inventory_surface_stats(&inventory, "impl-dep-demo", SurfaceParadigm::Upstream);
        assert_eq!(stats.functions.free_functions, 1);
        assert_eq!(stats.functions.inherent_methods, 1);
        assert_eq!(stats.functions.trait_methods, 1);
        assert_eq!(stats.kinds.types_total(), 1);
        assert_eq!(stats.kinds.assessable_total(), 5);
    }
}
