//! Coverage analysis for the `amenable` constitutional trait family — a
//! second target alongside `elicitation`, sharing the low-level rustdoc-JSON
//! collection machinery in [`crate::collect`] but asking a different
//! question: for every type in the Rust standard library, does
//! `amenable_std` implement `RustStdType` for it (Provenance coverage), and
//! does each verifier crate (`amenable_kani`/`amenable_creusot`/
//! `amenable_verus`) have a registered proof for it?
//!
//! Two data sources feed this analysis, and they are fundamentally
//! different in kind:
//!
//! - **Std type inventory and `RustStdType` coverage** are static facts,
//!   discoverable from rustdoc JSON the same way [`crate::collect`] already
//!   discovers `ElicitComplete` prerequisite coverage for elicitation's
//!   targets — just checking for one trait (`RustStdType`) instead of a
//!   fixed eight.
//! - **Per-verifier proof coverage** is *not* a static fact: it only exists
//!   in `amenable`'s live `inventory` registry, populated when
//!   `amenable_kani`/`creusot`/`verus` are actually linked into a running
//!   binary. There is no rustdoc-JSON equivalent for "has a `Witness` impl
//!   with a registered proof" — the only way to know is to run
//!   `amenable dump-registry` and read what it reports.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::collect::{
    collect_inventory_with_json_path, parse_rustdoc_json, resolve_nightly_cargo_binary,
};
use crate::error::{ElicitDocError, ElicitDocResult};
use crate::inventory::{Inventory, Item, ItemKind, Stability};

/// The three rustdoc JSON crates that make up "the standard library" for
/// coverage purposes. `proc_macro`/`std_detect`/`test` are deliberately
/// excluded — they're not carriers anyone would cite as evidence.
const STD_UNIVERSE_CRATES: &[&str] = &["core", "alloc", "std"];

/// Locate the active toolchain's pre-built rustdoc JSON directory
/// (`rust-docs-json` component), which ships one JSON file per std-facing
/// crate (`core.json`, `alloc.json`, `std.json`, ...). Requires nightly:
/// `rustup component add rust-docs-json --toolchain nightly`.
///
/// Found by walking `$RUSTUP_HOME/toolchains/` directly via
/// [`resolve_nightly_cargo_binary`], the same way [`crate::collect`]
/// locates nightly `cargo` — not by shelling out to `rustc +nightly`,
/// which depends on rustup's shim resolution finding the right binary and
/// has proven unreliable in practice.
fn std_universe_json_dir() -> ElicitDocResult<PathBuf> {
    let cargo = resolve_nightly_cargo_binary().ok_or_else(|| {
        ElicitDocError::artifact_missing(
            "nightly toolchain (run `rustup toolchain install nightly`)",
        )
    })?;
    // cargo lives at <toolchain-root>/bin/cargo.
    let toolchain_root = cargo
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| ElicitDocError::artifact_missing(cargo.display().to_string()))?;
    let dir = toolchain_root
        .join("share")
        .join("doc")
        .join("rust")
        .join("json");

    if !dir.is_dir() {
        return Err(ElicitDocError::artifact_missing(format!(
            "{} (run `rustup component add rust-docs-json --toolchain nightly`)",
            dir.display()
        )));
    }

    Ok(dir)
}

/// Rust's built-in scalar primitives — a fixed, language-defined set, not
/// a std-library API surface subject to change. `extract_items` builds its
/// result by walking `krate.paths` (see its own doc comment), and
/// primitives simply have no entry there: they aren't module-path
/// addressable the way a struct or enum is, so rustdoc JSON's own
/// `ItemEnum::Primitive` entries are unreachable from that walk no matter
/// how the item is filtered afterward. Hardcoded here for the same reason
/// `amenable_std::write_rust_std_certificate_artifacts` hardcodes its own
/// 17-type list: there's no better source of truth for something this
/// fixed, and it isn't going to drift between Rust releases.
const PRIMITIVE_SCALAR_TYPES: &[&str] = &[
    "bool", "char", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128",
    "usize", "f32", "f64",
];

