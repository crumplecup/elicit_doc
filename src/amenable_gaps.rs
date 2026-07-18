//! Coverage entries and gap classification for the `amenable` analysis —
//! the counterpart to [`crate::gaps`], which does the same job for
//! elicitation's `ElicitComplete` model. The axes are different (a std
//! type either has `Provenance` via `RustStdType`, or it has a proof for
//! a given verifier — there's no trenchcoat/shadow/feature-probe
//! machinery here), so this is a parallel, self-contained model rather
//! than a generalization of the existing one.

use std::collections::{HashMap, HashSet};

use crate::amenable::RegistryDump;
use crate::inventory::{Inventory, Item, ItemKind, Stability};

/// The three verifier backends `amenable` currently supports proofs for.
pub const VERIFIERS: &[&str] = &["kani", "creusot", "verus"];

/// One row of amenable's std-lib coverage: whether a type has `Provenance`
/// (via `RustStdType`) and a registered proof for each verifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AmenableCoverageEntry {
    pub type_path: String,
    pub type_kind: ItemKind,
    pub stability: Stability,
    pub has_provenance: bool,
    pub kani: bool,
    pub creusot: bool,
    pub verus: bool,
}

impl AmenableCoverageEntry {
    /// True once every axis this type could plausibly need is covered:
    /// `Provenance`, plus a proof for all three verifiers.
    pub fn fully_covered(&self) -> bool {
        self.has_provenance && self.kani && self.creusot && self.verus
    }

    /// Verifiers this type has no registered proof for, in [`VERIFIERS`]
    /// order. Meaningless (and always empty) if `has_provenance` is
    /// false — there is no `Witness` to register a proof against until
    /// the `RustStdType` impl exists.
    pub fn missing_verifiers(&self) -> Vec<&'static str> {
        if !self.has_provenance {
            return Vec::new();
        }

        let covered = [self.kani, self.creusot, self.verus];
        VERIFIERS
            .iter()
            .zip(covered)
            .filter(|(_, covered)| !covered)
            .map(|(name, _)| *name)
            .collect()
    }
}

/// `amenable`'s std-lib coverage across every type in [`Inventory`].
#[derive(Debug, Clone)]
pub struct AmenableCoverageReport {
    pub entries: Vec<AmenableCoverageEntry>,
}

impl AmenableCoverageReport {
    pub fn covered_count(&self) -> usize {
        self.entries.iter().filter(|e| e.fully_covered()).count()
    }
}

