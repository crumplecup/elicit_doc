//! CLI commands for `elicit_doc`.

use std::path::PathBuf;

use clap::{Parser, Subcommand};
use tracing::instrument;

use crate::error::{ElicitDocError, ElicitDocResult};
use crate::logging::init_file_logging;
use crate::pipeline::{
    PipelineContext, PipelineUi, ReportKind, StageOptions, run_all, stage_assess, stage_build,
    stage_extract, stage_inventory, stage_report, summarize_from_cache,
};
use crate::project::{
    ProjectContext, ProjectOptions, clean_all_stores, clean_project_store,
    list_actionable_reports, list_store_files, resolve_project, view_store_file,
};
use crate::quality::{
    ModularityThresholds, run_quality_all, run_quality_allows, run_quality_antipatterns,
    run_quality_derives, run_quality_error_sites, run_quality_modularity, run_quality_panics,
    run_quality_tracing, run_quality_tracing_apply,
};

#[derive(Parser)]
#[command(
    name = "elicit_doc",
    about = "Coverage and drift analysis for elicitation workspaces"
)]
struct Cli {
    /// Cargo workspace root to analyze (default: workspace containing cwd).
    #[arg(long, env = "ELICIT_DOC_PROJECT", global = true)]
    project: Option<PathBuf>,

    /// Parent directory for project artifact stores (default: `~/.elicit_doc`).
    #[arg(long, env = "ELICIT_DOC_HOME", global = true)]
    store_home: Option<PathBuf>,

    /// Store folder name override (default: derived from project directory name).
    #[arg(long, env = "ELICIT_DOC_SLUG", global = true)]
    slug: Option<String>,

    /// Output directory for coverage CSV reports (default: `{store}/coverage`).
    #[arg(long, global = true)]
    output_dir: Option<PathBuf>,

    /// Directory for inspectable intermediate pipeline artifacts (default: `{store}/cache`).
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
        #[arg(long, value_enum)]
        only: Option<ReportKindArg>,
        #[arg(long)]
        crate_name: Option<String>,
        #[arg(long)]
        force: bool,
        /// Include `#![feature]` / nightly-only std types in framework std coverage.
        #[arg(long)]
        include_nightly: bool,
    },
    /// Stage 1: invoke `cargo rustdoc` and cache build metadata.
    Build {
        #[arg(long, value_enum)]
        only: Option<ReportKindArg>,
        #[arg(long)]
        crate_name: Option<String>,
        #[arg(long)]
        force: bool,
        /// Include `#![feature]` / nightly-only std types in framework std coverage.
        #[arg(long)]
        include_nightly: bool,
    },
    /// Stage 2: parse rustdoc JSON into [`Inventory`] artifacts.
    Inventory {
        #[arg(long, value_enum)]
        only: Option<ReportKindArg>,
        #[arg(long)]
        crate_name: Option<String>,
        #[arg(long)]
        force: bool,
        /// Include `#![feature]` / nightly-only std types in framework std coverage.
        #[arg(long)]
        include_nightly: bool,
    },
    /// Stage 3: extract trait prereqs, trenchcoats, feature probes, etc.
    Extract {
        #[arg(long, value_enum)]
        only: Option<ReportKindArg>,
        #[arg(long)]
        crate_name: Option<String>,
        #[arg(long)]
        force: bool,
        /// Include `#![feature]` / nightly-only std types in framework std coverage.
        #[arg(long)]
        include_nightly: bool,
    },
    /// Stage 4: assess impl/shadow coverage from cached extracts.
    Assess {
        #[arg(long, value_enum)]
        only: Option<ReportKindArg>,
        #[arg(long)]
        crate_name: Option<String>,
        /// Include `#![feature]` / nightly-only std types in framework std coverage.
        #[arg(long)]
        include_nightly: bool,
    },
    /// Stage 5: write CSV reports from assessed artifacts.
    Report {
        #[arg(long, value_enum)]
        only: Option<ReportKindArg>,
        #[arg(long)]
        crate_name: Option<String>,
        /// Include `#![feature]` / nightly-only std types in framework std coverage.
        #[arg(long)]
        include_nightly: bool,
    },
    /// Stage 6: write executive summary from assessed artifacts.
    Summarize {
        /// Include `#![feature]` / nightly-only std types in framework std coverage.
        #[arg(long)]
        include_nightly: bool,
    },
    /// Quality heuristics (no rustdoc required).
    ///
    /// Scans every workspace member in the current project. Use `--crate-name` to
    /// restrict to one crate.
    Quality {
        #[command(subcommand)]
        command: QualityCommands,
    },
    /// Print a file from the project artifact store to stdout.
    View {
        /// Path relative to the project store root (for example `quality/summary.md`).
        path: PathBuf,
    },
    /// List files under the project artifact store (includes cache and intermediate JSON).
    Ls {
        /// Optional prefix relative to the project store root.
        prefix: Option<PathBuf>,
    },
    /// List actionable reports: checklists and summaries under coverage/ and quality/.
    Reports {
        /// Optional prefix relative to the project store root (for example `quality/`).
        prefix: Option<PathBuf>,
    },
    /// Remove local artifact store contents.
    Clean {
        /// Remove only the cache subdirectory, keeping generated reports.
        #[arg(long)]
        cache: bool,
        /// Remove every project store under the global cache home.
        #[arg(long)]
        all: bool,
    },
}

