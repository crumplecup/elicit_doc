//! CLI commands for `elicit_doc`.

use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand};
use tracing::instrument;

use crate::error::{ElicitDocError, ElicitDocResult};
use crate::logging::init_file_logging;
use crate::pipeline::{
    PipelineContext, PipelineUi, ReportKind, StageOptions, run_all, stage_assess, stage_build,
    stage_extract, stage_inventory, stage_report, summarize_from_cache,
};
use crate::quality::{
    ModularityThresholds, default_tracing_checklist_path, resolve_elicitation_workspace,
    resolve_quality_output_dir, run_quality_all, run_quality_allows, run_quality_antipatterns,
    run_quality_derives, run_quality_error_sites, run_quality_modularity, run_quality_panics,
    run_quality_tracing, run_quality_tracing_apply,
};

/// Determine elicit_doc's own repo root via `cargo metadata`.
#[instrument]
fn own_root() -> ElicitDocResult<PathBuf> {
    let meta = cargo_metadata::MetadataCommand::new().exec()?;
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
    /// Reads `ELICITATION_WORKSPACE` (typically from `.env` in this repo). Required
    /// unless that variable is already set in the environment.
    #[arg(long, env = "ELICITATION_WORKSPACE", global = true)]
    workspace: Option<PathBuf>,

    /// Output directory for CSV reports (default: verif/coverage/ inside elicit_doc).
    #[arg(long, global = true)]
    output_dir: Option<PathBuf>,

    /// Directory for inspectable intermediate pipeline artifacts.
    ///
    /// Defaults to `verif/cache/` inside elicit_doc (local-only, not checked in).
    #[arg(long, global = true)]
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
    /// Quality heuristics (no rustdoc required).
    ///
    /// Scans `elicit_doc` plus workspace members under `--workspace` / `ELICITATION_WORKSPACE`.
    /// Use `--crate-name` to restrict to one crate.
    Quality {
        #[command(subcommand)]
        command: QualityCommands,
    },
}

/// Shared options for all `quality` subcommands.
#[derive(clap::Args, Clone, Debug)]
struct QualityScanArgs {
    /// Run only for a specific crate name.
    #[arg(long)]
    crate_name: Option<String>,

    /// Output directory for quality reports (default: verif/quality/).
    #[arg(long)]
    output_dir: Option<PathBuf>,
}

#[derive(Subcommand)]
enum QualityCommands {
    /// Scan crate sources for missing `#[instrument]` attributes.
    Tracing {
        #[command(flatten)]
        scan: QualityScanArgs,

        /// Patch source files from checklist open items instead of regenerating reports.
        #[arg(long)]
        apply: bool,

        /// Checklist path (default: `{output_dir}/tracing-instrument.checklist.md`).
        #[arg(long)]
        checklist: Option<PathBuf>,

        /// Print changes without writing source files.
        #[arg(long)]
        dry_run: bool,
    },
    /// Scan crate sources for manual builders, getters, setters, and `new()`.
    Derives {
        #[command(flatten)]
        scan: QualityScanArgs,
    },
    /// Scan crate sources for panic, unreachable, expect, and compile_error sites.
    Panics {
        #[command(flatten)]
        scan: QualityScanArgs,
    },
    /// Scan crate sources for antipattern probes (`Box<dyn Error>`, `&'static` struct fields, …).
    Antipatterns {
        #[command(flatten)]
        scan: QualityScanArgs,
    },
    /// Scan crate sources and tests for `#[allow(...)]` attributes.
    Allows {
        #[command(flatten)]
        scan: QualityScanArgs,
    },
    /// Inventory error-producing control-flow sites (intermediate artifact).
    ErrorSites {
        #[command(flatten)]
        scan: QualityScanArgs,
    },
    /// Rank oversized source files and functions by line count.
    Modularity {
        #[command(flatten)]
        scan: ModularityScanArgs,
    },
    /// Run every quality scanner and write `quality-report.md`.
    All {
        #[command(flatten)]
        scan: ModularityScanArgs,
    },
}