/// Join the std-universe inventory, `RustStdType` impl coverage, and the
/// live proof registry into one [`AmenableCoverageReport`], one entry per
/// std type.
///
/// The join key for the proof axis is each type's *bare, generic-stripped*
/// name (`"bool"`, `"BTreeMap"`), not its full canonical path
/// (`"alloc::string::String"`) and not its registered instantiation
/// (`"BTreeMap<i32, i32>"`): `amenable_std`'s own registration macros build
/// `RustStdStandard<$ty>` evidence names from `stringify!($ty)` on the
/// literal token written at the impl site, which is the short name, and for
/// a generic carrier, a *witness* instantiation of it (a proof can only ever
/// be written against one concrete monomorphization — see
/// [`strip_generic_args`]'s own doc comment for why). Bare-name-only was
/// briefly treated as an acceptable simplification, until it produced a
/// real false-positive bug in review: `alloc::string::Drain`'s own
/// unqualified proof was silently "covering" `alloc::vec::Drain`,
/// `alloc::collections::binary_heap::Drain`, and others, purely because
/// they share the same bare name — a same-named-in-different-modules
/// collision, exactly like the `Weak` case in the next paragraph, just via
/// an unqualified registration instead of a same-spelled qualified one.
/// See [`proof_axis_covers`]'s own doc comment for the fix: bare-name
/// matches are only trusted for names that are actually unique across the
/// whole std universe, computed from the inventory data itself.
///
/// The provenance axis has a related but different join-key wrinkle:
/// rustdoc's own docs note that "items can appear in multiple paths, and the
/// one chosen is implementation defined" — so `amenable_std`'s rustdoc JSON
/// can record a foreign type's path as its internal defining module (e.g.
/// `core::cell::lazy::LazyCell`) rather than the public re-export path the
/// std-universe inventory uses (`core::cell::LazyCell`), even though both
/// documents describe the same underlying item. Falling back to a bare
/// short-name match when the full path misses handles this; it has the same
/// narrow collision risk as the proof-axis join above, in principle, but no
/// real instance of it has been found here (provenance impls are one-per-
/// generic-definition, not one-per-witness, so there are far fewer bare
/// names in play than on the proof axis). Unlike the proof axis, provenance
/// impls (`impl<T> RustStdType for BTreeMap<T, V>`) are already generic in
/// rustdoc's own representation — one `Id` per type definition, not per
/// monomorphization — so no generic-stripping is needed on that side.
///
/// Both axes need to follow type-alias chains (e.g. `core::num::NonZeroI8`
/// -> `core::num::NonZero` -> a proof registered as `NonZero<i8>`, stripped
/// to bare `NonZero`) since a type alias's own name never appears as
/// evidence — only its resolved target does.
pub fn build_amenable_coverage_report(
    universe: &Inventory,
    rust_std_type_coverage: &HashSet<String>,
    registry: &RegistryDump,
) -> AmenableCoverageReport {
    let mut kani_covered = HashSet::new();
    let mut creusot_covered = HashSet::new();
    let mut verus_covered = HashSet::new();

    for record in &registry.proof_records {
        let Some(inner) = rust_std_standard_inner_type(&record.evidence) else {
            continue;
        };
        let bucket = match record.verifier.as_str() {
            "kani" => &mut kani_covered,
            "creusot" => &mut creusot_covered,
            "verus" => &mut verus_covered,
            _ => continue,
        };
        bucket.insert(last_two_segments(strip_generic_args(inner)));
    }

    let covered_short_names: HashSet<&str> = rust_std_type_coverage
        .iter()
        .map(|path| path.rsplit("::").next().unwrap_or(path.as_str()))
        .collect();

    // Any bare short name shared by two or more std-universe items can
    // never be trusted as an unqualified proof-axis match — see
    // `proof_axis_covers`'s own doc comment for why this has to be
    // computed from the data rather than hand-maintained.
    let mut short_name_counts: HashMap<&str, usize> = HashMap::new();
    for item in &universe.items {
        *short_name_counts.entry(item.name.as_str()).or_insert(0) += 1;
    }
    let ambiguous_short_names: HashSet<&str> = short_name_counts
        .into_iter()
        .filter(|(_, count)| *count > 1)
        .map(|(name, _)| name)
        .collect();

    // A type alias can point at another type alias (e.g. `std::os::raw::
    // c_char` -> `core::ffi::c_char` -> the actual primitive), so resolving
    // provenance needs to follow the chain, not just one hop.
    let item_paths: Vec<String> = universe.items.iter().map(Item::path_str).collect();
    let alias_targets: HashMap<&str, &str> = universe
        .items
        .iter()
        .zip(&item_paths)
        .filter_map(|(item, path)| Some((path.as_str(), item.alias_target.as_deref()?)))
        .collect();

    let mut entries: Vec<AmenableCoverageEntry> = universe
        .items
        .iter()
        .map(|item| {
            let path = item.path_str();
            let short_name = item.name.as_str();

            let has_provenance_direct =
                rust_std_type_coverage.contains(&path) || covered_short_names.contains(short_name);
            let kani_direct = proof_axis_covers(&path, &kani_covered, &ambiguous_short_names);
            let creusot_direct = proof_axis_covers(&path, &creusot_covered, &ambiguous_short_names);
            let verus_direct = proof_axis_covers(&path, &verus_covered, &ambiguous_short_names);

            let target = item.alias_target.as_deref();
            let has_provenance = has_provenance_direct
                || target.is_some_and(|target| {
                    alias_chain_is_covered(
                        target,
                        &|name| {
                            rust_std_type_coverage.contains(name)
                                || covered_short_names.contains(name)
                        },
                        &alias_targets,
                    )
                });
            let kani = kani_direct
                || target.is_some_and(|target| {
                    alias_chain_is_covered(
                        target,
                        &|name| proof_axis_covers(name, &kani_covered, &ambiguous_short_names),
                        &alias_targets,
                    )
                });
            let creusot = creusot_direct
                || target.is_some_and(|target| {
                    alias_chain_is_covered(
                        target,
                        &|name| proof_axis_covers(name, &creusot_covered, &ambiguous_short_names),
                        &alias_targets,
                    )
                });
            let verus = verus_direct
                || target.is_some_and(|target| {
                    alias_chain_is_covered(
                        target,
                        &|name| proof_axis_covers(name, &verus_covered, &ambiguous_short_names),
                        &alias_targets,
                    )
                });

            AmenableCoverageEntry {
                type_path: path.clone(),
                type_kind: item.kind,
                stability: item.stability.clone(),
                has_provenance,
                kani,
                creusot,
                verus,
            }
        })
        .collect();

    entries.sort_by(|a, b| a.type_path.cmp(&b.type_path));

    AmenableCoverageReport { entries }
}

