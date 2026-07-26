//! Trenchcoat overlay digest — distinct-name wrappers for orphan-blocked foreign types.

use std::collections::HashMap;
use tracing::instrument;

use serde::{Deserialize, Serialize};

use crate::collect::TraitPrereqs;
use crate::inventory::Inventory;
use crate::trenchcoat::WrapperCoverageMap;

/// One foreign type row in the overlay digest.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TrenchcoatOverlayRow {
    pub foreign_type: String,
    pub orphan_blocked: bool,
    pub wrapper_count: usize,
    pub complete_wrapper_count: usize,
    pub wrapper_paths: Vec<String>,
    pub effective_path: EffectiveCoveragePath,
}

/// How a foreign type can reach elicitation coverage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EffectiveCoveragePath {
    /// At least one wrapper has `ElicitComplete`.
    TrenchcoatComplete,
    /// Wrapper exists but is not yet complete.
    TrenchcoatPartial,
    /// No trenchcoat; direct impl blocked by orphan rule on missing external traits.
    OrphanBlockedUnwrapped,
    /// Foreign type already supports direct `ElicitComplete`.
    DirectEligible,
    /// Foreign type surfaced but prereqs unknown.
    Unknown,
}

impl std::fmt::Display for EffectiveCoveragePath {
    #[instrument(skip(self, f))]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TrenchcoatComplete => write!(f, "trenchcoat (complete)"),
            Self::TrenchcoatPartial => write!(f, "trenchcoat (partial)"),
            Self::OrphanBlockedUnwrapped => write!(f, "orphan-blocked, unwrapped"),
            Self::DirectEligible => write!(f, "direct-eligible"),
            Self::Unknown => write!(f, "unknown"),
        }
    }
}

/// Overlay digest for one impl-tracked dependency crate.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TrenchcoatOverlayDigest {
    pub report_crate: String,
    pub foreign_types_in_inventory: usize,
    pub orphan_blocked_types: usize,
    pub direct_eligible_types: usize,
    pub with_trenchcoat_wrapper: usize,
    pub with_complete_trenchcoat: usize,
    pub unwrapped_orphan_blocked: usize,
    pub rows: Vec<TrenchcoatOverlayRow>,
}

#[instrument(skip(report_crate, inventory, prereqs, wrapper_coverage))]
pub fn build_trenchcoat_overlay_digest(
    report_crate: &str,
    inventory: &Inventory,
    prereqs: &HashMap<String, TraitPrereqs>,
    wrapper_coverage: &WrapperCoverageMap,
) -> TrenchcoatOverlayDigest {
    let crate_prefix = format!("{}::", report_crate.replace('-', "_"));
    let mut rows = Vec::new();
    let mut foreign_types_in_inventory = 0usize;
    let mut orphan_blocked_types = 0usize;
    let mut direct_eligible_types = 0usize;
    let mut with_trenchcoat_wrapper = 0usize;
    let mut with_complete_trenchcoat = 0usize;
    let mut unwrapped_orphan_blocked = 0usize;

    for item in inventory.items.iter().filter(|i| i.kind.is_type()) {
        let type_path = item.path_str();
        if !type_path.starts_with(&crate_prefix) && !type_path.starts_with(report_crate) {
            continue;
        }

        foreign_types_in_inventory += 1;
        let prereq = prereqs.get(&type_path);
        let orphan_blocked = prereq.is_some_and(|p| !p.can_be_direct());
        let direct_eligible = prereq.is_some_and(|p| p.can_be_direct());

        if orphan_blocked {
            orphan_blocked_types += 1;
        }
        if direct_eligible {
            direct_eligible_types += 1;
        }

        let providers = wrapper_coverage.get(&type_path);
        let wrapper_count = providers.map_or(0, Vec::len);
        let complete_wrapper_count = providers
            .map(|providers| {
                providers
                    .iter()
                    .filter(|provider| provider.wrapper_elicit_complete)
                    .count()
            })
            .unwrap_or(0);
        let wrapper_paths: Vec<String> = providers
            .map(|providers| {
                providers
                    .iter()
                    .map(|provider| provider.wrapper_path.clone())
                    .collect()
            })
            .unwrap_or_default();

        if wrapper_count > 0 {
            with_trenchcoat_wrapper += 1;
        }
        if complete_wrapper_count > 0 {
            with_complete_trenchcoat += 1;
        }
        if orphan_blocked && wrapper_count == 0 {
            unwrapped_orphan_blocked += 1;
        }

        let effective_path = classify_path(
            orphan_blocked,
            direct_eligible,
            wrapper_count,
            complete_wrapper_count,
        );

        rows.push(TrenchcoatOverlayRow {
            foreign_type: type_path,
            orphan_blocked,
            wrapper_count,
            complete_wrapper_count,
            wrapper_paths,
            effective_path,
        });
    }

    rows.sort_by(|left, right| {
        left.effective_path
            .priority()
            .cmp(&right.effective_path.priority())
            .then(left.foreign_type.cmp(&right.foreign_type))
    });

    TrenchcoatOverlayDigest {
        report_crate: report_crate.to_string(),
        foreign_types_in_inventory,
        orphan_blocked_types,
        direct_eligible_types,
        with_trenchcoat_wrapper,
        with_complete_trenchcoat,
        unwrapped_orphan_blocked,
        rows,
    }
}

impl EffectiveCoveragePath {
    #[instrument(skip(self))]
    fn priority(self) -> u8 {
        match self {
            Self::OrphanBlockedUnwrapped => 0,
            Self::TrenchcoatPartial => 1,
            Self::Unknown => 2,
            Self::TrenchcoatComplete => 3,
            Self::DirectEligible => 4,
        }
    }
}

