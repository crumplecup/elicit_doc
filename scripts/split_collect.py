#!/usr/bin/env python3
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
lines = (ROOT / "src/collect.rs").read_text().splitlines(keepends=True)

# (filename, start_line, end_line) 1-based inclusive
SECTIONS = [
    ("types.rs", 1, 184),
    ("prereqs.rs", 186, 409),
    ("elicit_complete.rs", 411, 502),
    ("dep.rs", 504, 953),
    ("trenchcoat.rs", 955, 1261),
    ("dep.rs", 1263, 1510),
    ("cargo.rs", 1512, 1569),
    ("inventory.rs", 1571, 2660),
    ("proof_harness.rs", 2662, 2765),
    ("methods.rs", 2767, len(lines)),
]

COMMON = """use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use tracing::instrument;

use crate::error::{ElicitDocError, ElicitDocResult};
use crate::inventory::{Inventory, Item, ItemKind};
"""

collect_dir = ROOT / "src/collect"
collect_dir.mkdir(exist_ok=True)

merged: dict[str, list[str]] = {}
for name, start, end in SECTIONS:
    merged.setdefault(name, []).append("".join(lines[start - 1 : end]))

HEADERS = {
    "types.rs": COMMON + "\n",
    "prereqs.rs": COMMON
    + "use super::types::ELICIT_COMPLETE_SUPERTRAITS;\n\n",
    "elicit_complete.rs": COMMON + "\n",
    "dep.rs": COMMON
    + "use super::cargo::{run_cargo_rustdoc, run_dep_cargo_rustdoc};\n"
    + "use super::inventory::parse_rustdoc_json;\n\n",
    "trenchcoat.rs": COMMON + "\n",
    "cargo.rs": "use std::path::{Path, PathBuf};\nuse std::process::Command;\n\nuse tracing::instrument;\n\nuse crate::error::{ElicitDocError, ElicitDocResult};\n\n",
    "inventory.rs": COMMON + "\n",
    "proof_harness.rs": "use std::collections::HashSet;\nuse std::path::Path;\n\nuse tracing::instrument;\n\nuse crate::error::{ElicitDocError, ElicitDocResult};\nuse crate::impl_coverage::ProofHarness;\n\n",
    "methods.rs": "use std::collections::{BTreeSet, HashMap};\nuse std::path::Path;\n\nuse tracing::instrument;\n\nuse crate::error::{ElicitDocError, ElicitDocResult};\n\nuse super::inventory::{collect_public_same_crate_reexport_aliases, item_is_public};\n\n",
}

for name, parts in merged.items():
    body = "".join(parts)
    if name != "types.rs" and body.startswith("//!"):
        idx = body.find("\n\n")
        if idx != -1:
            body = body[idx + 2 :]
    # pub(crate) for cargo helpers
    if name == "cargo.rs":
        body = body.replace("fn run_cargo_rustdoc", "pub(crate) fn run_cargo_rustdoc").replace(
            "fn run_dep_cargo_rustdoc", "pub(crate) fn run_dep_cargo_rustdoc"
        )
    if name == "types.rs":
        body = body.replace(
            "const ELICIT_COMPLETE_SUPERTRAITS",
            "pub(crate) const ELICIT_COMPLETE_SUPERTRAITS",
        )
    if name == "inventory.rs":
        body = body.replace(
            "fn collect_public_same_crate_reexport_aliases",
            "pub(super) fn collect_public_same_crate_reexport_aliases",
        ).replace("fn item_is_public", "pub(super) fn item_is_public")
    (collect_dir / name).write_text(HEADERS[name] + body)

mod_rs = '''//! Collection layer: invoke `cargo rustdoc` and parse the JSON output into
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
pub use elicit_complete::collect_elicit_complete_paths;
pub use inventory::{extract_items, parse_rustdoc_json};
pub use methods::{collect_trait_impl_map, collect_type_methods};
pub use prereqs::{collect_trait_prereqs, collect_trait_prereqs_for_inventory};
pub use proof_harness::collect_proof_harness;
pub use trenchcoat::{collect_trenchcoat_pairs, collect_trenchcoat_pairs_from_crate};
pub use types::{DepBuildConfig, ElicitCompleteSet, TraitPrereqs, TypeFeatureProbe};
'''

(collect_dir / "mod.rs").write_text(mod_rs)
(ROOT / "src/collect.rs").unlink()
print("split complete")
