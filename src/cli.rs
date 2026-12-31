use clap::{Args, Parser, Subcommand, ValueEnum};
use logseq_gardener_sdk::{
    garden::DocumentKind,
    page_lookup::PageCatalog,
    page_titles::FilenameFormat,
    publishing::NamespaceSelection,
    site::{PageUrls, SearchOptions, SiteOptions, publish_site_with_options},
};
use serde_json::json;
use std::path::PathBuf;

use crate::{fmt, help, output, preview, rename};

#[derive(Clone, Copy, Default, ValueEnum)]
pub enum Format {
    #[default]
    Human,
    Json,
}

#[derive(Parser)]
#[command(name = "lsg", disable_help_flag = true, disable_help_subcommand = true)]
struct Cli {
    #[arg(long, global = true, value_enum, default_value = "human")]
    format: Format,
    #[arg(short = 'h', long, global = true)]
    help: bool,
    #[arg(short = 'V', long, global = true)]
    version: bool,
    #[arg(long, global = true)]
    programmatic: bool,
    #[arg(long, global = true)]
    no_input: bool,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    Help(HelpArgs),
    Version(VersionArgs),
    Publish(PublishArgs),
    Lookup(LookupArgs),
    Lsp(LspArgs),
    Rename(RenameArgs),
    Fmt(FmtArgs),
    Preview(PreviewArgs),
}

#[derive(Args, Default)]
#[command(disable_help_flag = true, disable_help_subcommand = true)]
pub struct HelpArgs {
    #[command(subcommand)]
    pub operation: Option<HelpOperation>,
}

#[derive(Subcommand)]
pub enum HelpOperation {
    Outline {
        #[arg(long, value_parser = clap::value_parser!(u8).range(1..=6), conflicts_with = "max_level")]
        level: Option<u8>,
        #[arg(long, value_parser = clap::value_parser!(u8).range(1..=6))]
        max_level: Option<u8>,
    },
    Section {
        section: String,
        #[arg(long)]
        recursive: bool,
    },
}

#[derive(Args)]
#[command(disable_help_flag = true, disable_help_subcommand = true)]
struct VersionArgs {
    #[command(subcommand)]
    command: Option<VersionCommand>,
}

#[derive(Subcommand)]
enum VersionCommand {
    Help(HelpArgs),
}

#[derive(Args)]
#[command(disable_help_flag = true, disable_help_subcommand = true)]
struct PublishArgs {
    #[arg(long)]
    graph: Option<PathBuf>,
    #[arg(long)]
    output: Option<PathBuf>,
    #[arg(long, value_enum)]
    filename_format: Option<PublishFilenameFormat>,
    #[arg(long)]
    stylesheet: Option<PathBuf>,
    #[arg(long)]
    homepage: Option<String>,
    #[arg(long)]
    search: bool,
    #[arg(long)]
    journals: bool,
    #[arg(long)]
    readable_urls: bool,
    #[arg(long)]
    redirect_old_urls: bool,
    #[arg(long)]
    include: Vec<String>,
    #[arg(long)]
    include_all: bool,
    #[arg(long)]
    include_tag: Vec<String>,
    #[arg(long)]
    exclude: Vec<String>,
    #[arg(long)]
    plugin: Vec<PathBuf>,
    #[arg(long)]
    timings: bool,
    #[command(subcommand)]
    command: Option<PublishCommand>,
}

#[derive(Args)]
#[command(
    disable_help_flag = true,
    disable_help_subcommand = true,
    args_conflicts_with_subcommands = true
)]
struct LookupArgs {
    name: Option<String>,
    #[arg(long)]
    graph: Option<PathBuf>,
    #[arg(long, value_enum)]
    filename_format: Option<PublishFilenameFormat>,
    #[command(subcommand)]
    command: Option<LookupCommand>,
}

#[derive(Subcommand)]
enum LookupCommand {
    Help(HelpArgs),
}

#[derive(Args)]
#[command(disable_help_flag = true, disable_help_subcommand = true)]
struct LspArgs {
    #[command(subcommand)]
    command: Option<LspCommand>,
    /// Serve this editor in its own process instead of sharing the garden's server.
    #[arg(long)]
    alone: bool,
    /// Run the garden's shared server; `lsg lsp` starts it.
    #[arg(long, hide = true, value_name = "ROOT")]
    serve_garden: Option<PathBuf>,
}

#[derive(Subcommand)]
enum LspCommand {
    Help(HelpArgs),
}