/// Parse `core.json`/`alloc.json`/`std.json` and merge their public
/// struct/enum/type-alias items — plus the hardcoded primitive scalar set
/// — into one deduplicated inventory.
///
/// Deduplication is necessary because `std` re-exports most of `alloc` and
/// `core`'s public surface (e.g. `std::string::String` is `alloc`-defined);
/// [`parse_rustdoc_json`]'s canonical-path resolution means the same type
/// can otherwise appear once per crate that re-exports it.
pub fn collect_std_universe_inventory() -> ElicitDocResult<Inventory> {
    let json_dir = std_universe_json_dir()?;
    let mut seen: HashMap<String, Item> = HashMap::new();

    for crate_name in STD_UNIVERSE_CRATES {
        let json_path = json_dir.join(format!("{crate_name}.json"));
        let inventory = parse_rustdoc_json(&json_path, crate_name, false)?;

        for item in inventory.type_items() {
            seen.entry(item.path_str()).or_insert_with(|| item.clone());
        }
    }

    for name in PRIMITIVE_SCALAR_TYPES {
        seen.entry((*name).to_string()).or_insert_with(|| Item {
            path: vec![(*name).to_string()],
            kind: ItemKind::Primitive,
            name: (*name).to_string(),
            is_generic: false,
            lifetime_params: Vec::new(),
            type_params: Vec::new(),
            alias_target: None,
            stability: Stability::Stable,
        });
    }

    let mut items: Vec<Item> = seen.into_values().collect();
    items.sort_by_key(Item::path_str);

    Ok(Inventory {
        crate_name: "std".to_string(),
        crate_version: "(bundled with active nightly toolchain)".to_string(),
        items,
    })
}

/// Build `amenable_std`'s rustdoc JSON (inside the `amenable` workspace)
/// and return the canonical path of every type with a public
/// `impl RustStdType for X` block.
///
/// `RustStdType` grants `Provenance` via a default trait method — anything
/// in this set already has working provenance coverage, mechanically, by
/// virtue of the impl existing. There's nothing further to check for that
/// axis; the impl's presence *is* the coverage fact.
pub fn collect_rust_std_type_coverage(
    amenable_workspace: &Path,
) -> ElicitDocResult<HashSet<String>> {
    let (_, json_path) = collect_inventory_with_json_path(amenable_workspace, "amenable_std", &[])?;
    find_types_implementing_trait(&json_path, "RustStdType")
}

/// Every canonical type path with a public `impl <trait_name> for X` block
/// in the rustdoc JSON at `json_path`.
///
/// Mirrors [`crate::collect::collect_elicit_complete_paths`]'s structural
/// scan (walk every `Impl` item, match the trait's short name, resolve the
/// implementing type's canonical path) but targets one arbitrary trait
/// instead of the fixed `ElicitComplete` marker — and folds primitive and
/// struct/enum impls into the same result set, since `RustStdType` is
/// implemented on both (`bool`/`i8`/... are `Type::Primitive`, `String` is
/// `Type::ResolvedPath`).
fn find_types_implementing_trait(
    json_path: &Path,
    trait_name: &str,
) -> ElicitDocResult<HashSet<String>> {
    let content =
        std::fs::read_to_string(json_path).map_err(|e| ElicitDocError::io(e.to_string()))?;
    let krate: rustdoc_types::Crate =
        serde_json::from_str(&content).map_err(|e| ElicitDocError::rustdoc_parse(e.to_string()))?;

    let mut found = HashSet::new();

    for item in krate.index.values() {
        let rustdoc_types::ItemEnum::Impl(impl_item) = &item.inner else {
            continue;
        };

        let implements_target = impl_item
            .trait_
            .as_ref()
            .is_some_and(|trait_| trait_.path.split("::").last() == Some(trait_name));
        if !implements_target {
            continue;
        }

        let path = match &impl_item.for_ {
            rustdoc_types::Type::ResolvedPath(p) => krate
                .paths
                .get(&p.id)
                .map(|summary| summary.path.join("::"))
                .unwrap_or_else(|| p.path.clone()),
            rustdoc_types::Type::Primitive(name) => name.clone(),
            _ => continue,
        };

        found.insert(path);
    }

    Ok(found)
}

/// One registered `EvidenceLink`, as dumped by `amenable dump-registry`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceLinkDump {
    pub name: String,
    pub basis: String,
    pub index: usize,
}

/// One registered `ProofRecord`, as dumped by `amenable dump-registry`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProofRecordDump {
    pub evidence: String,
    pub verifier: String,
}

/// The full registry dump written by `amenable dump-registry`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistryDump {
    pub evidence_links: Vec<EvidenceLinkDump>,
    pub proof_records: Vec<ProofRecordDump>,
}