/// True if `covered` (a proof-axis set, whose members are always already
/// in [`last_two_segments`] canonical form — see the insertion loop in
/// [`build_amenable_coverage_report`]) contains `path`'s bare short name
/// (`"BTreeMap"`) or its own last-two-segments form (`"rc::Weak"`).
///
/// Bare short name is trusted *only* when `ambiguous_short_names` doesn't
/// contain it — i.e. only when exactly one item anywhere in the std
/// universe has that name, so there's no other type a same-named
/// registration could actually mean. `Drain`/`IntoIter`/`Iter`/`IterMut`/
/// `PeekMut`/`ExtractIf` all recur across multiple containers
/// (`alloc::vec`, `alloc::collections::binary_heap`, ...); trusting a bare
/// match for any of them would silently credit e.g. `alloc::vec::Drain`
/// with coverage because `alloc::string::Drain` happens to have an
/// unrelated, unqualified proof registered under the same bare name — a
/// real false positive this project shipped and caught in review.
/// Ambiguity is computed from the universe data itself (see its call
/// site), not hand-maintained, so a *future* collision is caught
/// automatically instead of silently reintroducing this bug.
///
/// Last-two-segments has no equivalent ambiguity risk and is always
/// tried: `alloc::rc::Weak` and `alloc::sync::Weak` both being named
/// `Weak` is the concrete case it was built for, where the immediately
/// containing module is what actually disambiguates them, both in
/// `amenable`'s own registered evidence strings (`std::rc::Weak<i32>` vs
/// `std::sync::Weak<i32>`) and here.
fn proof_axis_covers(
    path: &str,
    covered: &HashSet<String>,
    ambiguous_short_names: &HashSet<&str>,
) -> bool {
    let short_name = path.rsplit("::").next().unwrap_or(path);
    let bare_match = !ambiguous_short_names.contains(short_name) && covered.contains(short_name);
    bare_match || covered.contains(&last_two_segments(path))
}

/// Follow a type-alias chain (e.g. `std::os::raw::c_char` ->
/// `core::ffi::c_char` -> `i8`) until `is_covered` reports true for the
/// resolved name (checked at both its full canonical form and its bare
/// short name) or the chain runs out. Bounded to guard against a cycle in
/// malformed input; real std alias chains are only ever a couple of hops
/// deep. Shared by all four coverage axes (provenance, kani, creusot,
/// verus) — each just supplies its own `is_covered` set-membership check
/// (the proof axes pass [`proof_axis_covers`], which already tries the
/// last-two-segments form; provenance's own check has no equivalent
/// collision risk, since it resolves via rustdoc's `Id`, not raw text).
fn alias_chain_is_covered(
    target: &str,
    is_covered: &impl Fn(&str) -> bool,
    alias_targets: &HashMap<&str, &str>,
) -> bool {
    let mut current = target;
    for _ in 0..8 {
        let short_name = current.rsplit("::").next().unwrap_or(current);
        if is_covered(current) || is_covered(short_name) {
            return true;
        }
        match alias_targets.get(current) {
            Some(next) => current = next,
            None => return false,
        }
    }
    false
}

