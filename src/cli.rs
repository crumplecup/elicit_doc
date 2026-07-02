//! CLI commands for `elicit_doc`.

use std::path::PathBuf;

use clap::{Parser, Subcommand};
use tracing::instrument;

use crate::error::ElicitDocResult;
use crate::logging::{init_file_logging, write_fatal_error};
use crate::pipeline::{
    PipelineContext, PipelineUi, ReportKind, StageOptions, run_all, stage_assess, stage_build,
    stage_extract, stage_inventory, stage_report, summarize_from_cache,
};

/// Determine elicit_doc's own repo root via `cargo metadata`.
fn own_root() -> ElicitDocResult<PathBuf> {
    let meta = cargo_metadata::MetadataCommand::new()
        .exec()
        .map_err(|e| crate::error::ElicitDocError::cargo_metadata(e.to_string()))?;
    Ok(meta.workspace_root.into())
}

#[derive(Parser)]
#[command(
    name = "elicit_doc",
    about = "Coverage and drift analysis for elicitation"
)]
struct Cli {
    /// Path to the elicitation workspace root.
    ///
    /// Defaults to the ELICITATION_WORKSPACE env var, then
    /// `../elicitation` relative to this repo.
    #[arg(long, env = "ELICITATION_WORKSPACE")]
    workspace: Option<PathBuf>,

    /// Output directory for CSV reports (default: verif/coverage/ inside elicit_doc).
    #[arg(long)]
    output_dir: Option<PathBuf>,

    /// Directory for inspectable intermediate pipeline artifacts.
    ///
    /// Defaults to `verif/cache/` inside elicit_doc (local-only, not checked in).
    #[arg(long)]
    cache_dir: Option<PathBuf>,

    /// Append-only log file for tracing output (default: `{cache_dir}/elicit_doc.log`).
    #[arg(long)]
    log_file: Option<PathBuf>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run all pipeline stages and write CSV reports (legacy all-in-one pass).
    Run {
        /// Restrict to a specific report type.
        #[arg(long, value_enum)]
        only: Option<ReportKindArg>,
        /// Run only for a specific third-party crate name.
        #[arg(long)]
        crate_name: Option<String>,
        /// Rebuild intermediate artifacts even when cache files exist.
        #[arg(long)]
        force: bool,
    },
    /// Stage 1: invoke `cargo rustdoc` and cache build metadata.
    Build {
        #[arg(long, value_enum)]
        only: Option<ReportKindArg>,
        #[arg(long)]
        crate_name: Option<String>,
        #[arg(long)]
        force: bool,
    },
    /// Stage 2: parse rustdoc JSON into [`Inventory`] artifacts.
    Inventory {
        #[arg(long, value_enum)]
        only: Option<ReportKindArg>,
        #[arg(long)]
        crate_name: Option<String>,
        #[arg(long)]
        force: bool,
    },
    /// Stage 3: extract trait prereqs, trenchcoats, feature probes, etc.
    Extract {
        #[arg(long, value_enum)]
        only: Option<ReportKindArg>,
        #[arg(long)]
        crate_name: Option<String>,
        #[arg(long)]
        force: bool,
    },
    /// Stage 4: assess impl/shadow coverage from cached extracts.
    Assess {
        #[arg(long, value_enum)]
        only: Option<ReportKindArg>,
        #[arg(long)]
        crate_name: Option<String>,
    },
    /// Stage 5: write CSV reports from assessed artifacts.
    Report {
        #[arg(long, value_enum)]
        only: Option<ReportKindArg>,
        #[arg(long)]
        crate_name: Option<String>,
    },
    /// Stage 6: write executive summary from assessed artifacts.
    Summarize,
}

#[derive(Clone, clap::ValueEnum)]
enum ReportKindArg {
    Impls,
    Shadows,
}

impl From<ReportKindArg> for ReportKind {
    fn from(value: ReportKindArg) -> Self {
        match value {
            ReportKindArg::Impls => ReportKind::Impls,
            ReportKindArg::Shadows => ReportKind::Shadows,
        }
    }
}

struct ResolvedPaths {
    elicitation_workspace: PathBuf,
    output_dir: PathBuf,
    cache_dir: PathBuf,
    snapshots_dir: PathBuf,
}

fn resolve_paths(cli: &Cli) -> ElicitDocResult<ResolvedPaths> {
    let own = own_root()?;
    let output_dir = cli
        .output_dir
        .clone()
        .unwrap_or_else(|| own.join("verif/coverage"));
    let cache_dir = cli
        .cache_dir
        .clone()
        .unwrap_or_else(|| own.join("verif/cache"));
    let snapshots_dir = own.join("verif/snapshots");
    let elicitation_workspace = cli.workspace.clone().unwrap_or_else(|| {
        own.join("../elicitation")
            .canonicalize()
            .unwrap_or_else(|_| own.join("../elicitation"))
    });
    Ok(ResolvedPaths {
        elicitation_workspace,
        output_dir,
        cache_dir,
        snapshots_dir,
    })
}

fn stage_options(
    only: Option<ReportKindArg>,
    crate_name: Option<String>,
    force: bool,
) -> StageOptions {
    StageOptions {
        force,
        only_crate: crate_name,
        kind: only.map(ReportKind::from),
    }
}

/// Entry point called from `main.rs`.
#[instrument]
pub fn run() -> ElicitDocResult<()> {
    let cli = Cli::parse();
    let paths = resolve_paths(&cli)?;
    let log_path = cli
        .log_file
        .clone()
        .unwrap_or_else(|| paths.cache_dir.join("elicit_doc.log"));
    let log_guard = init_file_logging(&log_path)?;
    let mut ctx = PipelineContext::new(
        paths.elicitation_workspace,
        paths.cache_dir,
        paths.snapshots_dir,
        paths.output_dir,
    )?;
    let ui = PipelineUi::new();
    ui.begin_run(log_guard.path());

    let result = match &cli.command {
        Commands::Run {
            only,
            crate_name,
            force,
        } => {
            let options = stage_options(only.clone(), crate_name.clone(), *force);
            run_all(&mut ctx, &options, &ui)
        }
        Commands::Build {
            only,
            crate_name,
            force,
        } => {
            let options = stage_options(only.clone(), crate_name.clone(), *force);
            ui.begin_stage("Build");
            stage_build(&mut ctx, &options, &ui)
        }
        Commands::Inventory {
            only,
            crate_name,
            force,
        } => {
            let options = stage_options(only.clone(), crate_name.clone(), *force);
            ui.begin_stage("Inventory");
            stage_inventory(&mut ctx, &options, &ui)
        }
        Commands::Extract {
            only,
            crate_name,
            force,
        } => {
            let options = stage_options(only.clone(), crate_name.clone(), *force);
            ui.begin_stage("Extract");
            stage_extract(&mut ctx, &options, &ui)
        }
        Commands::Assess { only, crate_name } => {
            let options = stage_options(only.clone(), crate_name.clone(), false);
            ui.begin_stage("Assess");
            stage_assess(&mut ctx, &options, &ui)
        }
        Commands::Report { only, crate_name } => {
            let options = stage_options(only.clone(), crate_name.clone(), false);
            ui.begin_stage("Report");
            stage_report(&ctx, &options, &ui)
        }
        Commands::Summarize => {
            ui.begin_stage("Summarize");
            summarize_from_cache(&ctx, &StageOptions::default(), &ui)
        }
    };

    if let Err(ref error) = result {
        write_fatal_error(error, Some(log_guard.path()));
    }

    result
}
