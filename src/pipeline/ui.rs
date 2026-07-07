//! Terminal progress and status output via indicatif.

use std::path::Path;
use std::time::Duration;
use tracing::instrument;

use indicatif::{MultiProgress, ProgressBar, ProgressDrawTarget, ProgressStyle};

/// User-facing pipeline progress (TTY). Tracing goes to the log file instead.
#[derive(Debug)]
pub struct PipelineUi {
    mp: MultiProgress,
}

impl Default for PipelineUi {
    #[instrument]
    fn default() -> Self {
        Self::new()
    }
}

impl PipelineUi {
    /// Visible progress for interactive CLI runs.
    #[instrument]
    pub fn new() -> Self {
        Self {
            mp: MultiProgress::new(),
        }
    }

    /// Silent progress for tests (no TTY output).
    #[instrument]
    pub fn hidden() -> Self {
        Self {
            mp: MultiProgress::with_draw_target(ProgressDrawTarget::hidden()),
        }
    }

    /// Announce a full pipeline run and where diagnostics are logged.
    #[instrument(skip(self, log_path))]
    pub fn begin_run(&self, log_path: &Path) {
        self.println(format!("elicit_doc — diagnostics: {}", log_path.display()));
    }

    /// Stage banner (Build, Inventory, Report, …).
    #[instrument(skip(self))]
    pub fn begin_stage(&self, stage: &str) {
        self.println(format!("── {stage} ──"));
    }

    /// Target within a stage (`impl build 3/35: chrono`).
    #[instrument(skip(self, phase, index, total, name))]
    pub fn begin_target(&self, phase: &str, index: usize, total: usize, name: &str) {
        if total == 0 {
            return;
        }
        self.println(format!("{phase} {index}/{total}: {name}"));
    }

    /// Cache hit for a build or inventory artifact.
    #[instrument(skip(self, artifact, doc_hash))]
    pub fn cache_hit(&self, artifact: &Path, doc_hash: &str) {
        self.println(format!(
            "  cache hit {}  (doc {})",
            artifact.display(),
            doc_hash
        ));
    }

    /// Cached a new build or intermediate artifact.
    #[instrument(skip(self, message))]
    pub fn cached(&self, message: impl AsRef<str>) {
        self.println(format!("  ✓ {}", message.as_ref()));
    }

    /// Wrote a report or summary artifact.
    #[instrument(skip(self, path))]
    pub fn wrote(&self, path: &Path, detail: Option<&str>) {
        match detail {
            Some(detail) => self.println(format!("  wrote {}  ({detail})", path.display())),
            None => self.println(format!("  wrote {}", path.display())),
        }
    }

    /// Recoverable skip (shadow build failed, etc.).
    #[instrument(skip(self, message))]
    pub fn skipped(&self, message: impl AsRef<str>) {
        self.println(format!("  skipped: {}", message.as_ref()));
    }

    /// Start a spinner for a long-running operation.
    #[instrument(skip(self, message))]
    pub fn spinner(&self, message: impl Into<String>) -> ProgressBar {
        let pb = self.mp.add(ProgressBar::new_spinner());
        let style = ProgressStyle::with_template("{spinner:.cyan.bold} {msg}")
            .map(|style| style.tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"]))
            .unwrap_or_else(|_| ProgressStyle::default_spinner());
        pb.set_style(style);
        pb.enable_steady_tick(Duration::from_millis(80));
        pb.set_message(message.into());
        pb
    }

    #[instrument(skip(self))]
    fn println(&self, line: String) {
        let _ = self.mp.println(line);
    }
}
