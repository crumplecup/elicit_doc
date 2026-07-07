//! Shadow row verification fields (ElicitComplete status and trait prereqs).

use std::collections::HashMap;
use tracing::instrument;

use crate::collect::{ElicitCompleteSet, TraitPrereqs};
use crate::impl_coverage::ImplStatus;
use crate::inventory::Item;

use super::types::{ShadowRow, ShadowStatus};

#[instrument(skip(item, complete))]
pub(super) fn shadow_impl_status(item: &Item, complete: &ElicitCompleteSet) -> ImplStatus {
    if !item.kind.is_type() {
        return ImplStatus::Missing;
    }

    let path = item.path_str();
    if complete.factory.contains(&path) {
        ImplStatus::CompleteFactory
    } else if complete.concrete.contains(&path) {
        ImplStatus::Complete
    } else {
        ImplStatus::Missing
    }
}

#[instrument(skip(item, prereqs))]
pub(super) fn shadow_can_be_direct(item: &Item, prereqs: &HashMap<String, TraitPrereqs>) -> String {
    if !item.kind.is_type() {
        return String::new();
    }
    prereqs
        .get(&item.path_str())
        .map(|p| p.can_be_direct().to_string())
        .unwrap_or_else(|| "false".to_string())
}

#[instrument]
pub(super) fn shadow_missing_external_traits(
    item: &Item,
    prereqs: &HashMap<String, TraitPrereqs>,
) -> String {
    if !item.kind.is_type() {
        return String::new();
    }
    prereqs
        .get(&item.path_str())
        .map(|p| p.external_blockers_absent().join(";"))
        .unwrap_or_else(|| "Serialize(absent);Deserialize(absent);JsonSchema(absent)".to_string())
}

#[instrument]
pub(super) fn shadow_missing_our_traits(
    item: &Item,
    prereqs: &HashMap<String, TraitPrereqs>,
) -> String {
    if !item.kind.is_type() {
        return String::new();
    }
    prereqs
        .get(&item.path_str())
        .map(|p| p.missing_our_traits().join(";"))
        .unwrap_or_else(|| {
            [
                "Elicitation",
                "ElicitIntrospect",
                "ElicitSpec",
                "ElicitPromptTree",
                "ToCodeLiteral",
            ]
            .join(";")
        })
}

#[instrument(skip(row))]
pub(super) fn shadow_verification_gap(row: &ShadowRow) -> bool {
    if !matches!(row.status, ShadowStatus::Covered | ShadowStatus::Drifted)
        || !row.item_kind.is_type()
    {
        return false;
    }

    row.shadow_elicit_impl != ImplStatus::Complete.to_string()
        && row.shadow_elicit_impl != ImplStatus::CompleteFactory.to_string()
}