/// Threshold and output options for modularity scans.
#[derive(clap::Args, Clone, Debug)]
struct ModularityScanArgs {
    #[command(flatten)]
    base: QualityScanArgs,

    /// Minimum lines for a file to appear on the action checklist.
    #[arg(long, default_value_t = 1000)]
    file_checklist_min_lines: u32,

    /// Minimum lines for a function to appear on the action checklist.
    #[arg(long, default_value_t = 300)]
    function_checklist_min_lines: u32,

    /// Minimum lines for a file row in the CSV inventory.
    #[arg(long, default_value_t = 500)]
    file_inventory_min_lines: u32,

    /// Minimum lines for a function row in the CSV inventory.
    #[arg(long, default_value_t = 150)]
    function_inventory_min_lines: u32,
}

impl ModularityScanArgs {
    #[instrument(skip(self))]
    fn thresholds(&self) -> ModularityThresholds {
        ModularityThresholds {
            file_inventory_min_lines: self.file_inventory_min_lines,
            function_inventory_min_lines: self.function_inventory_min_lines,
            file_checklist_min_lines: self.file_checklist_min_lines,
            function_checklist_min_lines: self.function_checklist_min_lines,
        }
    }
}

#[derive(Clone, clap::ValueEnum, Debug)]
enum ReportKindArg {
    Impls,
    Shadows,
}

impl From<ReportKindArg> for ReportKind {
    #[instrument(skip(value))]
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

#[instrument(skip(cli))]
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
    let elicitation_workspace = resolve_elicitation_workspace(cli.workspace.clone())?;
    Ok(ResolvedPaths {
        elicitation_workspace,
        output_dir,
        cache_dir,
        snapshots_dir,
    })
}

#[instrument(skip(only, crate_name), fields(force))]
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

#[instrument(skip(scan, own_root, cache_dir))]
fn resolve_quality_scan_paths(
    scan: &QualityScanArgs,
    own_root: &Path,
    cache_dir: &Path,
) -> (PathBuf, PathBuf) {
    let output_dir = scan
        .output_dir
        .clone()
        .unwrap_or_else(|| resolve_quality_output_dir(own_root));
    (output_dir, cache_dir.to_path_buf())
}

type QualityRunner = fn(&Path, &Path, &Path, &Path, Option<&str>) -> ElicitDocResult<()>;

#[instrument(skip(scan, own_root, elicitation_workspace, cache_dir, ui, run))]
fn run_quality_scan(
    stage: &str,
    scan: &QualityScanArgs,
    own_root: &Path,
    elicitation_workspace: &Path,
    cache_dir: &Path,
    ui: &PipelineUi,
    run: QualityRunner,
) -> ElicitDocResult<()> {
    ui.begin_stage(stage);
    let (output_dir, cache_dir) = resolve_quality_scan_paths(scan, own_root, cache_dir);
    run(
        own_root,
        elicitation_workspace,
        &output_dir,
        &cache_dir,
        scan.crate_name.as_deref(),
    )
}

