//! File-backed tracing for pipeline diagnostics.

use std::path::{Path, PathBuf};

use file_rotate::{
    compression::Compression,
    suffix::AppendCount,
    ContentLimit, FileRotate,
};
use tracing_subscriber::{EnvFilter, fmt, prelude::*};
use tracing::instrument;

use crate::error::ElicitDocResult;

/// Rotate the active log when it exceeds this size.
const MAX_LOG_BYTES: usize = 10 * 1024 * 1024;

/// Retain this many rotated files (`elicit_doc.log.1`, …) in addition to the active file.
const MAX_LOG_FILES: usize = 5;

/// Default filter when `RUST_LOG` is unset (`info`; use `RUST_LOG=debug` to troubleshoot).
const DEFAULT_LOG_FILTER: &str = "info";

/// Keeps the non-blocking tracing writer alive for the process lifetime.
pub struct LogGuard {
    _guard: tracing_appender::non_blocking::WorkerGuard,
    path: PathBuf,
}

impl LogGuard {
    /// Path of the log file receiving tracing output.
    #[instrument(skip(self))]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// Initialize tracing to append to `log_path` only (not stderr).
///
/// Log files rotate when they exceed [`MAX_LOG_BYTES`], keeping [`MAX_LOG_FILES`]
/// previous files. Respects `RUST_LOG` for filtering; defaults to `info` when
/// unset — set `RUST_LOG=debug` (or `trace`) when debugging.
#[instrument(skip(log_path), fields(path = %log_path.display()))]
pub fn init_file_logging(log_path: &Path) -> ElicitDocResult<LogGuard> {
    if let Some(parent) = log_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let rotator = FileRotate::new(
        log_path.to_path_buf(),
        AppendCount::new(MAX_LOG_FILES),
        ContentLimit::Bytes(MAX_LOG_BYTES),
        Compression::None,
        None,
    );
    let (writer, guard) = tracing_appender::non_blocking(rotator);

    let env_filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(DEFAULT_LOG_FILTER));

    tracing_subscriber::registry()
        .with(env_filter)
        .with(
            fmt::layer()
                .with_writer(writer)
                .with_ansi(false)
                .with_target(true),
        )
        .init();

    tracing::info!(
        path = %log_path.display(),
        max_bytes = MAX_LOG_BYTES,
        max_files = MAX_LOG_FILES,
        default_filter = DEFAULT_LOG_FILTER,
        "elicit_doc logging initialized"
    );

    Ok(LogGuard {
        _guard: guard,
        path: log_path.to_path_buf(),
    })
}
