//! Binary-only error reporting with miette.
//!
//! Not linked from `lib.rs` — keeps miette out of library API and error routing.

use std::process;
use tracing::instrument;

use elicit_doc::ElicitDocError;
use miette::{Diagnostic, Report};

/// Run the CLI and render failures with miette.
#[instrument]
pub fn run() -> Result<(), Report> {
    install_hook();
    elicit_doc::cli::run().map_err(|err| Report::from(CliError(err)))
}

/// Print a diagnostic report to stderr and exit with status 1.
#[instrument(skip(report))]
pub fn exit_on_error(report: Report) {
    eprintln!("{report:?}");
    process::exit(1);
}

#[instrument]
fn install_hook() {
    let _ = miette::set_hook(Box::new(|_| {
        Box::new(
            miette::MietteHandlerOpts::new()
                .terminal_links(true)
                .unicode(true)
                .build(),
        )
    }));
}

/// Local wrapper so `Diagnostic` can be implemented without touching library types.
#[derive(Debug)]
struct CliError(ElicitDocError);

impl std::fmt::Display for CliError {
    #[instrument(skip(self, formatter))]
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(formatter)
    }
}

impl std::error::Error for CliError {
    #[instrument(skip(self))]
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

impl Diagnostic for CliError {
    #[instrument]
    fn code<'a>(&'a self) -> Option<Box<dyn std::fmt::Display + 'a>> {
        Some(Box::new(format!(
            "elicit_doc::{}",
            error_kind_code(&self.0.kind)
        )))
    }

    #[instrument]
    fn help<'a>(&'a self) -> Option<Box<dyn std::fmt::Display + 'a>> {
        Some(Box::new(
            "See the log file in the project store cache (or pass `--log-file`) for tracing detail.",
        ))
    }
}

#[instrument(skip(kind))]
fn error_kind_code(kind: &elicit_doc::ElicitDocErrorKind) -> &'static str {
    use elicit_doc::ElicitDocErrorKind::{
        Artifact, ArtifactMissing, CargoInvocation, CargoMetadata, Csv, Fmt, Invariant, Io,
        RustdocOutputMissing, RustdocParse, Serde, SynParse,
    };
    match kind {
        CargoInvocation { .. } => "CargoInvocation",
        RustdocOutputMissing { .. } => "RustdocOutputMissing",
        RustdocParse { .. } => "RustdocParse",
        CargoMetadata(_) => "CargoMetadata",
        Io { .. } => "Io",
        Fmt { .. } => "Fmt",
        Csv { .. } => "Csv",
        Serde { .. } => "Serde",
        SynParse { .. } => "SynParse",
        Invariant { .. } => "Invariant",
        ArtifactMissing { .. } => "ArtifactMissing",
        Artifact(_) => "Artifact",
    }
}
