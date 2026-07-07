//! Directory layout for inspectable pipeline cache artifacts.

use std::path::{Path, PathBuf};

use tracing::instrument;

use crate::error::ElicitDocResult;

/// Cache key identifying one rustdoc build context.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CacheKey {
    /// Workspace member crate (e.g. `elicitation`, `elicit_reqwest`).
    Member(String),
    /// Third-party dep resolved from `elicitation` for impl coverage.
    ImplDep(String),
    /// Upstream dep resolved from a shadow member for shadow coverage.
    ShadowDep { shadow: String, target: String },
}

impl CacheKey {
    /// Stable filename stem for build/inventory/extract artifacts.
    #[instrument(skip(self))]
    pub fn stem(&self) -> String {
        match self {
            Self::Member(name) => format!("member-{name}"),
            Self::ImplDep(name) => format!("impl-dep-{name}"),
            Self::ShadowDep { shadow, target } => format!("shadow-dep-{shadow}-{target}"),
        }
    }

    #[instrument(skip(name))]
    pub fn member(name: impl Into<String>) -> Self {
        Self::Member(name.into())
    }

    #[instrument(skip(name))]
    pub fn impl_dep(name: impl Into<String>) -> Self {
        Self::ImplDep(name.into())
    }

    #[instrument(skip(shadow, target))]
    pub fn shadow_dep(shadow: impl Into<String>, target: impl Into<String>) -> Self {
        Self::ShadowDep {
            shadow: shadow.into(),
            target: target.into(),
        }
    }

    /// Parse a cache stem back into a [`CacheKey`].
    #[instrument(fields(stem))]
    pub fn from_stem(stem: &str) -> Self {
        if let Some(name) = stem.strip_prefix("member-") {
            return Self::member(name);
        }
        if let Some(name) = stem.strip_prefix("impl-dep-") {
            return Self::impl_dep(name);
        }
        if stem.starts_with("shadow-dep-") {
            for target in crate::pipeline::config::TRACKED_TARGETS {
                let expected = format!("shadow-dep-{}-{}", target.shadow, target.upstream);
                if stem == expected {
                    return Self::shadow_dep(target.shadow, target.upstream);
                }
            }
        }
        Self::member(stem)
    }
}

/// Paths for intermediate pipeline artifacts under `verif/cache/`.
#[derive(Debug, Clone)]
pub struct CacheLayout {
    root: PathBuf,
}

impl CacheLayout {
    #[instrument(skip(root))]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    #[instrument(skip(self))]
    pub fn root(&self) -> &Path {
        &self.root
    }

    #[instrument(skip(self))]
    pub fn manifest(&self) -> PathBuf {
        self.root.join("manifest.json")
    }

    #[instrument(skip(self))]
    pub fn builds_dir(&self) -> PathBuf {
        self.root.join("builds")
    }

    #[instrument(skip(self))]
    pub fn inventories_dir(&self) -> PathBuf {
        self.root.join("inventories")
    }

    #[instrument(skip(self))]
    pub fn extracts_dir(&self) -> PathBuf {
        self.root.join("extracts")
    }

    #[instrument(skip(self))]
    pub fn assessed_dir(&self) -> PathBuf {
        self.root.join("assessed")
    }

    #[instrument(skip(self, key))]
    pub fn build_artifact(&self, key: &CacheKey) -> PathBuf {
        self.builds_dir().join(format!("{}.build.json", key.stem()))
    }

    #[instrument(skip(self, key))]
    pub fn inventory_artifact(&self, key: &CacheKey) -> PathBuf {
        self.inventories_dir()
            .join(format!("{}.inventory.json", key.stem()))
    }

    #[instrument(skip(self, key))]
    pub fn prereqs_artifact(&self, key: &CacheKey) -> PathBuf {
        self.extracts_dir()
            .join(format!("{}.prereqs.json", key.stem()))
    }

    #[instrument(skip(self, key))]
    pub fn complete_artifact(&self, key: &CacheKey) -> PathBuf {
        self.extracts_dir()
            .join(format!("{}.complete.json", key.stem()))
    }

    #[instrument(skip(self, key))]
    pub fn build_config_artifact(&self, key: &CacheKey) -> PathBuf {
        self.extracts_dir()
            .join(format!("{}.build-config.json", key.stem()))
    }

    #[instrument(skip(self, report_crate))]
    pub fn feature_probes_artifact(&self, report_crate: &str) -> PathBuf {
        self.extracts_dir()
            .join(format!("impl-dep-{report_crate}.feature-probes.json"))
    }

    #[instrument(skip(self))]
    pub fn trenchcoats_artifact(&self) -> PathBuf {
        self.extracts_dir().join("trenchcoats.json")
    }