/// Extract `T` from a `"...::RustStdStandard<T>"` evidence name.
fn rust_std_standard_inner_type(evidence: &str) -> Option<&str> {
    let start = evidence.find("RustStdStandard<")? + "RustStdStandard<".len();
    let end = evidence.rfind('>')?;
    (start < end).then(|| &evidence[start..end])
}

/// Strip a type name's generic-argument/lifetime suffix (`"BTreeMap<i32,
/// i32>"` -> `"BTreeMap"`, `"MutexGuard<'static, i32>"` -> `"MutexGuard"`),
/// so a proof registered against one concrete *witness* instantiation
/// still matches the generic carrier it's evidence for.
///
/// Kani (like any MIR-level bounded model checker) can't verify
/// universally-quantified generic code — a proof harness has to compile
/// something concrete, so `amenable_kani` always registers a proof against
/// one witness instantiation of a generic type, never the bare generic
/// itself. rustdoc's own type inventory, meanwhile, gives one entry per
/// generic type *definition* (`alloc::collections::BTreeMap`), not one per
/// monomorphization — so without stripping, a real, correctly-registered
/// proof for `BTreeMap<i32, i32>` would never match the inventory's bare
/// `BTreeMap` entry, and the type would incorrectly show up as an
/// uncovered gap.
///
/// Rust's grammar guarantees the type's own name always comes before any
/// `<...>` generic-argument list, so truncating at the first `<` is safe
/// for every registered evidence string in practice — including nested
/// generics (`"Splice<'static, VecIntoIter<i32>>"` -> `"Splice"`) and
/// non-generic types (no `<` present, so this is a no-op).
fn strip_generic_args(name: &str) -> &str {
    name.split('<').next().unwrap_or(name).trim()
}

/// Reduce a `::`-separated path to at most its last two segments
/// (`"alloc::rc::Weak"` -> `"rc::Weak"`, `"std::rc::Weak"` -> `"rc::Weak"`,
/// `"BTreeMap"` -> `"BTreeMap"` unchanged). The immediately-containing
/// module plus the type's own name is exactly the disambiguating
/// information `amenable`'s registration code adds when two std types
/// share a bare name (see [`proof_axis_covers`]) — and it's deliberately
/// *not* the full path, since `amenable_kani`'s evidence strings and
/// rustdoc's own canonical paths can legitimately disagree above the
/// module level (`std::rc::Weak` vs `alloc::rc::Weak` — same type, same
/// last two segments, different crate-qualified prefix).
fn last_two_segments(path: &str) -> String {
    let segments: Vec<&str> = path.split("::").collect();
    let start = segments.len().saturating_sub(2);
    segments[start..].join("::")
}

/// One actionable gap: a concrete next step for one type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AmenableGapKind {
    /// No `impl RustStdType for X` at all — nothing else can be checked
    /// until this exists.
    MissingProvenance,
    /// `RustStdType` is implemented, but this verifier has no registered
    /// proof.
    MissingProof { verifier: &'static str },
    /// Not actionable on a stable toolchain: the type itself is gated
    /// behind an unstable feature in `core`/`alloc`/`std`, so it can't be
    /// named from `amenable_std` without requiring nightly.
    BlockedNightly { feature_name: String },
}

impl std::fmt::Display for AmenableGapKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingProvenance => write!(f, "missing Provenance (impl RustStdType)"),
            Self::MissingProof { verifier } => write!(f, "missing {verifier} proof"),
            Self::BlockedNightly { feature_name } => {
                write!(f, "blocked on unstable feature `{feature_name}`")
            }
        }
    }
}

/// One row in the actionable gap checklist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AmenableGapEntry {
    pub type_path: String,
    pub type_kind: ItemKind,
    pub kind: AmenableGapKind,
}