#[derive(Args)]
#[command(
    disable_help_flag = true,
    disable_help_subcommand = true,
    args_conflicts_with_subcommands = true
)]
struct RenameArgs {
    old: Option<String>,
    new: Option<String>,
    #[arg(long)]
    graph: Option<PathBuf>,
    #[arg(long)]
    dry_run: bool,
    #[command(subcommand)]
    command: Option<RenameCommand>,
}

#[derive(Subcommand)]
enum RenameCommand {
    Help(HelpArgs),
}

#[derive(Args)]
#[command(
    disable_help_flag = true,
    disable_help_subcommand = true,
    args_conflicts_with_subcommands = true
)]
struct FmtArgs {
    files: Vec<PathBuf>,
    #[arg(long)]
    check: bool,
    #[command(subcommand)]
    command: Option<FmtCommand>,
}

#[derive(Subcommand)]
enum FmtCommand {
    Help(HelpArgs),
}

#[derive(Args)]
#[command(
    disable_help_flag = true,
    disable_help_subcommand = true,
    args_conflicts_with_subcommands = true
)]
struct PreviewArgs {
    #[arg(long)]
    graph: Option<PathBuf>,
    #[arg(long, default_value_t = 0)]
    port: u16,
    #[arg(long)]
    alone: bool,
    /// Runs the garden's shared server; `lsg preview` starts it.
    #[arg(long, hide = true, conflicts_with_all = ["graph", "alone"])]
    serve_garden: Option<PathBuf>,
    #[command(subcommand)]
    command: Option<PreviewCommand>,
}

#[derive(Subcommand)]
enum PreviewCommand {
    Help(HelpArgs),
}

#[derive(Clone, Copy, ValueEnum)]
enum PublishFilenameFormat {
    Legacy,
    TripleLowbar,
}

#[derive(Subcommand)]
enum PublishCommand {
    Help(HelpArgs),
}

pub struct Response {
    pub stdout: String,
    pub stderr: String,
    /// The exit status after the output is written: 0, or 1 when a check found a problem.
    pub code: u8,
}
impl From<String> for Response {
    fn from(stdout: String) -> Self {
        Self {
            stdout,
            stderr: String::new(),
            code: 0,
        }
    }
}
pub struct Failure {
    pub message: String,
    pub code: u8,
    /// Diagnostics written to stderr before the error.
    pub diagnostics: String,
}
impl From<String> for Failure {
    fn from(message: String) -> Self {
        Self {
            message,
            code: 2,
            diagnostics: String::new(),
        }
    }
}

pub fn run() -> Result<Response, Failure> {
    let cli = Cli::try_parse().map_err(|e| e.to_string())?;
    let path: &[&str] = match &cli.command {
        Some(Command::Version(_)) => &["version"],
        Some(Command::Publish(_)) => &["publish"],
        Some(Command::Lookup(_)) => &["lookup"],
        Some(Command::Lsp(_)) => &["lsp"],
        Some(Command::Rename(_)) => &["rename"],
        Some(Command::Fmt(_)) => &["fmt"],
        Some(Command::Preview(_)) => &["preview"],
        _ => &[],
    };
    if cli.help {
        return Ok(help::render(path, &HelpArgs::default(), cli.format, cli.programmatic)?.into());
    }
    if cli.version {
        return Ok(version(cli.format)?.into());
    }
    let text = match cli.command {
        Some(Command::Version(VersionArgs { command: None })) => version(cli.format),
        Some(Command::Version(VersionArgs {
            command: Some(VersionCommand::Help(args)),
        }))
        | Some(Command::Help(args)) => help::render(path, &args, cli.format, cli.programmatic),
        Some(Command::Publish(PublishArgs {
            command: Some(PublishCommand::Help(args)),
            ..
        })) => help::render(path, &args, cli.format, cli.programmatic),
        Some(Command::Publish(args)) => return publish(args, cli.format),
        Some(Command::Lookup(LookupArgs {
            command: Some(LookupCommand::Help(args)),
            ..
        })) => help::render(path, &args, cli.format, cli.programmatic),
        Some(Command::Lookup(args)) => return lookup(args, cli.format),
        Some(Command::Lsp(LspArgs {
            command: Some(LspCommand::Help(args)),
            ..
        })) => help::render(path, &args, cli.format, cli.programmatic),
        Some(Command::Lsp(LspArgs {
            command: None,
            alone,
            serve_garden,
        })) => return lsp(alone, serve_garden),
        Some(Command::Preview(PreviewArgs {
            command: Some(PreviewCommand::Help(args)),
            ..
        })) => help::render(path, &args, cli.format, cli.programmatic),
        Some(Command::Preview(args)) => {
            return preview::run(preview::Request {
                graph: args.graph,
                port: args.port,
                alone: args.alone,
                serve_garden: args.serve_garden,
            });
        }
        Some(Command::Rename(RenameArgs {
            command: Some(RenameCommand::Help(args)),
            ..
        })) => help::render(path, &args, cli.format, cli.programmatic),
        Some(Command::Rename(args)) => {
            let required = |name: &str| {
                Failure::from(format!("missing required {name}; use 'lsg rename help'"))
            };
            return rename::run(
                rename::Request {
                    old: args.old.ok_or_else(|| required("OLD page name"))?,
                    new: args.new.ok_or_else(|| required("NEW page name"))?,
                    graph: args.graph,
                    dry_run: args.dry_run,
                },
                cli.format,
            );
        }
        Some(Command::Fmt(FmtArgs {
            command: Some(FmtCommand::Help(args)),
            ..
        })) => help::render(path, &args, cli.format, cli.programmatic),
        Some(Command::Fmt(args)) => {
            return fmt::run(
                fmt::Request {
                    files: args.files,
                    check: args.check,
                },
                cli.format,
            );
        }
        None => help::render(path, &HelpArgs::default(), cli.format, cli.programmatic),
    }?;
    Ok(text.into())
}