    /// Stores the rustdoc SHA256 of the elicitation JSON used to produce the
    /// extract artifacts (trenchcoats, complete, prereqs, wrapper-coverage).
    /// Used to detect stale extracts when the elicitation rustdoc is rebuilt.
    #[instrument(skip(self))]
    pub fn extract_fingerprint_artifact(&self) -> PathBuf {
        self.extracts_dir().join("member-elicitation.extract-fingerprint.txt")
    }

    #[instrument(skip(self))]
    pub fn proof_harness_artifact(&self) -> PathBuf {
        self.extracts_dir().join("proof-harness.json")
    }

    #[instrument(skip(self))]
    pub fn wrapper_coverage_artifact(&self) -> PathBuf {
        self.extracts_dir().join("wrapper-coverage.json")
    }

    #[instrument(skip(self, report_crate))]
    pub fn impl_report_artifact(&self, report_crate: &str) -> PathBuf {
        self.assessed_dir()
            .join(format!("impl-{report_crate}.report.json"))
    }

    #[instrument(skip(self, target))]
    pub fn shadow_report_artifact(&self, target: &str) -> PathBuf {
        self.assessed_dir()
            .join(format!("shadow-{target}.report.json"))
    }

    #[instrument(skip(self))]
    pub fn impl_gaps_artifact(&self) -> PathBuf {
        self.assessed_dir().join("impl-gaps.json")
    }

    #[instrument(skip(self))]
    pub fn shadow_gaps_artifact(&self) -> PathBuf {
        self.assessed_dir().join("shadow-gaps.json")
    }

    #[instrument(skip(self))]
    pub fn trenchcoat_report_artifact(&self) -> PathBuf {
        self.assessed_dir().join("trenchcoats.report.json")
    }

    #[instrument(skip(self))]
    pub fn skipped_shadow_pairs_artifact(&self) -> PathBuf {
        self.assessed_dir().join("skipped-shadow-pairs.json")
    }

    #[instrument(skip(self))]
    pub fn rustdocs_dir(&self) -> PathBuf {
        self.root.join("rustdocs")
    }

    /// Cached rustdoc JSON for one build context (local dev cache only).
    #[instrument(skip(self, key))]
    pub fn rustdoc_artifact(&self, key: &CacheKey) -> PathBuf {
        self.rustdocs_dir().join(format!("{}.json", key.stem()))
    }

    /// Cache-relative path stored in build artifacts and manifest records.
    #[instrument(skip(self, key))]
    pub fn rustdoc_relative_path(&self, key: &CacheKey) -> PathBuf {
        PathBuf::from("rustdocs").join(format!("{}.json", key.stem()))
    }

    /// Resolve a path that may be cache-relative or absolute (legacy artifacts).
    #[instrument(skip(self, path))]
    pub fn resolve_cache_path(&self, path: &Path) -> PathBuf {
        if path.is_absolute() {
            path.to_path_buf()
        } else {
            self.root.join(path)
        }
    }

    #[instrument(skip(self, key))]
    pub fn inventory_relative_path(&self, key: &CacheKey) -> PathBuf {
        PathBuf::from("inventories").join(format!("{}.inventory.json", key.stem()))
    }

    #[instrument(skip(self))]
    pub fn digests_dir(&self) -> PathBuf {
        self.root.join("digests")
    }

    #[instrument(fields(stem))]
    pub fn inventory_digest_json(&self, cache_stem: &str) -> PathBuf {
        self.digests_dir()
            .join(format!("{cache_stem}.inventory.json"))
    }

    #[instrument(skip(self, target))]
    pub fn shadow_compare_json(&self, target: &str) -> PathBuf {
        self.digests_dir()
            .join(format!("shadow-{target}.compare.json"))
    }

    #[instrument(skip(self))]
    pub fn shadow_core_support_json(&self) -> PathBuf {
        self.digests_dir().join("shadow-core-support.json")
    }

    #[instrument(skip(self, report_crate))]
    pub fn trenchcoat_overlay_json(&self, report_crate: &str) -> PathBuf {
        self.digests_dir()
            .join(format!("impl-dep-{report_crate}.trenchcoat.json"))
    }

    #[instrument(skip(self))]
    pub fn dep_probes_dir(&self) -> PathBuf {
        self.root.join("dep-probes")
    }

    #[instrument(skip(self, member_crate, crate_name))]
    pub fn dep_probe_dir(&self, member_crate: &str, crate_name: &str) -> PathBuf {
        self.dep_probes_dir()
            .join(format!("{member_crate}-{crate_name}"))
    }

    #[instrument]
    pub fn ensure_dirs(&self) -> ElicitDocResult<()> {
        for dir in [
            &self.root,
            &self.builds_dir(),
            &self.rustdocs_dir(),
            &self.inventories_dir(),
            &self.extracts_dir(),
            &self.assessed_dir(),
            &self.digests_dir(),
            &self.dep_probes_dir(),
        ] {
            std::fs::create_dir_all(dir)?;
        }
        Ok(())
    }
}