/// Expand a coverage report into a flat, actionable gap list — one row
/// per concrete next step, not one row per type. A type missing both
/// `Provenance` and every proof produces one `MissingProvenance` gap
/// (proofs can't exist without it, so they aren't separately listed);
/// a type with `Provenance` but two missing verifiers produces two
/// `MissingProof` gaps. A type gated behind an unstable feature produces
/// one `BlockedNightly` gap instead of `MissingProvenance` — it isn't
/// actionable from a stable toolchain, so it shouldn't read as an
/// ordinary to-do item.
pub fn build_amenable_gaps(report: &AmenableCoverageReport) -> Vec<AmenableGapEntry> {
    let mut gaps = Vec::new();

    for entry in &report.entries {
        if !entry.has_provenance {
            let kind = match &entry.stability {
                Stability::Unstable { feature_name } => AmenableGapKind::BlockedNightly {
                    feature_name: feature_name.clone(),
                },
                Stability::Stable => AmenableGapKind::MissingProvenance,
            };
            gaps.push(AmenableGapEntry {
                type_path: entry.type_path.clone(),
                type_kind: entry.type_kind,
                kind,
            });
            continue;
        }

        for verifier in entry.missing_verifiers() {
            gaps.push(AmenableGapEntry {
                type_path: entry.type_path.clone(),
                type_kind: entry.type_kind,
                kind: AmenableGapKind::MissingProof { verifier },
            });
        }
    }

    gaps
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::amenable::{EvidenceLinkDump, ProofRecordDump};
    use crate::inventory::{Item, Stability};

    fn item(path: &str, kind: ItemKind) -> Item {
        let segments: Vec<String> = path.split("::").map(str::to_string).collect();
        Item {
            name: segments.last().cloned().unwrap_or_default(),
            path: segments,
            kind,
            is_generic: false,
            lifetime_params: Vec::new(),
            type_params: Vec::new(),
            alias_target: None,
            stability: Stability::Stable,
        }
    }

    fn unstable_item(path: &str, kind: ItemKind, feature_name: &str) -> Item {
        Item {
            stability: Stability::Unstable {
                feature_name: feature_name.to_string(),
            },
            ..item(path, kind)
        }
    }

    fn alias_item(path: &str, target: &str) -> Item {
        Item {
            alias_target: Some(target.to_string()),
            ..item(path, ItemKind::TypeAlias)
        }
    }

    fn proof(evidence: &str, verifier: &str) -> ProofRecordDump {
        ProofRecordDump {
            evidence: evidence.to_string(),
            verifier: verifier.to_string(),
        }
    }

    #[test]
    fn join_reports_full_coverage_for_bool_partial_for_uncovered_types() {
        let universe = Inventory {
            crate_name: "std".to_string(),
            crate_version: "test".to_string(),
            items: vec![
                item("bool", ItemKind::Primitive),
                item("alloc::collections::HashMap", ItemKind::Struct),
            ],
        };
        let covered: HashSet<String> = ["bool".to_string()].into_iter().collect();
        let registry = RegistryDump {
            evidence_links: vec![EvidenceLinkDump {
                name: "amenable_std::rust_std::RustStdStandard<bool>".to_string(),
                basis: "amenable_std::rust_std::RustStdStandard<bool>".to_string(),
                index: 0,
            }],
            proof_records: vec![
                proof("amenable_std::rust_std::RustStdStandard<bool>", "kani"),
                proof("amenable_std::rust_std::RustStdStandard<bool>", "creusot"),
                proof("amenable_std::rust_std::RustStdStandard<bool>", "verus"),
            ],
        };

        let report = build_amenable_coverage_report(&universe, &covered, &registry);

        let bool_entry = report
            .entries
            .iter()
            .find(|e| e.type_path == "bool")
            .expect("bool entry");
        assert!(bool_entry.fully_covered());
        assert!(bool_entry.missing_verifiers().is_empty());

        let map_entry = report
            .entries
            .iter()
            .find(|e| e.type_path == "alloc::collections::HashMap")
            .expect("HashMap entry");
        assert!(!map_entry.has_provenance);
        assert!(!map_entry.fully_covered());
        // No RustStdType impl at all — proof axis is moot, not "missing".
        assert!(map_entry.missing_verifiers().is_empty());
    }

    #[test]
    fn gaps_report_missing_provenance_once_not_per_verifier() {
        let universe = Inventory {
            crate_name: "std".to_string(),
            crate_version: "test".to_string(),
            items: vec![item("alloc::collections::HashMap", ItemKind::Struct)],
        };
        let covered = HashSet::new();
        let registry = RegistryDump {
            evidence_links: Vec::new(),
            proof_records: Vec::new(),
        };

        let report = build_amenable_coverage_report(&universe, &covered, &registry);
        let gaps = build_amenable_gaps(&report);

        assert_eq!(gaps.len(), 1);
        assert_eq!(gaps[0].kind, AmenableGapKind::MissingProvenance);
    }

    #[test]
    fn gaps_report_one_row_per_missing_verifier_when_provenance_exists() {
        let universe = Inventory {
            crate_name: "std".to_string(),
            crate_version: "test".to_string(),
            items: vec![item("i64", ItemKind::Primitive)],
        };
        let covered: HashSet<String> = ["i64".to_string()].into_iter().collect();
        let registry = RegistryDump {
            evidence_links: Vec::new(),
            proof_records: vec![proof(
                "amenable_std::rust_std::RustStdStandard<i64>",
                "kani",
            )],
        };

        let report = build_amenable_coverage_report(&universe, &covered, &registry);
        let gaps = build_amenable_gaps(&report);

        assert_eq!(gaps.len(), 2);
        assert!(gaps.iter().any(|g| g.kind
            == AmenableGapKind::MissingProof {
                verifier: "creusot"
            }));
        assert!(
            gaps.iter()
                .any(|g| g.kind == AmenableGapKind::MissingProof { verifier: "verus" })
        );
    }

    #[test]
    fn unstable_types_without_provenance_are_blocked_nightly_not_missing_provenance() {
        let universe = Inventory {
            crate_name: "std".to_string(),
            crate_version: "test".to_string(),
            items: vec![unstable_item(
                "core::cell::SyncUnsafeCell",
                ItemKind::Struct,
                "sync_unsafe_cell",
            )],
        };
        let covered = HashSet::new();
        let registry = RegistryDump {
            evidence_links: Vec::new(),
            proof_records: Vec::new(),
        };

        let report = build_amenable_coverage_report(&universe, &covered, &registry);
        let gaps = build_amenable_gaps(&report);

        assert_eq!(gaps.len(), 1);
        assert_eq!(
            gaps[0].kind,
            AmenableGapKind::BlockedNightly {
                feature_name: "sync_unsafe_cell".to_string()
            }
        );
    }

    #[test]
    fn type_alias_inherits_provenance_from_its_covered_target() {
        let universe = Inventory {
            crate_name: "core".to_string(),
            crate_version: "test".to_string(),
            items: vec![alias_item(
                "core::num::NonZeroI8",
                "core::num::nonzero::NonZero",
            )],
        };
        let covered: HashSet<String> = ["core::num::nonzero::NonZero".to_string()]
            .into_iter()
            .collect();
        let registry = RegistryDump {
            evidence_links: Vec::new(),
            proof_records: Vec::new(),
        };

        let report = build_amenable_coverage_report(&universe, &covered, &registry);
        let gaps = build_amenable_gaps(&report);

        let entry = report
            .entries
            .iter()
            .find(|e| e.type_path == "core::num::NonZeroI8")
            .expect("NonZeroI8 entry");
        assert!(entry.has_provenance);
        // Provenance is inherited from the alias target, but proofs are a
        // separate axis with no equivalent fallback — an alias with no
        // registered proofs still reports MissingProof, not
        // MissingProvenance.
        assert!(
            gaps.iter()
                .all(|g| matches!(g.kind, AmenableGapKind::MissingProof { .. })),
            "gaps: {gaps:#?}"
        );
    }

    #[test]
    fn type_alias_chain_of_two_hops_resolves_to_a_covered_primitive() {
        // std::os::raw::c_char -> core::ffi::c_char -> i8 (a two-hop chain,
        // matching the real std shape this regression was found against).
        let universe = Inventory {
            crate_name: "std".to_string(),
            crate_version: "test".to_string(),
            items: vec![
                alias_item("std::os::raw::c_char", "core::ffi::c_char"),
                alias_item("core::ffi::c_char", "i8"),
            ],
        };
        let covered: HashSet<String> = ["i8".to_string()].into_iter().collect();
        let registry = RegistryDump {
            evidence_links: Vec::new(),
            proof_records: Vec::new(),
        };

        let report = build_amenable_coverage_report(&universe, &covered, &registry);

        let raw_c_char = report
            .entries
            .iter()
            .find(|e| e.type_path == "std::os::raw::c_char")
            .expect("std::os::raw::c_char entry");
        assert!(raw_c_char.has_provenance);
    }

    #[test]
    fn strip_generic_args_truncates_at_the_first_angle_bracket() {
        assert_eq!(strip_generic_args("BTreeMap<i32, i32>"), "BTreeMap");
        assert_eq!(strip_generic_args("MutexGuard<'static, i32>"), "MutexGuard");
        assert_eq!(
            strip_generic_args("Splice<'static, VecIntoIter<i32>>"),
            "Splice"
        );
        assert_eq!(strip_generic_args("bool"), "bool");
        assert_eq!(strip_generic_args("i64"), "i64");
    }

    #[test]
    fn a_proof_registered_against_a_witness_instantiation_covers_the_generic_carrier() {
        // BTreeMap<i32, i32> is a witness instantiation — the generic
        // BTreeMap itself is what the universe inventory (and a human
        // reading the gap report) actually cares about.
        let universe = Inventory {
            crate_name: "alloc".to_string(),
            crate_version: "test".to_string(),
            items: vec![item("alloc::collections::BTreeMap", ItemKind::Struct)],
        };
        let covered = HashSet::new();
        let registry = RegistryDump {
            evidence_links: Vec::new(),
            proof_records: vec![proof(
                "amenable_std::rust_std::RustStdStandard<BTreeMap<i32, i32>>",
                "kani",
            )],
        };

        let report = build_amenable_coverage_report(&universe, &covered, &registry);
        let gaps = build_amenable_gaps(&report);

        let entry = report
            .entries
            .iter()
            .find(|e| e.type_path == "alloc::collections::BTreeMap")
            .expect("BTreeMap entry");
        assert!(
            entry.kani,
            "a BTreeMap<i32, i32> proof should cover generic BTreeMap"
        );
        assert!(
            gaps.iter()
                .all(|g| !matches!(g.kind, AmenableGapKind::MissingProof { verifier: "kani" })),
            "gaps: {gaps:#?}"
        );
    }

    #[test]
    fn a_type_alias_inherits_a_proof_registered_against_its_resolved_targets_witness() {
        // NonZeroI8 is a type alias for NonZero<i8> — the alias's own name
        // never appears as evidence, only its resolved target's witness
        // instantiation does, so covering NonZero<i8> should cover
        // NonZeroI8 too, via the alias chain.
        let universe = Inventory {
            crate_name: "core".to_string(),
            crate_version: "test".to_string(),
            items: vec![
                item("core::num::nonzero::NonZero", ItemKind::Struct),
                alias_item("core::num::NonZeroI8", "core::num::nonzero::NonZero"),
            ],
        };
        let covered: HashSet<String> = ["core::num::nonzero::NonZero".to_string()]
            .into_iter()
            .collect();
        let registry = RegistryDump {
            evidence_links: Vec::new(),
            proof_records: vec![proof(
                "amenable_std::rust_std::RustStdStandard<NonZero<i8>>",
                "kani",
            )],
        };

        let report = build_amenable_coverage_report(&universe, &covered, &registry);
        let gaps = build_amenable_gaps(&report);

        let nonzero_entry = report
            .entries
            .iter()
            .find(|e| e.type_path == "core::num::nonzero::NonZero")
            .expect("NonZero entry");
        assert!(nonzero_entry.kani);

        let alias_entry = report
            .entries
            .iter()
            .find(|e| e.type_path == "core::num::NonZeroI8")
            .expect("NonZeroI8 entry");
        assert!(
            alias_entry.kani,
            "NonZeroI8 should inherit kani coverage from its resolved target's witness proof"
        );
        assert!(
            gaps.iter()
                .all(|g| !matches!(g.kind, AmenableGapKind::MissingProof { verifier: "kani" })),
            "gaps: {gaps:#?}"
        );
    }

    #[test]
    fn last_two_segments_reduces_a_path_to_its_containing_module_and_own_name() {
        assert_eq!(last_two_segments("alloc::rc::Weak"), "rc::Weak");
        assert_eq!(last_two_segments("std::rc::Weak"), "rc::Weak");
        assert_eq!(last_two_segments("BTreeMap"), "BTreeMap");
        assert_eq!(last_two_segments("i64"), "i64");
    }

    #[test]
    fn same_named_types_in_different_modules_are_disambiguated_by_their_qualified_evidence() {
        // alloc::rc::Weak and alloc::sync::Weak share a bare name — only a
        // proof registered against the qualified path (as amenable_kani's
        // alloc_rc.rs/alloc_sync.rs now do) can tell them apart.
        let universe = Inventory {
            crate_name: "alloc".to_string(),
            crate_version: "test".to_string(),
            items: vec![
                item("alloc::rc::Weak", ItemKind::Struct),
                item("alloc::sync::Weak", ItemKind::Struct),
            ],
        };
        let covered = HashSet::new();
        let registry = RegistryDump {
            evidence_links: Vec::new(),
            proof_records: vec![proof(
                "amenable_std::rust_std::RustStdStandard<std::rc::Weak<i32>>",
                "kani",
            )],
        };

        let report = build_amenable_coverage_report(&universe, &covered, &registry);

        let rc_weak = report
            .entries
            .iter()
            .find(|e| e.type_path == "alloc::rc::Weak")
            .expect("alloc::rc::Weak entry");
        assert!(rc_weak.kani, "rc::Weak's own proof should cover it");

        let sync_weak = report
            .entries
            .iter()
            .find(|e| e.type_path == "alloc::sync::Weak")
            .expect("alloc::sync::Weak entry");
        assert!(
            !sync_weak.kani,
            "sync::Weak has no proof of its own and must not inherit rc::Weak's"
        );
    }

    #[test]
    fn an_ambiguous_bare_name_is_trusted_for_neither_colliding_type() {
        // alloc::string::Drain and alloc::vec::Drain share a bare name.
        // A proof registered under the unqualified bare name "Drain" (no
        // "::" -- last_two_segments is a no-op on it) genuinely can't be
        // attributed to either one from the string alone, so *neither*
        // should read as covered until amenable's own registration is
        // qualified enough to disambiguate -- silently crediting the
        // "obviously intended" owner (String, since it's the one that
        // actually registered it bare) would just be a quieter version of
        // the same false-positive bug, trading "which of two types gets
        // the wrong answer" for "only one of two types gets the wrong
        // answer" instead of fixing the actual ambiguity.
        let universe = Inventory {
            crate_name: "alloc".to_string(),
            crate_version: "test".to_string(),
            items: vec![
                item("alloc::string::Drain", ItemKind::Struct),
                item("alloc::vec::Drain", ItemKind::Struct),
            ],
        };
        let covered = HashSet::new();
        let registry = RegistryDump {
            evidence_links: Vec::new(),
            // Registered bare, exactly as alloc_string.rs really does --
            // no qualification, no prefix alias.
            proof_records: vec![proof(
                "amenable_std::rust_std::RustStdStandard<Drain<'static>>",
                "kani",
            )],
        };

        let report = build_amenable_coverage_report(&universe, &covered, &registry);

        let string_drain = report
            .entries
            .iter()
            .find(|e| e.type_path == "alloc::string::Drain")
            .expect("alloc::string::Drain entry");
        assert!(
            !string_drain.kani,
            "an ambiguous bare name can't be trusted even for its \"real\" owner"
        );

        let vec_drain = report
            .entries
            .iter()
            .find(|e| e.type_path == "alloc::vec::Drain")
            .expect("alloc::vec::Drain entry");
        assert!(!vec_drain.kani, "Vec::Drain has no proof of its own");
    }
}
