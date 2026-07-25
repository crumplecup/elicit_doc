//! Scan rustdoc JSON for direct trait impls (framework coverage mode).

use std::collections::HashSet;
use std::path::Path;

use tracing::instrument;

use crate::error::{ElicitDocResult, RustdocParseSource};

/// Collect canonical type paths that have `impl {trait_name} for T` in a crate's rustdoc JSON.
#[instrument(skip(json_path), fields(path = %json_path.display(), trait_name))]
pub fn collect_trait_impl_paths(
    json_path: &Path,
    trait_name: &str,
) -> ElicitDocResult<HashSet<String>> {
    let content = std::fs::read_to_string(json_path)?;
    let krate = RustdocParseSource::parse_crate_json(&content)?;
    let mut paths = HashSet::new();

    for item in krate.index.values() {
        let rustdoc_types::ItemEnum::Impl(impl_item) = &item.inner else {
            continue;
        };
        let Some(trait_) = &impl_item.trait_ else {
            continue;
        };
        if trait_.path.split("::").last() != Some(trait_name) {
            continue;
        }

        if let Some(path) = impl_type_path(&krate, &impl_item.for_) {
            paths.insert(path);
        }
    }

    tracing::debug!(
        trait_name,
        impl_count = paths.len(),
        "collected framework trait impl paths"
    );
    Ok(paths)
}

/// Canonical or bare path for the type in a trait impl block.
fn impl_type_path(
    krate: &rustdoc_types::Crate,
    ty: &rustdoc_types::Type,
) -> Option<String> {
    match ty {
        rustdoc_types::Type::ResolvedPath(rp) => {
            let summary = krate.paths.get(&rp.id)?;
            Some(summary.path.join("::"))
        }
        rustdoc_types::Type::Primitive(name) => Some(name.clone()),
        _ => None,
    }
}

/// Whether `type_path` from a std inventory row has a matching trait impl path.
#[instrument(skip(impl_paths))]
pub fn type_has_trait_impl(impl_paths: &HashSet<String>, type_path: &str) -> bool {
    if impl_paths.contains(type_path) {
        return true;
    }
    let Some(bare) = type_path.rsplit("::").next() else {
        return false;
    };
    if impl_paths.contains(bare) {
        return true;
    }
    impl_paths.iter().any(|impl_path| {
        impl_path == bare
            || impl_path.ends_with(&format!("::{bare}"))
            || type_path.ends_with(&format!("::{impl_path}"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_has_trait_impl_matches_bare_and_qualified_paths() {
        let impls: HashSet<String> = ["i32", "std::collections::HashMap"]
            .into_iter()
            .map(str::to_string)
            .collect();
        assert!(type_has_trait_impl(&impls, "i32"));
        assert!(type_has_trait_impl(&impls, "std::primitive::i32"));
        assert!(type_has_trait_impl(&impls, "std::collections::HashMap"));
        assert!(!type_has_trait_impl(&impls, "std::vec::Vec"));
    }
}
