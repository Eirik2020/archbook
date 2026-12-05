//! The `archbook` command. Its commands, exit codes and output follow the
//! conventions of clig.dev ([ADR 8](https://eirik2020.github.io/archbook/adr/0008-follow-the-clig-dev-conventions-for-commands-and-exit-codes.html)).

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use archbook::{Error, Options, Report, find_root, list, review, run};
use clap::{ArgGroup, CommandFactory, Parser, Subcommand, ValueHint};

/// Mirror the module folders under src/ as mdBook chapters that include each
/// folder's README.md, and flag the READMEs whose code changed since their
/// last review.
#[derive(Debug, Parser)]
#[command(name = "archbook", version, arg_required_else_help = true)]
struct Cli {
    /// The crate's root [default: the nearest folder at or above the current
    /// one that holds a Cargo.toml]
    #[arg(long, global = true, value_name = "DIR", value_hint = ValueHint::DirPath)]
    root: Option<PathBuf>,
    /// The folder to walk, relative to the root
    #[arg(long, global = true, default_value = "src", value_name = "DIR", value_hint = ValueHint::DirPath)]
    src: PathBuf,
    /// The book's folder, relative to the root, holding book.toml and readme-reviews.toml
    #[arg(long, global = true, default_value = "docs", value_name = "DIR", value_hint = ValueHint::DirPath)]
    book: PathBuf,
    /// The folder, in the book's source folder, that holds the mirrored chapters
    #[arg(
        long,
        global = true,
        default_value = "architecture",
        value_name = "DIR"
    )]
    chapter_dir: String,
    /// The command to run
    #[command(subcommand)]
    command: Command,
}

/// The commands.
#[derive(Debug, Subcommand)]
enum Command {
    /// Create missing chapters and mirror them in SUMMARY.md
    Sync,
    /// Change nothing; exit with 1 if a chapter or entry is missing, a warning is given, or a README awaits review
    Check,
    /// Record that READMEs were reviewed against their code as it is now
    #[command(group(ArgGroup::new("which").required(true).args(["modules", "all"])))]
    Review {
        /// The modules whose READMEs were reviewed, such as `uart`, `link/frame` or `src/uart/README.md`
        modules: Vec<String>,
        /// Every module with a README, such as when starting to use reviews
        #[arg(short, long)]
        all: bool,
    },
    /// Show the source folder as a tree, with each README and its state
    List {
        /// Show the `.rs` files each README covers too
        #[arg(long)]
        files: bool,
    },
    /// Print a script that makes a shell complete `archbook` commands and options
    Completions {
        /// The shell that the script is for
        #[arg(value_enum)]
        shell: clap_complete::Shell,
    },
    /// Write the manual pages of `archbook` to a directory
    Man {
        /// Directory for the pages; it is created if it does not exist
        #[arg(value_name = "DIR", value_hint = ValueHint::DirPath)]
        out: PathBuf,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match execute(cli) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}

/// Runs the command, and returns the exit code: 1 when `check` finds anything.
/// An error is 2, from `main`.
fn execute(cli: Cli) -> Result<ExitCode, Error> {
    // The crate to work on; only the commands that need one ask for it.
    let options = |check: bool| -> Result<Options, Error> {
        let root = match cli.root {
            Some(root) => root,
            None => {
                let here = std::env::current_dir()
                    .map_err(|e| Error::new(format!("cannot read the current directory: {e}")))?;
                find_root(&here)?
            }
        };
        Ok(Options {
            root,
            src: cli.src,
            book: cli.book,
            chapter_dir: cli.chapter_dir,
            check,
        })
    };

    match cli.command {
        Command::Sync => {
            let options = options(false)?;
            print_report(&run(&options)?, &options);
            Ok(ExitCode::SUCCESS)
        }
        Command::Check => {
            let options = options(true)?;
            let report = run(&options)?;
            print_report(&report, &options);
            Ok(if report.is_clean() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            })
        }
        Command::Review { modules, all } => {
            let targets = (!all).then_some(modules.as_slice());
            for line in review(&options(false)?, targets)? {
                println!("{line}");
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::List { files } => {
            print!("{}", list(&options(false)?, files)?);
            Ok(ExitCode::SUCCESS)
        }
        Command::Completions { shell } => {
            // clap writes the script from the commands and options above, so
            // the script never lags behind them.
            clap_complete::generate(
                shell,
                &mut Cli::command(),
                "archbook",
                &mut std::io::stdout(),
            );
            Ok(ExitCode::SUCCESS)
        }
        Command::Man { out } => {
            fs::create_dir_all(&out)
                .and_then(|()| clap_mangen::generate_to(Cli::command(), &out))
                .map_err(|e| {
                    Error::new(format!(
                        "cannot write the manual pages to {}: {e}",
                        out.display()
                    ))
                })?;
            Ok(ExitCode::SUCCESS)
        }
    }
}

/// Prints what a run did or found: changes to stdout, problems to stderr.
fn print_report(report: &Report, options: &Options) {
    for change in &report.changes {
        println!("{change}");
    }
    for warning in &report.warnings {
        eprintln!("warning: {warning}");
    }
    for review in &report.reviews {
        eprintln!("review: {review}");
    }
    if report.is_clean() {
        println!(
            "the book mirrors {}, and every README is reviewed",
            options.src.display()
        );
    }
}
