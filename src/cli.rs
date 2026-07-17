//! CLI commands for `elicit_doc`.

use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand};
use tracing::instrument;

use crate::amenable::{
    collect_amenable_registry, collect_rust_std_type_coverage, collect_std_universe_inventory,
};
use crate::amenable_gaps::{build_amenable_coverage_report, build_amenable_gaps};
use crate::error::ElicitDocResult;
use crate::logging::{init_file_logging, write_fatal_error};
use crate::pipeline::{
    PipelineContext, PipelineUi, ReportKind, StageOptions, run_all, stage_assess, stage_build,
    stage_extract, stage_inventory, stage_report, summarize_from_cache,
};
use crate::report::{write_amenable_coverage_csv, write_amenable_gaps_checklist_md};
use crate::skip_list::load_skip_map;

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
    /// Coverage analysis for the `amenable` constitutional trait family:
    /// for every type in `std`/`core`/`alloc`, does `amenable_std`
    /// implement `RustStdType` for it (Provenance coverage), and does
    /// each verifier crate (kani/creusot/verus) have a registered proof?
    /// Writes `amenable-coverage.csv` and `amenable-gaps.md` — the
    /// latter an actionable checklist, one line per missing impl or
    /// proof — to the output directory. Unlike the elicitation pipeline
    /// above, this is a single-shot analysis with no multi-stage cache:
    /// it's fast enough (one rustdoc build, one `dump-registry` run, one
    /// pre-built JSON parse) that staged caching isn't worth the
    /// complexity.
    Amenable {
        /// Path to the `amenable` workspace root.
        ///
        /// Defaults to the AMENABLE_WORKSPACE env var, then
        /// `../amenable` relative to this repo.
        #[arg(long, env = "AMENABLE_WORKSPACE")]
        workspace: Option<PathBuf>,
    },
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

/// Resolve the `amenable` workspace root: the `--workspace` flag (or
/// `AMENABLE_WORKSPACE` env var) if given, otherwise `../amenable`
/// relative to elicit_doc's own root — mirroring how [`resolve_paths`]
/// resolves the elicitation workspace by the same convention.
fn resolve_amenable_workspace(workspace: Option<&PathBuf>) -> ElicitDocResult<PathBuf> {
    if let Some(workspace) = workspace {
        return Ok(workspace.clone());
    }
    let own = own_root()?;
    Ok(own
        .join("../amenable")
        .canonicalize()
        .unwrap_or_else(|_| own.join("../amenable")))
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
    let output_dir = paths.output_dir.clone();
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
        Commands::Amenable { workspace } => {
            ui.begin_stage("Amenable");
            resolve_amenable_workspace(workspace.as_ref()).and_then(|amenable_workspace| {
                run_amenable_coverage(&amenable_workspace, &output_dir)
            })
        }
    };

    if let Err(ref error) = result {
        write_fatal_error(error, Some(log_guard.path()));
    }

    result
}

/// Run the full `amenable` coverage analysis end to end: collect the
/// std-universe inventory, `amenable_std`'s `RustStdType` coverage, and
/// the live proof registry, join them, and write the CSV + checklist
/// reports.
///
/// Consults the same intentional-gap patch mechanism the elicitation
/// pipeline uses (`crate::skip_list`): entries in `patches/amenable.json`
/// (a sibling of `output_dir`) are excluded from the actionable checklist
/// and instead listed in a dedicated "Skipped" section with their reason —
/// for gaps that are permanent (an item genuinely unnameable from stable)
/// or an accepted property of the checking host (e.g. a `cfg(unix)` impl
/// that's real in source but invisible when checked from Windows).
fn run_amenable_coverage(amenable_workspace: &Path, output_dir: &Path) -> ElicitDocResult<()> {
    tracing::info!(workspace = %amenable_workspace.display(), "starting amenable coverage analysis");

    let universe = collect_std_universe_inventory()?;
    let rust_std_type_coverage = collect_rust_std_type_coverage(amenable_workspace)?;
    let registry = collect_amenable_registry(amenable_workspace)?;

    let report = build_amenable_coverage_report(&universe, &rust_std_type_coverage, &registry);
    let gaps = build_amenable_gaps(&report);

    let patches_dir = output_dir.parent().unwrap_or(output_dir).join("patches");
    let skip = load_skip_map(&patches_dir, "amenable");

    let coverage_csv = output_dir.join("amenable-coverage.csv");
    let gaps_md = output_dir.join("amenable-gaps.md");

    write_amenable_coverage_csv(&report, &coverage_csv)?;
    write_amenable_gaps_checklist_md(&gaps, Some(&skip), &gaps_md)?;

    tracing::info!(
        types = report.entries.len(),
        covered = report.covered_count(),
        gaps = gaps.len(),
        coverage_csv = %coverage_csv.display(),
        gaps_md = %gaps_md.display(),
        "wrote amenable coverage reports"
    );

    Ok(())
}
