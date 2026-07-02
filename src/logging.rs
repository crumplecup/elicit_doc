//! File-backed tracing for pipeline diagnostics.

use std::io::Write;
use std::path::{Path, PathBuf};

use tracing_subscriber::{EnvFilter, fmt, prelude::*};

use crate::error::{ElicitDocError, ElicitDocResult};

/// Keeps the non-blocking tracing writer alive for the process lifetime.
pub struct LogGuard {
    _guard: tracing_appender::non_blocking::WorkerGuard,
    path: PathBuf,
}

impl LogGuard {
    /// Path of the log file receiving tracing output.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// Initialize tracing to append to `log_path` only (not stderr).
///
/// Respects `RUST_LOG` for filtering; defaults to `debug` when unset so the log
/// file captures enough detail for post-mortems without cluttering the TTY.
#[must_use]
pub fn init_file_logging(log_path: &Path) -> ElicitDocResult<LogGuard> {
    if let Some(parent) = log_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| ElicitDocError::io(e.to_string()))?;
    }

    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path)
        .map_err(|e| ElicitDocError::io(e.to_string()))?;
    let (writer, guard) = tracing_appender::non_blocking(file);

    let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("debug"));

    tracing_subscriber::registry()
        .with(env_filter)
        .with(
            fmt::layer()
                .with_writer(writer)
                .with_ansi(false)
                .with_target(true),
        )
        .init();

    tracing::info!(path = %log_path.display(), "elicit_doc logging initialized");

    Ok(LogGuard {
        _guard: guard,
        path: log_path.to_path_buf(),
    })
}

/// Write a fatal CLI error to stderr (tracing may not be initialized yet).
pub fn write_fatal_error(error: &impl std::fmt::Display, log_path: Option<&Path>) {
    let mut stderr = std::io::stderr();
    let _ = writeln!(stderr, "error: {error}");
    if let Some(path) = log_path {
        let _ = writeln!(stderr, "log: {}", path.display());
    }
}