/// Run `cargo run -p amenable -- dump-registry --out <tmp>` inside the
/// `amenable` workspace and parse the resulting JSON.
///
/// Unlike the std-universe inventory, this is never cached as rustdoc
/// JSON: it reads `amenable`'s live `inventory` registry, which only
/// exists once the crate's proof-carrying types are actually compiled and
/// linked into a running binary.
pub fn collect_amenable_registry(amenable_workspace: &Path) -> ElicitDocResult<RegistryDump> {
    let dump_path = amenable_workspace
        .join("target")
        .join("amenable-registry-dump.json");

    let status = Command::new("cargo")
        .current_dir(amenable_workspace)
        .args([
            "run", "--quiet", "-p", "amenable", "--bin", "amenable", "--",
        ])
        .arg("dump-registry")
        .arg("--out")
        .arg(&dump_path)
        .status()
        .map_err(|e| ElicitDocError::cargo_invocation(e.to_string()))?;

    if !status.success() {
        return Err(ElicitDocError::cargo_invocation(format!(
            "amenable dump-registry exited with {status}"
        )));
    }

    let content = std::fs::read_to_string(&dump_path).map_err(|e| {
        ElicitDocError::io(format!(
            "reading registry dump at {}: {e}",
            dump_path.display()
        ))
    })?;

    serde_json::from_str(&content)
        .map_err(|e| ElicitDocError::artifact(format!("parsing registry dump: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Requires the `rust-docs-json` nightly component. Not `#[ignore]`d —
    /// this repo's dev environment has it installed — but expect this to
    /// need graceful skipping if run somewhere that doesn't.
    #[test]
    fn std_universe_inventory_includes_well_known_types() {
        let inventory = collect_std_universe_inventory().expect("std universe inventory");

        assert!(
            inventory.items.len() > 500,
            "expected a large std surface, got {} items",
            inventory.items.len()
        );

        let paths: Vec<String> = inventory.items.iter().map(Item::path_str).collect();
        // Canonical paths resolve to the *defining* crate, not whatever
        // crate happens to re-export a type — `Duration` is `core`-defined
        // even though almost everyone reaches it via `std::time::Duration`.
        for expected in [
            "alloc::string::String",
            "alloc::vec::Vec",
            "std::collections::HashMap",
            "std::path::PathBuf",
            "core::time::Duration",
            "alloc::sync::Arc",
        ] {
            assert!(
                paths.iter().any(|p| p == expected),
                "expected {expected} in std universe inventory"
            );
        }

        // No duplicate canonical paths after merging core/alloc/std.
        let mut sorted = paths.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), paths.len(), "expected no duplicate paths");
    }

    /// Requires a sibling `amenable` checkout with a working `dump-registry`
    /// subcommand. Not `#[ignore]`d for the same reason as the test above —
    /// this repo's dev environment has it right there.
    #[test]
    fn amenable_registry_dump_reports_known_evidence() {
        let amenable_workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("amenable");

        let dump = collect_amenable_registry(&amenable_workspace).expect("amenable registry dump");

        assert!(
            dump.evidence_links.len() > 10,
            "expected a real evidence link set, got {}",
            dump.evidence_links.len()
        );
        assert!(
            dump.evidence_links
                .iter()
                .any(|link| link.name.ends_with("RustStdStandard<bool>") && link.basis == link.name),
            "expected bool's root evidence link"
        );
        assert!(
            dump.proof_records
                .iter()
                .any(|record| record.evidence.ends_with("RustStdStandard<i64>")
                    && record.verifier == "kani"),
            "expected a kani proof record for i64"
        );
    }

    /// Requires a sibling `amenable` checkout. Confirms every path
    /// `find_types_implementing_trait` produces resolves against
    /// `collect_std_universe_inventory`'s own keys — either by exact path,
    /// or by bare short name (the fallback `build_amenable_coverage_report`
    /// actually uses). Exact-path equality alone doesn't hold in general:
    /// rustdoc's foreign-path resolution is implementation-defined per its
    /// own docs, so `amenable_std`'s JSON can legitimately record a
    /// re-exported type's *internal* defining-module path (e.g.
    /// `core::cell::lazy::LazyCell`) where the std-universe inventory
    /// records the *public* path (`core::cell::LazyCell`) for the same
    /// item — both built from the same rustdoc-JSON toolchain, just from
    /// two different compilation units. This test still catches real
    /// drift: a path matching neither key would be silently dropped by
    /// the join.
    #[test]
    fn rust_std_type_coverage_paths_match_std_universe_inventory_keys() {
        let amenable_workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("amenable");

        let covered =
            collect_rust_std_type_coverage(&amenable_workspace).expect("RustStdType coverage");

        assert!(
            covered.len() >= 17,
            "expected at least the 17 known-covered types, got {}: {covered:#?}",
            covered.len()
        );

        // A representative primitive and the one struct we cover.
        assert!(covered.contains("bool"), "covered set: {covered:#?}");
        assert!(covered.contains("i64"), "covered set: {covered:#?}");

        let universe = collect_std_universe_inventory().expect("std universe inventory");
        let universe_paths: HashSet<String> = universe.items.iter().map(Item::path_str).collect();
        let universe_short_names: HashSet<&str> = universe
            .items
            .iter()
            .map(|item| item.name.as_str())
            .collect();

        let unmatched: Vec<&String> = covered
            .iter()
            .filter(|path| {
                let short_name = path.rsplit("::").next().unwrap_or(path.as_str());
                !universe_paths.contains(*path) && !universe_short_names.contains(short_name)
            })
            .collect();
        assert!(
            unmatched.is_empty(),
            "RustStdType-covered paths with no matching std-universe inventory entry, \
             by path or by short name (join would silently drop these): {unmatched:#?}"
        );
    }
}
