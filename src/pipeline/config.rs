//! Tracked crate lists shared by all pipeline stages.

use std::collections::HashSet;
use std::path::Path;
use tracing::instrument;

use crate::error::ElicitDocResult;

/// Workspace members that compose domain APIs rather than mirroring one upstream dependency.
///
/// These are excluded when comparing workspace `elicit_*` members to configured targets.
pub const INTERFACE_SHADOW_CRATES: &[&str] = &[
    "elicit_db",
    "elicit_ui",
    "elicit_gis",
    "elicit_temporal",
    "elicit_server",
];

/// One upstream crate tracked for both core impl coverage and shadow mirror coverage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrackedTarget {
    /// Upstream dependency name (single source of truth for the target crate version).
    pub upstream: &'static str,
    /// Workspace member that mirrors the upstream public API.
    pub shadow: &'static str,
    /// When true, run impl-dep builds via elicitation's dependency edge for core metrics.
    pub elicitation_impl: bool,
    /// Planned or active `elicitation` Cargo feature for the optional dep.
    pub elicitation_feature: &'static str,
    /// Extra features when documenting the dep from `elicitation` for impl coverage.
    pub impl_dep_features: &'static [&'static str],
}

/// Canonical target list: one upstream crate, core metrics + shadow metrics.
pub const TRACKED_TARGETS: &[TrackedTarget] = &[
    TrackedTarget {
        upstream: "accesskit",
        shadow: "elicit_accesskit",
        elicitation_impl: true,
        elicitation_feature: "accesskit",
        impl_dep_features: &["serde", "schemars"],
    },
    TrackedTarget {
        upstream: "axum",
        shadow: "elicit_axum",
        elicitation_impl: false,
        elicitation_feature: "axum-types",
        impl_dep_features: &[],
    },
    TrackedTarget {
        upstream: "bevy",
        shadow: "elicit_bevy",
        elicitation_impl: true,
        elicitation_feature: "bevy-types",
        impl_dep_features: &[],
    },
    TrackedTarget {
        upstream: "chrono",
        shadow: "elicit_chrono",
        elicitation_impl: true,
        elicitation_feature: "chrono",
        impl_dep_features: &["serde"],
    },
    TrackedTarget {
        upstream: "clap",
        shadow: "elicit_clap",
        elicitation_impl: true,
        elicitation_feature: "clap-types",
        impl_dep_features: &[],
    },
    TrackedTarget {
        upstream: "csv",
        shadow: "elicit_csv",
        elicitation_impl: true,
        elicitation_feature: "csv-types",
        impl_dep_features: &[],
    },
    TrackedTarget {
        upstream: "egui",
        shadow: "elicit_egui",
        elicitation_impl: true,
        elicitation_feature: "egui-types",
        impl_dep_features: &[],
    },
    TrackedTarget {
        upstream: "geo",
        shadow: "elicit_geo",
        elicitation_impl: true,
        elicitation_feature: "geo",
        impl_dep_features: &["use-serde"],
    },
    TrackedTarget {
        upstream: "geo-types",
        shadow: "elicit_geo_types",
        elicitation_impl: true,
        elicitation_feature: "geo-types",
        impl_dep_features: &["serde"],
    },
    TrackedTarget {
        upstream: "geojson",
        shadow: "elicit_geojson",
        elicitation_impl: true,
        elicitation_feature: "geojson-types",
        impl_dep_features: &[],
    },
    TrackedTarget {
        upstream: "georaster",
        shadow: "elicit_georaster",
        elicitation_impl: true,
        elicitation_feature: "georaster-types",
        impl_dep_features: &[],
    },
    TrackedTarget {
        upstream: "jiff",
        shadow: "elicit_jiff",
        elicitation_impl: true,
        elicitation_feature: "jiff",
        impl_dep_features: &["serde"],
    },
    TrackedTarget {
        upstream: "leptos",
        shadow: "elicit_leptos",
        elicitation_impl: false,
        elicitation_feature: "leptos-types",
        impl_dep_features: &[],
    },
    TrackedTarget {
        upstream: "polars",
        shadow: "elicit_polars",
        elicitation_impl: false,
        elicitation_feature: "polars-types",
        impl_dep_features: &[],
    },
    TrackedTarget {
        upstream: "proj",
        shadow: "elicit_proj",
        elicitation_impl: true,
        elicitation_feature: "proj-types",
        impl_dep_features: &["geo-types"],
    },
    TrackedTarget {
        upstream: "ratatui",
        shadow: "elicit_ratatui",
        elicitation_impl: true,
        elicitation_feature: "ratatui",
        impl_dep_features: &[],
    },
    TrackedTarget {
        upstream: "redb",
        shadow: "elicit_redb",
        elicitation_impl: true,
        elicitation_feature: "redb-types",
        impl_dep_features: &[],
    },
    TrackedTarget {
        upstream: "regex",
        shadow: "elicit_regex",
        elicitation_impl: true,
        elicitation_feature: "regex",
        impl_dep_features: &[],
    },
    TrackedTarget {
        upstream: "reqwest",
        shadow: "elicit_reqwest",
        elicitation_impl: true,
        elicitation_feature: "reqwest",
        impl_dep_features: &["json", "cookies", "stream"],
    },
    TrackedTarget {
        upstream: "rstar",
        shadow: "elicit_rstar",
        elicitation_impl: true,
        elicitation_feature: "rstar-types",
        impl_dep_features: &["serde"],
    },
    TrackedTarget {
        upstream: "serde",
        shadow: "elicit_serde",
        elicitation_impl: true,
        elicitation_feature: "serde",
        impl_dep_features: &[],
    },
    TrackedTarget {
        upstream: "serde_json",
        shadow: "elicit_serde_json",
        elicitation_impl: true,
        elicitation_feature: "serde_json",
        impl_dep_features: &[],
    },
    TrackedTarget {
        upstream: "sqlx",
        shadow: "elicit_sqlx",
        elicitation_impl: true,
        elicitation_feature: "sqlx-types",
        impl_dep_features: &[],
    },
    TrackedTarget {
        upstream: "surrealdb-types",
        shadow: "elicit_surrealdb",
        elicitation_impl: false,
        elicitation_feature: "surrealdb-types",
        impl_dep_features: &[],
    },
    TrackedTarget {
        upstream: "time",
        shadow: "elicit_time",
        elicitation_impl: true,
        elicitation_feature: "time",
        impl_dep_features: &["serde", "serde-human-readable", "serde-well-known"],
    },
    TrackedTarget {
        upstream: "tokio",
        shadow: "elicit_tokio",
        elicitation_impl: true,
        elicitation_feature: "tokio",
        impl_dep_features: &[],
    },
    TrackedTarget {
        upstream: "toml",
        shadow: "elicit_toml",
        elicitation_impl: true,
        elicitation_feature: "toml-types",
        impl_dep_features: &["serde"],
    },
    TrackedTarget {
        upstream: "tower",
        shadow: "elicit_tower",
        elicitation_impl: true,
        elicitation_feature: "tower-types",
        impl_dep_features: &[],
    },
    TrackedTarget {
        upstream: "uom",
        shadow: "elicit_uom",
        elicitation_impl: false,
        elicitation_feature: "uom-types",
        impl_dep_features: &[],
    },
    TrackedTarget {
        upstream: "url",
        shadow: "elicit_url",
        elicitation_impl: true,
        elicitation_feature: "url",
        impl_dep_features: &["serde"],
    },
    TrackedTarget {
        upstream: "uuid",
        shadow: "elicit_uuid",
        elicitation_impl: true,
        elicitation_feature: "uuid",
        impl_dep_features: &["serde"],
    },
    TrackedTarget {
        upstream: "wgpu",
        shadow: "elicit_wgpu",
        elicitation_impl: true,
        elicitation_feature: "wgpu-types",
        impl_dep_features: &[],
    },
    TrackedTarget {
        upstream: "winit",
        shadow: "elicit_winit",
        elicitation_impl: true,
        elicitation_feature: "winit-types",
        impl_dep_features: &[],
    },
    TrackedTarget {
        upstream: "wkb",
        shadow: "elicit_wkb",
        elicitation_impl: true,
        elicitation_feature: "wkb-types",
        impl_dep_features: &[],
    },
    TrackedTarget {
        upstream: "wkt",
        shadow: "elicit_wkt",
        elicitation_impl: true,
        elicitation_feature: "wkt-types",
        impl_dep_features: &["geo-types", "serde"],
    },
];