/// Shared options for all `quality` subcommands.
#[derive(clap::Args, Clone, Debug)]
struct QualityScanArgs {
    /// Run only for a specific crate name.
    #[arg(long)]
    crate_name: Option<String>,

    /// Output directory for quality reports (default: `{store}/quality`).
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

        /// Checklist path (default: `{store}/quality/tracing-instrument.checklist.md`).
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

    #[arg(long, default_value_t = 1000)]
    file_checklist_min_lines: u32,

    #[arg(long, default_value_t = 300)]
    function_checklist_min_lines: u32,

    #[arg(long, default_value_t = 500)]
    file_inventory_min_lines: u32,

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

#[instrument(skip(cli))]
fn project_options(cli: &Cli, quality_dir: Option<PathBuf>) -> ProjectOptions {
    ProjectOptions {
        project: cli.project.clone(),
        store_home: cli.store_home.clone(),
        slug: cli.slug.clone(),
        coverage_dir: cli.output_dir.clone(),
        quality_dir,
        cache_dir: cli.cache_dir.clone(),
        snapshots_dir: None,
    }
}

#[instrument(skip(command))]
fn quality_output_dir(command: &Commands) -> Option<PathBuf> {
    let Commands::Quality { command } = command else {
        return None;
    };
    match command {
        QualityCommands::Tracing { scan, .. }
        | QualityCommands::Derives { scan }
        | QualityCommands::Panics { scan }
        | QualityCommands::Antipatterns { scan }
        | QualityCommands::Allows { scan }
        | QualityCommands::ErrorSites { scan } => scan.output_dir.clone(),
        QualityCommands::Modularity { scan } | QualityCommands::All { scan } => {
            scan.base.output_dir.clone()
        }
    }
}

#[instrument(skip(only, crate_name), fields(force, include_nightly))]
fn stage_options(
    only: Option<ReportKindArg>,
    crate_name: Option<String>,
    force: bool,
    include_nightly: bool,
) -> StageOptions {
    StageOptions {
        force,
        only_crate: crate_name,
        kind: only.map(ReportKind::from),
        include_nightly,
    }
}

#[instrument(skip(project, ui, run))]
fn run_quality_scan(
    stage: &str,
    project: &ProjectContext,
    only_crate: Option<&str>,
    ui: &PipelineUi,
    run: fn(&ProjectContext, Option<&str>) -> ElicitDocResult<()>,
) -> ElicitDocResult<()> {
    ui.begin_stage(stage);
    run(project, only_crate)
}

#[instrument(skip(project))]
fn pipeline_context(project: &ProjectContext) -> ElicitDocResult<PipelineContext> {
    project.ensure_dirs()?;
    PipelineContext::new(
        project.root().to_path_buf(),
        project.cache_dir().to_path_buf(),
        project.snapshots_dir().to_path_buf(),
        project.coverage_dir().to_path_buf(),
    )
}

/// Entry point called from `main.rs`.
#[instrument]
pub fn run() -> ElicitDocResult<()> {
    load_dotenv()?;
    let cli = Cli::parse();

    if matches!(cli.command, Commands::Clean { all: true, .. }) {
        return clean_all_stores(cli.store_home.clone());
    }

    let quality_dir = quality_output_dir(&cli.command);
    let project = resolve_project(&project_options(&cli, quality_dir))?;
    let log_path = cli
        .log_file
        .clone()
        .unwrap_or_else(|| project.log_path());
    let log_guard = init_file_logging(&log_path)?;
    let ui = PipelineUi::new();
    ui.begin_run(log_guard.path());

    tracing::info!(
        project = %project.root().display(),
        store = %project.store().display(),
        slug = %project.slug(),
        "resolved project context"
    );

    let result = match &cli.command {
        Commands::Run {
            only,
            crate_name,
            force,
            include_nightly,
        } => {
            let options = stage_options(
                only.clone(),
                crate_name.clone(),
                *force,
                *include_nightly,
            );
            let mut ctx = pipeline_context(&project)?;
            run_all(&mut ctx, &options, &ui)
        }
        Commands::Build {
            only,
            crate_name,
            force,
            include_nightly,
        } => {
            let options = stage_options(
                only.clone(),
                crate_name.clone(),
                *force,
                *include_nightly,
            );
            let mut ctx = pipeline_context(&project)?;
            ui.begin_stage("Build");
            stage_build(&mut ctx, &options, &ui)
        }
        Commands::Inventory {
            only,
            crate_name,
            force,
            include_nightly,
        } => {
            let options = stage_options(
                only.clone(),
                crate_name.clone(),
                *force,
                *include_nightly,
            );
            let mut ctx = pipeline_context(&project)?;
            ui.begin_stage("Inventory");
            stage_inventory(&mut ctx, &options, &ui)
        }
        Commands::Extract {
            only,
            crate_name,
            force,
            include_nightly,
        } => {
            let options = stage_options(
                only.clone(),
                crate_name.clone(),
                *force,
                *include_nightly,
            );
            let mut ctx = pipeline_context(&project)?;
            ui.begin_stage("Extract");
            stage_extract(&mut ctx, &options, &ui)
        }
        Commands::Assess {
            only,
            crate_name,
            include_nightly,
        } => {
            let options = stage_options(only.clone(), crate_name.clone(), false, *include_nightly);
            let mut ctx = pipeline_context(&project)?;
            ui.begin_stage("Assess");
            stage_assess(&mut ctx, &options, &ui)
        }
        Commands::Report {
            only,
            crate_name,
            include_nightly,
        } => {
            let options = stage_options(only.clone(), crate_name.clone(), false, *include_nightly);
            let ctx = pipeline_context(&project)?;
            ui.begin_stage("Report");
            stage_report(&ctx, &options, &ui)
        }
        Commands::Summarize { include_nightly } => {
            let ctx = pipeline_context(&project)?;
            ui.begin_stage("Summarize");
            summarize_from_cache(
                &ctx,
                &StageOptions {
                    include_nightly: *include_nightly,
                    ..StageOptions::default()
                },
                &ui,
            )
        }
        Commands::Quality { command } => match command {
            QualityCommands::Tracing {
                scan,
                apply,
                checklist,
                dry_run,
            } => {
                if *apply {
                    ui.begin_stage("Quality tracing apply");
                    let checklist_path = checklist
                        .clone()
                        .unwrap_or_else(|| project.tracing_checklist_path());
                    run_quality_tracing_apply(
                        &project,
                        &checklist_path,
                        scan.crate_name.as_deref(),
                        *dry_run,
                    )
                    .map(|_| ())
                } else {
                    run_quality_scan(
                        "Quality tracing",
                        &project,
                        scan.crate_name.as_deref(),
                        &ui,
                        |project, only_crate| {
                            run_quality_tracing(project, only_crate).map(|_| ())
                        },
                    )
                }
            }
            QualityCommands::Derives { scan } => run_quality_scan(
                "Quality derives",
                &project,
                scan.crate_name.as_deref(),
                &ui,
                |project, only_crate| run_quality_derives(project, only_crate).map(|_| ()),
            ),
            QualityCommands::Panics { scan } => run_quality_scan(
                "Quality panics",
                &project,
                scan.crate_name.as_deref(),
                &ui,
                |project, only_crate| run_quality_panics(project, only_crate).map(|_| ()),
            ),
            QualityCommands::Antipatterns { scan } => run_quality_scan(
                "Quality antipatterns",
                &project,
                scan.crate_name.as_deref(),
                &ui,
                |project, only_crate| run_quality_antipatterns(project, only_crate).map(|_| ()),
            ),
            QualityCommands::Allows { scan } => run_quality_scan(
                "Quality allows",
                &project,
                scan.crate_name.as_deref(),
                &ui,
                |project, only_crate| run_quality_allows(project, only_crate).map(|_| ()),
            ),
            QualityCommands::ErrorSites { scan } => run_quality_scan(
                "Quality error sites",
                &project,
                scan.crate_name.as_deref(),
                &ui,
                |project, only_crate| run_quality_error_sites(project, only_crate).map(|_| ()),
            ),
            QualityCommands::Modularity { scan } => {
                ui.begin_stage("Quality modularity");
                run_quality_modularity(
                    &project,
                    scan.base.crate_name.as_deref(),
                    scan.thresholds(),
                )
                .map(|_| ())
            }
            QualityCommands::All { scan } => {
                ui.begin_stage("Quality all");
                run_quality_all(
                    &project,
                    scan.base.crate_name.as_deref(),
                    scan.thresholds(),
                )
            }
        },
        Commands::View { path } => {
            ui.begin_stage("View");
            view_store_file(&project, path)
        }
        Commands::Ls { prefix } => {
            ui.begin_stage("Ls");
            list_store_files(&project, prefix.as_deref())
        }
        Commands::Reports { prefix } => {
            ui.begin_stage("Reports");
            list_actionable_reports(&project, prefix.as_deref())
        }
        Commands::Clean { cache, all: false } => {
            ui.begin_stage("Clean");
            clean_project_store(&project, *cache)
        }
        Commands::Clean { .. } => unreachable!("handled before project resolution"),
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
