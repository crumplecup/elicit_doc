use tracing::instrument;

#[instrument]
pub fn covered() {}

#[tracing::instrument]
pub fn also_covered() {}