/// Returns `true` when `crate_name` is an interface crate rather than an upstream mirror.
#[instrument(skip(crate_name))]
pub fn is_interface_shadow_crate(crate_name: &str) -> bool {
    INTERFACE_SHADOW_CRATES.contains(&crate_name)
}

/// Look up a tracked target by upstream crate name.
#[instrument(skip(upstream))]
pub fn tracked_target_for_upstream(upstream: &str) -> Option<&'static TrackedTarget> {
    TRACKED_TARGETS
        .iter()
        .find(|target| target.upstream == upstream)
}

/// Look up a tracked target by shadow member crate name.
#[instrument(skip(shadow))]
pub fn tracked_target_for_shadow(shadow: &str) -> Option<&'static TrackedTarget> {
    TRACKED_TARGETS
        .iter()
        .find(|target| target.shadow == shadow)
}

/// Upstream crate names in [`TRACKED_TARGETS`].
#[instrument]
pub fn tracked_upstream_crates() -> HashSet<&'static str> {
    TRACKED_TARGETS
        .iter()
        .map(|target| target.upstream)
        .collect()
}

/// List `elicit_*` workspace members from the elicitation workspace metadata.
#[instrument(skip(workspace))]
pub fn list_elicit_workspace_members(workspace: &Path) -> ElicitDocResult<Vec<String>> {
    let meta = cargo_metadata::MetadataCommand::new()
        .current_dir(workspace)
        .exec()?;

    let mut members: Vec<String> = meta
        .packages
        .iter()
        .filter(|pkg| pkg.name.starts_with("elicit_"))
        .map(|pkg| pkg.name.to_string())
        .collect();
    members.sort();
    Ok(members)
}