#[instrument(skip(orphan_blocked, direct_eligible, wrapper_count, complete_wrapper_count))]
fn classify_path(
    orphan_blocked: bool,
    direct_eligible: bool,
    wrapper_count: usize,
    complete_wrapper_count: usize,
) -> EffectiveCoveragePath {
    if complete_wrapper_count > 0 {
        EffectiveCoveragePath::TrenchcoatComplete
    } else if wrapper_count > 0 {
        EffectiveCoveragePath::TrenchcoatPartial
    } else if orphan_blocked {
        EffectiveCoveragePath::OrphanBlockedUnwrapped
    } else if direct_eligible {
        EffectiveCoveragePath::DirectEligible
    } else {
        EffectiveCoveragePath::Unknown
    }
}

#[instrument(skip(digest))]
pub fn render_trenchcoat_overlay_markdown(digest: &TrenchcoatOverlayDigest) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "# Trenchcoat overlay: {}\n\n",
        digest.report_crate
    ));
    out.push_str("_Paradigm: distinct-name wrappers in elicitation core (`*Select`, hand-written newtypes). Shadow mirrors are tracked separately._\n\n");

    out.push_str("## Summary\n\n");
    out.push_str("| Metric | Count |\n|--------|------:|\n");
    out.push_str(&format!(
        "| Foreign types in inventory | {} |\n",
        digest.foreign_types_in_inventory
    ));
    out.push_str(&format!(
        "| Orphan-blocked (missing serde/schema) | {} |\n",
        digest.orphan_blocked_types
    ));
    out.push_str(&format!(
        "| Direct-eligible | {} |\n",
        digest.direct_eligible_types
    ));
    out.push_str(&format!(
        "| With trenchcoat wrapper | {} |\n",
        digest.with_trenchcoat_wrapper
    ));
    out.push_str(&format!(
        "| With complete trenchcoat | {} |\n",
        digest.with_complete_trenchcoat
    ));
    out.push_str(&format!(
        "| Orphan-blocked & unwrapped | {} |\n\n",
        digest.unwrapped_orphan_blocked
    ));

    out.push_str("## Foreign types\n\n");
    out.push_str("| Foreign type | Effective path | Wrappers | Complete | Orphan-blocked |\n");
    out.push_str("|--------------|----------------|----------|--------:|---------------:|\n");
    for row in &digest.rows {
        let wrapper_list = if row.wrapper_paths.is_empty() {
            "—".to_string()
        } else {
            row.wrapper_paths.join("; ")
        };
        out.push_str(&format!(
            "| `{}` | {} | {} ({}) | {} | {} |\n",
            row.foreign_type,
            row.effective_path,
            row.wrapper_count,
            wrapper_list,
            row.complete_wrapper_count,
            if row.orphan_blocked { "yes" } else { "no" },
        ));
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collect::TraitPrereqs;
    use crate::inventory::{Item, ItemKind};
    use crate::trenchcoat::WrapperCoverage;

    #[test]
    fn overlay_marks_orphan_blocked_without_wrapper() {
        let inventory = Inventory {
            crate_name: "url".to_string(),
            crate_version: "1".to_string(),
            items: vec![Item {
                path: vec!["url".to_string(), "Url".to_string()],
                kind: ItemKind::Struct,
                name: "Url".to_string(),
                is_generic: false,
                lifetime_params: Vec::new(),
                type_params: Vec::new(),
                alias_target: None,
                is_unstable: false,
            }],
        };
        let mut prereqs = HashMap::new();
        prereqs.insert(
            "url::Url".to_string(),
            TraitPrereqs {
                serialize: false,
                ..TraitPrereqs::default()
            },
        );
        let digest = build_trenchcoat_overlay_digest("url", &inventory, &prereqs, &HashMap::new());
        assert_eq!(digest.unwrapped_orphan_blocked, 1);
        assert_eq!(
            digest.rows[0].effective_path,
            EffectiveCoveragePath::OrphanBlockedUnwrapped
        );
    }

    #[test]
    fn overlay_counts_complete_trenchcoat() {
        let inventory = Inventory {
            crate_name: "url".to_string(),
            crate_version: "1".to_string(),
            items: vec![Item {
                path: vec!["url".to_string(), "Url".to_string()],
                kind: ItemKind::Struct,
                name: "Url".to_string(),
                is_generic: false,
                lifetime_params: Vec::new(),
                type_params: Vec::new(),
                alias_target: None,
                is_unstable: false,
            }],
        };
        let mut prereqs = HashMap::new();
        prereqs.insert(
            "url::Url".to_string(),
            TraitPrereqs {
                serialize: false,
                ..TraitPrereqs::default()
            },
        );
        let mut wrapper_coverage = WrapperCoverageMap::new();
        wrapper_coverage.insert(
            "url::Url".to_string(),
            vec![WrapperCoverage {
                wrapper_path: "elicitation::UrlSelect".to_string(),
                wrapper_elicit_complete: true,
                wrapper_prereqs: TraitPrereqs::default(),
            }],
        );
        let digest =
            build_trenchcoat_overlay_digest("url", &inventory, &prereqs, &wrapper_coverage);
        assert_eq!(digest.with_complete_trenchcoat, 1);
        assert_eq!(
            digest.rows[0].effective_path,
            EffectiveCoveragePath::TrenchcoatComplete
        );
    }
}
