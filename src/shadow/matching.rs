//! Name matching, drift detection, and method/trait map lookups.

use std::collections::{BTreeSet, HashMap};
use tracing::instrument;

use crate::inventory::{Item, ItemKind};

/// Look up `key` in `map`, falling back to a suffix match on the bare trait name.
///
/// External traits in a shadow crate's rustdoc JSON resolve to their internal module
/// path (e.g. `chrono::traits::Datelike`) rather than the public re-export path
/// (`chrono::Datelike`) because `collect_public_same_crate_reexport_aliases` only
/// covers the shadow crate's own re-exports.  The target map uses the public path
/// as its key, so a direct lookup misses.  Matching by bare name bridges the gap.
#[instrument]
pub(super) fn trait_impls_for_path<'a>(
    key: &str,
    map: &'a HashMap<String, BTreeSet<String>>,
) -> Option<&'a BTreeSet<String>> {
    if let Some(v) = map.get(key) {
        return Some(v);
    }
    let bare = key.split("::").last()?;
    let suffix = format!("::{bare}");
    let mut matches = map
        .iter()
        .filter(|(k, _)| k.as_str() == bare || k.ends_with(&suffix));
    let first = matches.next();
    if matches.next().is_some() {
        tracing::warn!(
            key,
            bare,
            "multiple shadow trait keys share bare name; suffix match is ambiguous"
        );
        return None;
    }
    first.map(|(_, v)| v)
}

/// Look up the method set for a type by its inventory path.
///
/// First tries an exact path match; falls back to any entry whose last
/// `::Name` segment matches, since rustdoc canonical paths may differ from
/// the re-export paths used in the inventory (e.g. `reqwest::async_impl::client::Client`
/// vs the inventory's `reqwest::Client`).
#[instrument]
pub(super) fn methods_for_path(
    item_path: &str,
    methods: &HashMap<String, BTreeSet<String>>,
) -> BTreeSet<String> {
    if let Some(m) = methods.get(item_path) {
        return m.clone();
    }
    let bare = item_path.split("::").last().unwrap_or(item_path);
    let suffix = format!("::{bare}");
    let crate_prefix = item_path.split("::").next().unwrap_or("");
    let matches: Vec<(&String, &BTreeSet<String>)> = methods
        .iter()
        .filter(|(path, _)| *path == bare || path.ends_with(&suffix))
        .collect();
    match matches.len() {
        0 => BTreeSet::new(),
        1 => matches[0].1.clone(),
        _ => {
            // Multiple keys share the bare name; prefer the one whose crate prefix
            // matches the lookup path to break the ambiguity deterministically.
            tracing::debug!(
                item_path,
                bare,
                candidates = ?matches.iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>(),
                "multiple suffix matches for method lookup; preferring same-crate key"
            );
            if let Some((_, m)) = matches
                .iter()
                .find(|(k, _)| k.split("::").next() == Some(crate_prefix))
            {
                (*m).clone()
            } else {
                matches[0].1.clone()
            }
        }
    }
}

#[instrument(skip(item))]
pub(super) fn counts_toward_shadow_coverage(item: &Item) -> bool {
    item.kind != ItemKind::Module
}

/// Normalize a type name for **drift detection only** — lowercase + snake_case,
/// but do NOT strip crate-specific prefixes.
///
/// Prefix stripping (`Egui`, `Bevy`, etc.) is intentionally omitted: if a shadow
/// item is named `EguiVec2` when it should be `Vec2`, that is a naming error that
/// should appear as `Missing`/`Extra`, not a drift match.  Drift detection is
/// reserved for genuine upstream renames (e.g. `Vec3A` → `Vec3Aligned`).
#[instrument(skip(name))]
pub(super) fn normalize_name(name: &str) -> String {
    to_snake_case(name).to_lowercase()
}

/// Simple PascalCase → snake_case conversion.
#[instrument(skip(s))]
fn to_snake_case(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 4);
    for (i, ch) in s.char_indices() {
        if ch.is_uppercase() && i > 0 {
            out.push('_');
        }
        out.push(ch.to_lowercase().next().unwrap_or(ch));
    }
    out
}

/// Attempt a fuzzy drift match: find a shadow item whose normalized name is
/// within edit distance 2 of the target's normalized name.
#[instrument]
pub(super) fn find_drift_match<'a>(
    target_item: &Item,
    shadow_names: &HashMap<String, Vec<&'a Item>>,
) -> Option<(&'a Item, f32)> {
    let target_norm = normalize_name(&target_item.name);
    let mut best: Option<(&Item, f32)> = None;

    for (shadow_norm, candidates) in shadow_names {
        let dist = edit_distance(&target_norm, shadow_norm);
        let max_len = target_norm.len().max(shadow_norm.len());
        if max_len == 0 {
            continue;
        }
        let confidence = 1.0 - (dist as f32 / max_len as f32);
        if confidence < 0.75 {
            continue;
        }
        for shadow_item in candidates {
            if shadow_item.kind != target_item.kind {
                continue;
            }
            if best.is_none_or(|(_, c)| confidence > c) {
                best = Some((shadow_item, confidence));
            }
        }
    }

    best
}

/// Simple iterative Levenshtein edit distance.
#[instrument(skip(a, b))]
fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let m = a.len();
    let n = b.len();
    let mut dp = vec![vec![0usize; n + 1]; m + 1];
    for (i, row) in dp.iter_mut().enumerate().take(m + 1) {
        row[0] = i;
    }
    for (j, cell) in dp[0].iter_mut().enumerate().take(n + 1) {
        *cell = j;
    }
    for i in 1..=m {
        for j in 1..=n {
            dp[i][j] = if a[i - 1] == b[j - 1] {
                dp[i - 1][j - 1]
            } else {
                1 + dp[i - 1][j].min(dp[i][j - 1]).min(dp[i - 1][j - 1])
            };
        }
    }
    dp[m][n]
}