/// Workspace `elicit_*` mirror members with no entry in [`TRACKED_TARGETS`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackedTargetRosterGap {
    pub members_without_tracked_target: Vec<String>,
}

/// Compare workspace members against the single tracked-target list.
#[instrument(skip(workspace_members))]
pub fn compare_tracked_target_roster(workspace_members: &[String]) -> TrackedTargetRosterGap {
    let configured_shadows: HashSet<&str> = TRACKED_TARGETS.iter().map(|t| t.shadow).collect();

    let members_without_tracked_target: Vec<String> = workspace_members
        .iter()
        .filter(|member| {
            !is_interface_shadow_crate(member) && !configured_shadows.contains(member.as_str())
        })
        .cloned()
        .collect();

    TrackedTargetRosterGap {
        members_without_tracked_target,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracked_targets_have_unique_upstream_and_shadow_names() {
        let mut upstream = HashSet::new();
        let mut shadow = HashSet::new();
        for target in TRACKED_TARGETS {
            assert!(
                upstream.insert(target.upstream),
                "duplicate upstream {}",
                target.upstream
            );
            assert!(
                shadow.insert(target.shadow),
                "duplicate shadow {}",
                target.shadow
            );
        }
    }

    #[test]
    fn bevy_is_tracked_for_core_and_shadow() {
        let target = tracked_target_for_upstream("bevy").expect("bevy target");
        assert_eq!(target.shadow, "elicit_bevy");
        assert!(target.elicitation_impl);
        assert_eq!(target.elicitation_feature, "bevy-types");
    }

    #[test]
    fn shadow_only_targets_are_not_elicitation_impl() {
        for upstream in ["axum", "leptos", "polars", "surrealdb-types", "uom"] {
            let target = tracked_target_for_upstream(upstream).expect(upstream);
            assert!(!target.elicitation_impl, "{upstream} should be shadow-only");
        }
    }

    #[test]
    fn interface_crates_are_excluded_from_roster_gaps() {
        let members = vec![
            "elicit_bevy".to_string(),
            "elicit_db".to_string(),
            "elicit_unknown".to_string(),
        ];
        let gaps = compare_tracked_target_roster(&members);
        assert!(
            !gaps
                .members_without_tracked_target
                .contains(&"elicit_db".to_string())
        );
        assert!(
            gaps.members_without_tracked_target
                .contains(&"elicit_unknown".to_string())
        );
    }
}