/// Entry point called from `main.rs`.
#[instrument]
pub fn run() -> ElicitDocResult<()> {
    load_dotenv()?;
    let cli = Cli::parse();
    let paths = resolve_paths(&cli)?;
    let log_path = cli
        .log_file
        .clone()
        .unwrap_or_else(|| paths.cache_dir.join("elicit_doc.log"));
    let log_guard = init_file_logging(&log_path)?;
    let elicitation_workspace = paths.elicitation_workspace.clone();
    let cache_dir = paths.cache_dir.clone();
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
        Commands::Quality { command } => {
            let own = own_root()?;
            match command {
                QualityCommands::Tracing {
                    scan,
                    apply,
                    checklist,
                    dry_run,
                } => {
                    if *apply {
                        ui.begin_stage("Quality tracing apply");
                        let checklist_path = checklist.as_ref().cloned().unwrap_or_else(|| {
                            scan.output_dir.as_ref().map_or_else(
                                || default_tracing_checklist_path(&own),
                                |output| output.join("tracing-instrument.checklist.md"),
                            )
                        });
                        run_quality_tracing_apply(
                            &own,
                            &elicitation_workspace,
                            &checklist_path,
                            scan.crate_name.as_deref(),
                            *dry_run,
                        )
                        .map(|_| ())
                    } else {
                        run_quality_scan(
                            "Quality tracing",
                            scan,
                            &own,
                            &elicitation_workspace,
                            &cache_dir,
                            &ui,
                            |own_root, workspace, output, cache, crate_name| {
                                run_quality_tracing(own_root, workspace, output, cache, crate_name)
                                    .map(|_| ())
                            },
                        )
                    }
                }
                QualityCommands::Derives { scan } => run_quality_scan(
                    "Quality derives",
                    scan,
                    &own,
                    &elicitation_workspace,
                    &cache_dir,
                    &ui,
                    |own_root, workspace, output, cache, crate_name| {
                        run_quality_derives(own_root, workspace, output, cache, crate_name).map(|_| ())
                    },
                ),
                QualityCommands::Panics { scan } => run_quality_scan(
                    "Quality panics",
                    scan,
                    &own,
                    &elicitation_workspace,
                    &cache_dir,
                    &ui,
                    |own_root, workspace, output, cache, crate_name| {
                        run_quality_panics(own_root, workspace, output, cache, crate_name).map(|_| ())
                    },
                ),
                QualityCommands::Antipatterns { scan } => run_quality_scan(
                    "Quality antipatterns",
                    scan,
                    &own,
                    &elicitation_workspace,
                    &cache_dir,
                    &ui,
                    |own_root, workspace, output, cache, crate_name| {
                        run_quality_antipatterns(own_root, workspace, output, cache, crate_name)
                            .map(|_| ())
                    },
                ),
                QualityCommands::Allows { scan } => run_quality_scan(
                    "Quality allows",
                    scan,
                    &own,
                    &elicitation_workspace,
                    &cache_dir,
                    &ui,
                    |own_root, workspace, output, cache, crate_name| {
                        run_quality_allows(own_root, workspace, output, cache, crate_name).map(|_| ())
                    },
                ),
                QualityCommands::ErrorSites { scan } => run_quality_scan(
                    "Quality error sites",
                    scan,
                    &own,
                    &elicitation_workspace,
                    &cache_dir,
                    &ui,
                    |own_root, workspace, output, cache, crate_name| {
                        run_quality_error_sites(own_root, workspace, output, cache, crate_name)
                            .map(|_| ())
                    },
                ),
                QualityCommands::Modularity { scan } => {
                    ui.begin_stage("Quality modularity");
                    let (output_dir, cache_dir) =
                        resolve_quality_scan_paths(&scan.base, &own, &cache_dir);
                    run_quality_modularity(
                        &own,
                        &elicitation_workspace,
                        &output_dir,
                        &cache_dir,
                        scan.base.crate_name.as_deref(),
                        scan.thresholds(),
                    )
                    .map(|_| ())
                }
                QualityCommands::All { scan } => {
                    ui.begin_stage("Quality all");
                    let (output_dir, cache_dir) =
                        resolve_quality_scan_paths(&scan.base, &own, &cache_dir);
                    run_quality_all(
                        &own,
                        &elicitation_workspace,
                        &output_dir,
                        &cache_dir,
                        scan.base.crate_name.as_deref(),
                        scan.thresholds(),
                    )
                }
            }
        }
    };

    if let Err(error) = &result {
        tracing::error!(error = %error, "command failed");
    }

    result
}

/// Load `.env` from the current working directory when present.
#[instrument]
fn load_dotenv() -> ElicitDocResult<()> {
    match dotenvy::dotenv() {
        Ok(_) | Err(dotenvy::Error::Io(_)) => Ok(()),
        Err(err) => Err(ElicitDocError::invariant(format!("failed to load .env: {err}"))),
    }
}
