//! Collection layer: invoke `cargo rustdoc` and parse the JSON output into
//! an [`Inventory`](crate::Inventory), and scan proof harness test files.

mod cargo;
mod dep;
mod elicit_complete;
mod inventory;
mod methods;
mod prereqs;
mod proof_harness;
mod trenchcoat;
mod types;

pub use dep::{
    collect_dep_build_config, collect_dep_inventory, collect_dep_inventory_with_json_path,
    collect_dep_serde_features, collect_inventory, collect_inventory_with_json_path,
    collect_member_dep_build_config, collect_member_dep_inventory,
    collect_member_dep_inventory_with_json_path, find_dep_manifest, format_dep_probe_dependency,
};
pub use elicit_complete::{ElicitCompleteSet, collect_elicit_complete_paths};
pub use inventory::{extract_items, parse_rustdoc_json};
pub use methods::{collect_trait_impl_map, collect_type_methods};
pub use prereqs::{collect_trait_prereqs, collect_trait_prereqs_for_inventory};
pub use proof_harness::collect_proof_harness;
pub use trenchcoat::{collect_trenchcoat_pairs, collect_trenchcoat_pairs_from_crate};
pub use types::{DepBuildConfig, TraitPrereqs, TypeFeatureProbe};
