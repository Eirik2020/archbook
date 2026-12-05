#![doc = include_str!("../README.md")]
//!
//! # The library
//!
//! The `archbook` binary is a thin command line over the functions below:
//! [`run`] for `sync` and `check`, [`review`](fn@review) and
//! [`list`](fn@list). They are public so that the tests, and any program
//! that wants the same results, can call them, but the command line is the
//! supported interface. Before 1.0, any release may change them.
//!
//! The private modules hold the architecture: each one's page is the README
//! of its folder, which is why they are documented here too
//! ([ADR 7](https://eirik2020.github.io/archbook/adr/0007-document-the-private-modules-whose-readmes-hold-the-architecture.html)). The [book](https://eirik2020.github.io/archbook/) has the
//! same READMEs as its Architecture part, with an overview of how the parts
//! fit together.

mod book;
mod files;
mod list;
mod modules;
mod review;

use std::fmt;
use std::path::{Path, PathBuf};

use modules::Module;

/// The review record's file name, in the book's folder.
pub const RECORD_FILE: &str = "readme-reviews.toml";

/// What to mirror, and where.
#[derive(Debug, Clone)]
pub struct Options {
    /// The crate's root folder; the other paths are relative to it.
    pub root: PathBuf,
    /// The source folder to walk.
    pub src: PathBuf,
    /// The book's folder, holding `book.toml`.
    pub book: PathBuf,
    /// The folder, inside the book's source folder, that holds the mirrored chapters.
    pub chapter_dir: String,
    /// Report what is missing without writing anything.
    pub check: bool,
}

/// What a run did, or in check mode what it would have done.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// Files created or changed, one line each.
    pub changes: Vec<String>,
    /// Problems the tool does not fix, one line each.
    pub warnings: Vec<String>,
    /// READMEs whose code changed since their last review, one line each.
    pub reviews: Vec<String>,
}

impl Report {
    /// Whether the run found nothing to change, warn about, or review.
    pub fn is_clean(&self) -> bool {
        self.changes.is_empty() && self.warnings.is_empty() && self.reviews.is_empty()
    }
}

/// A failure that stops a command before it changes anything.
#[derive(Debug)]
pub struct Error(String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Error {
    /// An error with `message`, which says what failed and, where it can, what to do.
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl std::error::Error for Error {}

/// The root of the crate that `start` is in: the nearest folder at or above
/// it that holds a `Cargo.toml`.
pub fn find_root(start: &Path) -> Result<PathBuf, Error> {
    (start.ancestors())
        .find(|dir| dir.join("Cargo.toml").is_file())
        .map(Path::to_owned)
        .ok_or_else(|| {
            Error::new(format!(
                "no Cargo.toml in {} or above it; run archbook inside a crate, or pass --root",
                start.display()
            ))
        })
}

/// The crate a command works on, with its module folders found.
struct Project<'a> {
    /// What the command was asked to do.
    options: &'a Options,
    /// The crate's root folder, as an absolute path.
    root: PathBuf,
    /// The source folder.
    src: PathBuf,
    /// The module folders below `src`, each parent before its children.
    modules: Vec<Module>,
}

impl<'a> Project<'a> {
    /// Finds the module folders of the crate that `options` names.
    fn open(options: &'a Options) -> Result<Self, Error> {
        let root = (options.root.canonicalize())
            .map_err(|e| Error::new(format!("cannot open {}: {e}", options.root.display())))?;
        let src = root.join(&options.src);
        let modules = modules::discover(&src)
            .map_err(|e| Error::new(format!("cannot walk {}: {e}", src.display())))?;
        Ok(Self {
            options,
            root,
            src,
            modules,
        })
    }

    /// `path` relative to the crate's root, for messages.
    fn show(&self, path: &Path) -> String {
        (path.strip_prefix(&self.root))
            .unwrap_or(path)
            .display()
            .to_string()
    }

    /// The book's folder, which holds `book.toml` and the review record.
    fn book_dir(&self) -> PathBuf {
        self.root.join(&self.options.book)
    }

    /// The module folders that have a README.
    fn documented(&self) -> impl Iterator<Item = &Module> {
        self.modules.iter().filter(|m| m.has_readme)
    }
}

/// Mirrors the module folders as chapters, and flags the READMEs whose code
/// changed since their last review: what `archbook sync` does, or with
/// [`Options::check`] what `archbook check` reports.
///
/// The code is hashed before any file is written, so a file that rustfmt
/// cannot format stops the run before it changes anything.
pub fn run(options: &Options) -> Result<Report, Error> {
    let project = Project::open(options)?;
    let mut reviews = review::Reviews::open(&project)?;
    let flags = reviews.flags(&project)?;
    let book = book::Book::open(&project)?;
    let mut report = Report::default();
    book.sync(&project, &mut report)?;
    report.reviews = flags;
    reviews.drop_gone(&project, &mut report)?;
    Ok(report)
}

/// Records that the READMEs of `targets` were reviewed against their code as
/// it is now: what `archbook review` does. `None` means every module with a
/// README. A target is a module path such as `link/frame`, or a path to the
/// folder or its README, such as `src/link/frame/README.md`.
///
/// Returns one line per README, saying what changed since its last review.
pub fn review(options: &Options, targets: Option<&[String]>) -> Result<Vec<String>, Error> {
    let project = Project::open(options)?;
    review::Reviews::open(&project)?.record(&project, targets)
}

/// Shows the source folder as a tree, with each module folder's README and
/// its state: what `archbook list` prints. With `files`, the `.rs` files each
/// README covers are shown too.
pub fn list(options: &Options, files: bool) -> Result<String, Error> {
    let project = Project::open(options)?;
    list::tree(&project, files)
}