fn version(format: Format) -> Result<String, String> {
    Ok(match format {
        Format::Human => format!("lsg {}\n", env!("CARGO_PKG_VERSION")),
        Format::Json => {
            output::json_document(&json!({"format_version": 1, "command_path": ["version"],
                "program": "lsg", "version": env!("CARGO_PKG_VERSION"),
                "sdk_version": logseq_gardener_sdk::VERSION}))
        }
    })
}

fn filename_format(format: PublishFilenameFormat) -> FilenameFormat {
    match format {
        PublishFilenameFormat::Legacy => FilenameFormat::Legacy,
        PublishFilenameFormat::TripleLowbar => FilenameFormat::TripleLowbar,
    }
}

/// Serve the Language Server Protocol on standard input and output. Standard output carries
/// only protocol messages, so the response prints nothing there.
fn lsp(alone: bool, serve_garden: Option<PathBuf>) -> Result<Response, Failure> {
    let exit = match serve_garden {
        Some(root) => logseq_gardener_lsp::run_server(&root),
        None if alone => logseq_gardener_lsp::run_alone(),
        None => logseq_gardener_lsp::run(),
    };
    match exit {
        logseq_gardener_lsp::Exit::Clean => Ok(String::new().into()),
        logseq_gardener_lsp::Exit::Failed(message) => Err(Failure {
            message: format!("{message}; use 'lsg lsp help'"),
            code: 1,
            diagnostics: String::new(),
        }),
    }
}

fn lookup(args: LookupArgs, format: Format) -> Result<Response, Failure> {
    let required =
        |name: &str| Failure::from(format!("missing required {name}; use 'lsg lookup help'"));
    let name = args.name.ok_or_else(|| required("page name"))?;
    let graph = args.graph.ok_or_else(|| required("--graph"))?;
    let filename_format = filename_format(
        args.filename_format
            .ok_or_else(|| required("--filename-format"))?,
    );
    let (catalog, diagnostics) =
        PageCatalog::load(&graph, filename_format).map_err(|error| Failure {
            message: format!("cannot read the garden: {error}; use 'lsg lookup help'"),
            code: 1,
            diagnostics: String::new(),
        })?;
    let found = catalog.find(&name);
    let mut stderr: String = diagnostics
        .iter()
        .map(|diagnostic| format!("{}: {}\n", diagnostic.source.display(), diagnostic.message))
        .collect();
    if found.is_empty() {
        return Err(Failure {
            message: format!(
                "no page title, alias or journal date matches {name:?}; check the spelling and --filename-format"
            ),
            code: 1,
            diagnostics: stderr,
        });
    }
    if found.len() > 1 {
        stderr.push_str(&format!("{} pages match {name:?}\n", found.len()));
    }
    let stdout = match format {
        Format::Human => output::clean(
            &found
                .iter()
                .map(|page| format!("{}\n", graph.join(&page.relative_path).display()))
                .collect::<String>(),
        ),
        Format::Json => {
            output::json_document(&json!({"format_version": 1, "command_path": ["lookup"],
            "query": name, "pages": found.iter().map(|page| json!({
                "title": page.title,
                "path": graph.join(&page.relative_path).to_string_lossy(),
                "relative_path": page.relative_path.to_string_lossy(),
                "kind": match page.kind { DocumentKind::Page => "page", DocumentKind::Journal => "journal" },
                "matched_by": page.matched_by.as_str(),
            })).collect::<Vec<_>>(),
            "diagnostic_count": diagnostics.len()}))
        }
    };
    Ok(Response {
        stdout,
        stderr,
        code: 0,
    })
}

