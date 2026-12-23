use crate::commands::{
    compile_project::compile_directory,
    initialize_local_environment::initialize_local_environment::initialize_local_environment,
    parse_conundrum::parse_conundrum, pdf::{PdfArgs, write_pdf}, server::run_server::run_server, watch::watch_directory,
};
use clap::{Parser, Subcommand};
use conundrum_lang::output::typst::render_pdf::{PdfPaperSize, PdfSettings};
use conundrum_config::{
    ecosystem::project::project_config::ProjectConfig, traits::config_file::ConfigFile,
};
mod commands;
mod environments;
mod errors;
mod models;
mod module_providers;
mod note_datasets;
mod repl;
#[cfg(feature = "tui")]
mod terminal_images;
#[cfg(feature = "tui")]
mod tui;
mod utils;
use clap_verbosity::{InfoLevel, Verbosity};

/// A simple CLI application built with Clap.
#[derive(Parser, Debug)]
#[command(author, version, name="cdrm",  about="The early stages of a Conundrum cli & TUI, because sometimes your thoughts come faster than a full-scale application can move.", long_about = None)]
struct Args {
    #[command(subcommand)]
    command: Option<Commands>,
    /// Where notes get the modules they import, as <name>=<address>. For example, with
    /// `--provider fluster=http://localhost:4000`, `import "fluster/lab" as lab;` asks
    /// http://localhost:4000/module/lab. Can be repeated. Without it, notes import the .rhai files
    /// near them.
    #[arg(long = "provider", value_name = "NAME=ADDRESS", global = true)]
    providers: Vec<String>,
    #[command(flatten)]
    verbose: Verbosity<InfoLevel>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    ToHtml {
        file_path: String,
        output: String,
    },
    /// Typeset a note as a PDF that looks like an academic paper.
    Pdf {
        note: std::path::PathBuf,
        /// Where to write it. Beside the note by default.
        output: Option<std::path::PathBuf>,
        /// The BibTeX file the note's citations are in.
        #[arg(long)]
        bibliography: Option<std::path::PathBuf>,
        /// A citation style, as a .csl file. IEEE by default.
        #[arg(long)]
        style: Option<std::path::PathBuf>,
        #[arg(long, default_value = "")]
        author: String,
        #[arg(long, default_value = "")]
        date: String,
        /// A4 instead of US Letter.
        #[arg(long)]
        a4: bool,
        /// Text size, in points.
        #[arg(long, default_value_t = 11.0)]
        font_size: f64,
        /// Add a table of contents.
        #[arg(long)]
        contents: bool,
    },
    InitializeLocalEnvironment,
    WatchDirectory {
        config: Option<String>,
    },
    CompileProject {
        config: Option<String>,
    },
    RunServer,
    /// A Rhai REPL with Conundrum's engine: the math, physical constants and helpers notes'
    /// `<Logic>` blocks have. Scripts given are loaded first.
    Repl {
        scripts: Vec<String>,
    },
    /// Edit and preview notes in the terminal. Opens a directory (default: the current one), or a
    /// file and its directory.
    /// Print a note rendered for the terminal. Math is drawn as images in terminals that support
    /// them (Ghostty, kitty, Konsole, iTerm2, WezTerm).
    #[cfg(feature = "tui")]
    Print {
        file: std::path::PathBuf,
        /// Keep math as LaTeX text.
        #[arg(long)]
        no_images: bool,
    },
    /// Print Conundrum's documentation for a topic or component, as a note shows it for
    /// `Keyword??` (`Keyword?` with --short). For example `cdrm docs Logic` or `cdrm docs Syntax`.
    #[cfg(feature = "tui")]
    Docs {
        keyword: String,
        /// The short docs (`Keyword?`) instead of the full docs.
        #[arg(long)]
        short: bool,
        /// Keep math as LaTeX text.
        #[arg(long)]
        no_images: bool,
    },
    #[cfg(feature = "tui")]
    Tui {
        path: Option<std::path::PathBuf>,
    },
}

#[tokio::main]
async fn main() {
    let args = Args::parse();
    pretty_env_logger::formatted_builder()
        .filter_level(args.verbose.log_level_filter())
        .init();
    if let Err(problem) = module_providers::use_providers(&args.providers) {
        eprintln!("{problem}");
        std::process::exit(2);
    }
    match &args.command {
        Some(Commands::ToHtml { file_path, output }) => {
            if let err = parse_conundrum(file_path.as_str(), output.as_str()).await {
                log::error!("Conundrum Error: {:?}", err);
            }
        }
        Some(Commands::Pdf { note, output, bibliography, style, author, date, a4, font_size, contents }) => {
            let settings = PdfSettings {
                paper: if *a4 { PdfPaperSize::A4 } else { PdfPaperSize::Letter },
                font_size: *font_size,
                title_block: true,
                contents: *contents,
                author: author.clone(),
                date: date.clone(),
            };
            let args = PdfArgs { note, output: output.as_deref(), bibliography: bibliography.as_deref(), style: style.as_deref(), settings };
            if let Err(err) = write_pdf(args) {
                eprintln!("{:#}", err);
                std::process::exit(1);
            }
        }
        Some(Commands::InitializeLocalEnvironment) => {
            if let Err(err) = initialize_local_environment().await {
                log::error!("Environment Error: {:?}", err);
            }
        }
        Some(Commands::CompileProject { config }) => match ProjectConfig::read(config) {
            Ok(config) => {
                let err = compile_directory(&config).await;
                if err.is_err() {
                    eprintln!("Error: {:#?}", err.err());
                }
            }
            Err(err) => {
                println!(
                    "There was an error parsing your config. Conundrum is still in it's very early stages, so this might be an issue on our end and there unfortunately isn't much documentation yet. If you're familiar with Rust, you can examine the `ProjectConfig` type, as that is exactly the structure of the json file.\n\nError: {:#?}",
                    err
                );
            }
        },
        Some(Commands::WatchDirectory { config }) => {
            if let Ok(config) = ProjectConfig::read(&config) {
                let err = watch_directory(&config).await;
                if err.is_err() {
                    eprintln!("Error: {:#?}", err.err());
                }
            } else {
                println!(
                    "There was an error parsing your config. Conundrum is still in it's very early stages, so this might be an issue on our end and there unfortunately isn't much documentation yet. If you're familiar with Rust, you can examine the `ProjectConfig` type, as that is exactly the structure of the json file."
                )
            }
        }
        Some(Commands::Repl { scripts }) => repl::rhai_repl::run(scripts.clone()),
        Some(Commands::RunServer) => {
            if let Err(err) = run_server().await {
                eprintln!("Server error: {:#}", err);
            }
        }
        #[cfg(feature = "tui")]
        Some(Commands::Print { file, no_images }) => {
            if let Err(err) = commands::print::print_note(file, !no_images) {
                eprintln!("{:#}", err);
            }
        }
        #[cfg(feature = "tui")]
        Some(Commands::Docs {
            keyword,
            short,
            no_images,
        }) => {
            if let Err(err) = commands::docs::print_docs(keyword, *short, !no_images) {
                eprintln!("{:#}", err);
            }
        }
        #[cfg(feature = "tui")]
        Some(Commands::Tui { path }) => {
            if let Err(err) = tui::run(path.clone()) {
                eprintln!("TUI error: {:#}", err);
            }
        }
        None => {
            println!("No command provided. Use --help for usage.");
        }
    }
}
