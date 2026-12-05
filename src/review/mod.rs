#![doc = include_str!("README.md")]

mod record;
mod rustfmt;
mod tokens;

use std::path::{Path, PathBuf};

pub use record::{Difference, Hashes};
use record::{Record, differences};
use rustfmt::Rustfmt;

use crate::files::{read, write};
use crate::modules::Module;
use crate::{Error, Project, RECORD_FILE, Report};

/// Where a README stands against its code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    /// It was never recorded as reviewed.
    Unreviewed,
    /// Its code is as it was at its last review.
    Reviewed,
    /// Its code changed since its last review, in these files.
    Changed(Vec<Difference>),
}

/// The review record of a crate, and the means to hash its code.
pub struct Reviews {
    /// rustfmt, as `cargo fmt` runs it for the crate.
    rustfmt: Rustfmt,
    /// The record as read from the file, or empty if there is none.
    record: Record,
    /// The record file.
    path: PathBuf,
}

impl Reviews {
    /// Reads the crate's review record.
    pub fn open(project: &Project) -> Result<Self, Error> {
        let path = project.book_dir().join(RECORD_FILE);
        let record = if path.exists() {
            Record::parse(&read(&path)?)
                .map_err(|e| Error::new(format!("cannot parse {}: {e}", path.display())))?
        } else {
            Record::default()
        };
        Ok(Self {
            rustfmt: Rustfmt::for_crate(&project.root).map_err(Error::new)?,
            record,
            path,
        })
    }

    /// The hashes of `module`'s source files, keyed by their paths below the
    /// source folder.
    pub fn hashes(&self, project: &Project, module: &Module) -> Result<Hashes, Error> {
        let files = (module.sources())
            .map_err(|e| Error::new(format!("cannot list {}: {e}", module.dir.display())))?;
        let hashes = self.rustfmt.hash_files(&files).map_err(Error::new)?;
        Ok((files.iter().zip(hashes))
            .map(|(file, hash)| (crate::files::relative(&project.src, file), hash))
            .collect())
    }

    /// Where `module`'s README stands, and the hashes of its code now.
    pub fn state(&self, project: &Project, module: &Module) -> Result<(State, Hashes), Error> {
        let current = self.hashes(project, module)?;
        let state = match self.record.get(&module.path) {
            None => State::Unreviewed,
            Some(recorded) => {
                let found = differences(recorded, &current);
                if found.is_empty() {
                    State::Reviewed
                } else {
                    State::Changed(found)
                }
            }
        };
        Ok((state, current))
    }

    /// One line for each README that awaits review, saying why and what to
    /// run once it is current.
    pub fn flags(&self, project: &Project) -> Result<Vec<String>, Error> {
        let mut out = Vec::new();
        for module in project.documented() {
            let readme = project.show(&module.readme());
            let then = format!(
                "check it, and when it is current run: archbook review {}",
                module.path
            );
            match self.state(project, module)?.0 {
                State::Reviewed => {}
                State::Unreviewed => out.push(format!("{readme}: never reviewed; {then}")),
                State::Changed(found) => out.push(format!(
                    "{readme}: {} since its last review; {then}",
                    in_src(project, &found)
                )),
            }
        }
        Ok(out)
    }

    /// Forgets the modules that no longer have a README, and reports it. In
    /// check mode, it only reports them.
    pub fn drop_gone(&mut self, project: &Project, report: &mut Report) -> Result<(), Error> {
        let documented: Vec<&str> = project.documented().map(|m| m.path.as_str()).collect();
        let gone: Vec<String> = (self.record.modules())
            .filter(|m| !documented.contains(&m.as_str()))
            .cloned()
            .collect();
        let check = project.options.check;
        for module in &gone {
            self.record.remove(module);
            let verb = if check { "stale" } else { "dropped" };
            report.changes.push(format!(
                "{verb} the review record of {module} in {}: it has no README",
                project.show(&self.path)
            ));
        }
        if !gone.is_empty() && !check {
            write(&self.path, &self.record.render())?;
        }
        Ok(())
    }

    /// Records the READMEs of `targets` as reviewed against their code as it
    /// is now, or those of every module with a README if `targets` is `None`.
    /// Returns one line per README, saying what changed since its last review.
    pub fn record(
        &mut self,
        project: &Project,
        targets: Option<&[String]>,
    ) -> Result<Vec<String>, Error> {
        let chosen: Vec<&Module> = match targets {
            None => project.documented().collect(),
            Some(names) => (names.iter())
                .map(|name| find(project, &module_path(name, &project.options.src)))
                .collect::<Result<_, _>>()?,
        };
        let mut lines = Vec::new();
        for module in chosen {
            let (state, current) = self.state(project, module)?;
            let what = match state {
                State::Unreviewed => "first review".to_owned(),
                State::Reviewed => "no code changes since its last review".to_owned(),
                State::Changed(found) => in_src(project, &found),
            };
            lines.push(format!(
                "reviewed {}: {what}",
                project.show(&module.readme())
            ));
            self.record.set(&module.path, current);
        }
        write(&self.path, &self.record.render())?;
        Ok(lines)
    }
}

/// The differences, each file named with the source folder in front, such
/// as `src/uart/tx.rs changed`.
fn in_src(project: &Project, found: &[Difference]) -> String {
    let src = project.show(&project.src);
    let named: Vec<String> = found.iter().map(|d| format!("{src}/{d}")).collect();
    named.join(", ")
}

/// The module with a README at `path`, or an error that says why there is none.
fn find<'p>(project: &'p Project, path: &str) -> Result<&'p Module, Error> {
    if let Some(module) = project.documented().find(|m| m.path == path) {
        return Ok(module);
    }
    if project.modules.iter().any(|m| m.path == path) {
        return Err(Error::new(format!("{path} has no README.md to review")));
    }
    let known: Vec<&str> = project.documented().map(|m| m.path.as_str()).collect();
    Err(Error::new(format!(
        "no module folder {path} with a README; there are: {}",
        known.join(", ")
    )))
}

/// The module path a user typed, such as `uart`, `src/uart/` or
/// `src/uart/README.md`, without the source folder and the README.
fn module_path(typed: &str, src: &Path) -> String {
    let mut path = typed.trim().trim_start_matches("./");
    if let Some(rest) = path.strip_prefix(src.to_string_lossy().as_ref()) {
        path = rest.trim_start_matches('/');
    }
    path = path.strip_suffix("README.md").unwrap_or(path);
    path.trim_end_matches('/').to_owned()
}

#[cfg(test)]
mod tests {
    use super::module_path;
    use std::path::Path;

    #[test]
    fn a_module_can_be_named_the_way_a_shell_completes_it() {
        let src = Path::new("src");
        for typed in ["uart", "src/uart", "src/uart/", "./src/uart/README.md"] {
            assert_eq!(module_path(typed, src), "uart", "{typed}");
        }
        assert_eq!(module_path("link/frame", src), "link/frame");
    }
}