/// Milliseconds to one decimal place.
fn milliseconds(elapsed: std::time::Duration) -> f64 {
    (elapsed.as_secs_f64() * 10_000.0).round() / 10.0
}

fn publish(args: PublishArgs, format: Format) -> Result<Response, Failure> {
    let required =
        |name: &str| Failure::from(format!("missing required --{name}; use 'lsg publish help'"));
    let graph = args.graph.ok_or_else(|| required("graph"))?;
    let output = args.output.ok_or_else(|| required("output"))?;
    let filename_format = filename_format(
        args.filename_format
            .ok_or_else(|| required("filename-format"))?,
    );
    let included: Vec<&str> = args.include.iter().map(String::as_str).collect();
    let excluded: Vec<&str> = args.exclude.iter().map(String::as_str).collect();
    let tags: Vec<&str> = args.include_tag.iter().map(String::as_str).collect();
    let selection = NamespaceSelection::new(&included, &excluded)
        .and_then(|selection| selection.including_tags(&tags))
        .map_err(|error| Failure::from(format!("{error}; each slash-separated segment must be nonempty, have no surrounding whitespace or control characters; use 'lsg publish help'")))?;
    let selection = if args.include_all {
        selection.including_all()
    } else {
        selection
    };
    let report = publish_site_with_options(
        &graph,
        &output,
        filename_format,
        &selection,
        &SiteOptions {
            stylesheet: args.stylesheet,
            homepage: args.homepage,
            search: args.search.then(SearchOptions::default),
            journals: args.journals,
            build_date: None,
            layout_cache: None,
            plugins: args.plugin,
            build_plugins: Default::default(),
            refuse_build_commands: false,
            page_urls: if args.readable_urls {
                PageUrls::Readable
            } else {
                PageUrls::Digest
            },
            old_url_redirects: args.redirect_old_urls,
            every_page: false,
            source_anchors: false,
            live_host: None,
            // A published site goes to readers who didn't choose the garden's CSS, so it
            // loads a stylesheet only with `--stylesheet`.
            garden_stylesheet: false,
        },
    )
    .map_err(|error| Failure {
        message: format!("publication failed: {error}; use 'lsg publish help'"),
        code: 1,
        diagnostics: String::new(),
    })?;
    let index = output.join("index.html");
    let stdout = match format {
        Format::Human => output::clean(&format!(
            "Published {} pages, {} journals, {} reference-only pages and {} assets; withheld {} pages; skipped {} journals; {} diagnostics. Open {}\n",
            report.pages,
            report.journals,
            report.reference_only_pages,
            report.assets,
            report.withheld_pages,
            report.skipped_journals,
            report.diagnostics.len(),
            index.display()
        )),
        Format::Json => {
            let mut document = json!({"format_version": 1, "command_path": ["publish"],
            "pages": report.pages, "journals": report.journals, "reference_only_pages": report.reference_only_pages, "assets": report.assets, "withheld_pages": report.withheld_pages,
            "skipped_journals": report.skipped_journals, "diagnostic_count": report.diagnostics.len(),
            "output_directory": output.to_string_lossy(), "index_path": index.to_string_lossy()});
            if args.timings {
                document["timings"] =
                    json!(report.timings.phases().iter()
                    .map(|time| json!({"phase": time.phase, "ms": milliseconds(time.elapsed)}))
                    .collect::<Vec<_>>());
                document["total_ms"] = json!(milliseconds(report.timings.total()));
            }
            output::json_document(&document)
        }
    };
    let mut stderr: String = report
        .diagnostics
        .iter()
        .map(|diagnostic| format!("{}: {}\n", diagnostic.source.display(), diagnostic.message))
        .collect();
    if args.timings && matches!(format, Format::Human) {
        let phases: Vec<String> = report
            .timings
            .phases()
            .iter()
            .map(|time| format!("{} {}", time.phase, milliseconds(time.elapsed)))
            .collect();
        stderr.push_str(&format!(
            "Timings in milliseconds: {}; total {}\n",
            phases.join(", "),
            milliseconds(report.timings.total())
        ));
    }
    Ok(Response {
        stdout,
        stderr,
        code: 0,
    })
}
