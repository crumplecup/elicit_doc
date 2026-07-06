//! Shared miette reporting for integration tests.
//!
//! Library code keeps `ElicitDocResult`; tests convert at the boundary with
//! [`library`] or `?` on a `miette::Result` test signature.

use elicit_doc::ElicitDocError;
use miette::Diagnostic;

/// Install the fancy miette hook once per test process.
pub fn init() {
    let _ = miette::set_hook(Box::new(|_| {
        Box::new(
            miette::MietteHandlerOpts::new()
                .terminal_links(true)
                .unicode(true)
                .build(),
        )
    }));
}

fn ensure_init() {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(init);
}

/// Convert a library result into a miette result for test functions.
pub fn library<T>(result: elicit_doc::ElicitDocResult<T>) -> miette::Result<T> {
    ensure_init();
    result.map_err(|err| miette::Report::new(TestError(err)))
}

#[derive(Debug)]
struct TestError(ElicitDocError);

impl std::fmt::Display for TestError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(formatter)
    }
}

impl std::error::Error for TestError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

impl Diagnostic for TestError {
    fn code<'a>(&'a self) -> Option<Box<dyn std::fmt::Display + 'a>> {
        Some(Box::new(format!(
            "elicit_doc::{}",
            error_kind_code(&self.0.kind)
        )))
    }
}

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
