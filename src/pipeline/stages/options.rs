use super::context::StageOptions;
use tracing::instrument;

#[instrument(skip(options), fields(name))]
pub fn crate_selected(options: &StageOptions, name: &str) -> bool {
    options
        .only_crate
        .as_ref()
        .is_none_or(|selected| selected == name)
}

#[doc(hidden)]
#[instrument(skip(options), fields(target, shadow))]
pub fn shadow_pair_selected(options: &StageOptions, target: &str, shadow: &str) -> bool {
    options
        .only_crate
        .as_ref()
        .is_none_or(|selected| selected == target || selected == shadow)
}

#[doc(hidden)]
#[instrument(skip(options))]
pub fn full_run(options: &StageOptions) -> bool {
    options.only_crate.is_none()
}

/// Which half of the coverage doctor to run.
#[instrument(skip(options))]
pub fn should_write_impl_gaps(options: &StageOptions) -> bool {
    full_run(options)
}

#[doc(hidden)]
#[instrument(skip(options))]
pub fn should_write_shadow_gaps(options: &StageOptions) -> bool {
    full_run(options)
}
