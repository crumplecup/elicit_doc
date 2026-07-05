//! Per-crate inventory digest markdown rendering.

use tracing::instrument;

use crate::digest::stats::InventorySurfaceStats;

#[instrument(skip(stats))]
pub fn render_inventory_digest_markdown(stats: &InventorySurfaceStats) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "# Inventory digest: {} {}\n\n",
        stats.crate_name, stats.crate_version
    ));
    out.push_str(&format!("- Cache key: `{}`\n", stats.cache_key));
    out.push_str(&format!("- Paradigm: **{}**\n", stats.paradigm));
    if let Some(fingerprint) = &stats.doc_fingerprint {
        out.push_str(&format!(
            "- Doc fingerprint: `{}` (rustdoc `{}…`)\n",
            fingerprint.build_inputs_hash,
            &fingerprint.rustdoc_sha256[..12.min(fingerprint.rustdoc_sha256.len())]
        ));
    }
    out.push('\n');

    match stats.paradigm {
        crate::digest::stats::SurfaceParadigm::ShadowMirror => {
            out.push_str("_Shadow mirror: wrapper items reuse upstream bare names in the shadow namespace._\n\n");
        }
        crate::digest::stats::SurfaceParadigm::ElicitationCore => {
            out.push_str("_Elicitation core: trenchcoat wrappers use distinct names; do not expect bare-name matches to foreign types._\n\n");
        }
        crate::digest::stats::SurfaceParadigm::Upstream => {
            out.push_str("_Upstream API: orphan-blocked types may need trenchcoats (distinct names in core) or shadow mirrors (same names in `elicit_*`)._\n\n");
        }
    }

    out.push_str("## Items by kind\n\n");
    out.push_str("| Kind | Count |\n|------|------:|\n");
    out.push_str(&format!("| Struct | {} |\n", stats.kinds.structs));
    out.push_str(&format!("| Enum | {} |\n", stats.kinds.enums));
    out.push_str(&format!("| TypeAlias | {} |\n", stats.kinds.type_aliases));
    out.push_str(&format!(
        "| **Types total** | **{}** |\n",
        stats.kinds.types_total()
    ));
    out.push_str(&format!("| Trait | {} |\n", stats.kinds.traits));
    out.push_str(&format!("| Function | {} |\n", stats.kinds.functions));
    out.push_str(&format!("| Macro | {} |\n", stats.kinds.macros));
    out.push_str(&format!("| Constant | {} |\n", stats.kinds.constants));
    out.push_str(&format!("| Module | {} |\n", stats.kinds.modules));
    out.push_str(&format!("| Other | {} |\n", stats.kinds.other));
    out.push_str(&format!(
        "| **Assessable total** | **{}** |\n\n",
        stats.kinds.assessable_total()
    ));

    out.push_str("## Function breakdown\n\n");
    out.push_str("| Role | Count |\n|------|------:|\n");
    out.push_str(&format!(
        "| Free functions | {} |\n",
        stats.functions.free_functions
    ));
    out.push_str(&format!(
        "| Inherent methods | {} |\n",
        stats.functions.inherent_methods
    ));
    out.push_str(&format!(
        "| Trait methods | {} |\n\n",
        stats.functions.trait_methods
    ));

    out.push_str("## Type shape\n\n");
    out.push_str("| Metric | Count |\n|--------|------:|\n");
    out.push_str(&format!("| Generic types | {} |\n", stats.generic_types));
    out.push_str(&format!(
        "| Lifetime-bound types | {} |\n",
        stats.lifetime_bound_types
    ));
    out.push_str(&format!(
        "| Unique bare names (assessable) | {} |\n",
        stats.unique_bare_names
    ));
    out.push_str(&format!(
        "| Bare-name kind collisions (within crate) | {} |\n",
        stats.bare_name_kind_collisions
    ));

    out
}
