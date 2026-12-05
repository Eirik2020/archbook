#![doc = include_str!("README.md")]

mod chapter;
mod summary;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use summary::Mirrored;
pub use summary::Summary;

use crate::files::{read, write};
use crate::modules::Module;
use crate::{Error, Project, Report};

/// The book that the module folders are mirrored in.
pub struct Book {
    /// The book's source folder, from `[book] src` in `book.toml`.
    src: PathBuf,
    /// The folder of the mirrored chapters, inside `src`.
    chapters: PathBuf,
    /// The same folder, relative to `src`, as links in `SUMMARY.md` name it.
    chapter_dir: String,
}

impl Book {
    /// Reads the book's `book.toml` to find its source folder.
    pub fn open(project: &Project) -> Result<Self, Error> {
        let path = project.book_dir().join("book.toml");
        let text = read(&path)
            .map_err(|e| Error::new(format!("{e}; is --book the folder holding book.toml?")))?;
        let table: toml::Table = (text.parse())
            .map_err(|e| Error::new(format!("cannot parse {}: {e}", path.display())))?;
        let src = (table.get("book"))
            .and_then(|b| b.get("src"))
            .and_then(|s| s.as_str());
        let src = project.book_dir().join(src.unwrap_or("src"));
        let chapter_dir = project.options.chapter_dir.clone();
        Ok(Self {
            chapters: src.join(&chapter_dir),
            src,
            chapter_dir,
        })
    }

    /// The chapter file of `module`.
    pub fn chapter(&self, module: &Module) -> PathBuf {
        self.chapters.join(format!("{}.md", module.path))
    }

    /// The link to the chapter of the module at `path`, as `SUMMARY.md` has it.
    pub fn link(&self, path: &str) -> String {
        format!("{}/{path}.md", self.chapter_dir)
    }

    /// The path of `SUMMARY.md`.
    pub fn summary_path(&self) -> PathBuf {
        self.src.join("SUMMARY.md")
    }

    /// Reads `SUMMARY.md`.
    pub fn summary(&self) -> Result<Summary, Error> {
        Ok(Summary::parse(&read(&self.summary_path())?))
    }

    /// Whether the link names a chapter whose entry archbook owns: one of a
    /// module in `documented`, or one that includes a README, whose module
    /// may be gone.
    fn is_managed(&self, link: &str, documented: &BTreeSet<&str>) -> bool {
        let prefix = format!("{}/", self.chapter_dir);
        let Some(path) = (link.strip_prefix(&prefix)).and_then(|p| p.strip_suffix(".md")) else {
            return false;
        };
        documented.contains(path)
            || std::fs::read_to_string(self.src.join(link)).is_ok_and(|text| {
                chapter::includes(&text).any(|(_, file)| file.ends_with("README.md"))
            })
    }

    /// Creates the missing chapters, rebuilds the mirrored entries in
    /// `SUMMARY.md`, and adds what it did and what it found to `report`. In
    /// check mode, it writes nothing and reports what it would have done.
    /// A chapter that exists is never changed ([ADR 3](https://eirik2020.github.io/archbook/adr/0003-leave-a-chapter-to-its-author-once-it-exists.html)).
    pub fn sync(&self, project: &Project, report: &mut Report) -> Result<(), Error> {
        let check = project.options.check;
        let show = |path: &Path| project.show(path);
        let documented: BTreeSet<&str> = project.documented().map(|m| m.path.as_str()).collect();
        let mut mirrored = Vec::new();

        for module in &project.modules {
            if !module.has_readme {
                (report.warnings).push(format!(
                    "{}: no README.md, so no chapter",
                    show(&module.dir)
                ));
                continue;
            }
            if !module.includes_readme {
                report.warnings.push(format!(
                    "{}: does not include the README as rustdoc; add #![doc = include_str!(\"{}\")]",
                    show(&module.module_file),
                    module.readme_from_module_file,
                ));
            }

            let chapter = self.chapter(module);
            let include = chapter::include_line(&chapter, &module.readme());
            if chapter.is_file() {
                if !read(&chapter)?.lines().any(|l| l.trim() == include) {
                    report.warnings.push(format!(
                        "{}: does not include {}; expected the line {include}",
                        show(&chapter),
                        show(&module.readme()),
                    ));
                }
            } else {
                if !check {
                    write(&chapter, &chapter::new_text(&module.title(), &include))?;
                }
                let verb = if check { "missing" } else { "created" };
                report.changes.push(format!("{verb} {}", show(&chapter)));
            }

            mirrored.push(Mirrored {
                link: self.link(&module.path),
                title: chapter::heading(&chapter).unwrap_or_else(|| module.title()),
                depth: (module.ancestors().iter())
                    .filter(|a| documented.contains(a.as_str()))
                    .count(),
            });
        }

        self.mirror_summary(project, &documented, &mirrored, report)?;

        for chapter in chapter::markdown_files(&self.chapters)? {
            let text = read(&chapter)?;
            let folder = chapter.parent().unwrap_or(&self.chapters);
            for (line, file) in chapter::includes(&text) {
                if !folder.join(file).exists() {
                    report.warnings.push(format!(
                        "{}: {line} names a file that does not exist; was the module moved or removed?",
                        show(&chapter),
                    ));
                }
            }
        }
        Ok(())
    }

    /// Rebuilds the entries that archbook owns in `SUMMARY.md` from
    /// `mirrored`, and reports how they changed.
    fn mirror_summary(
        &self,
        project: &Project,
        documented: &BTreeSet<&str>,
        mirrored: &[Mirrored],
        report: &mut Report,
    ) -> Result<(), Error> {
        let check = project.options.check;
        let path = self.summary_path();
        let shown = project.show(&path);
        let managed = |link: &str| self.is_managed(link, documented);
        let mut summary = self.summary()?;
        let before = summary.render();
        let listed: BTreeSet<String> = summary.links().into_iter().filter(|l| managed(l)).collect();
        summary.mirror(&managed, mirrored, &self.chapter_dir);
        let wanted: BTreeSet<String> = mirrored.iter().map(|m| m.link.clone()).collect();

        for entry in wanted.difference(&listed) {
            let verb = if check { "unlisted" } else { "listed" };
            report.changes.push(format!("{verb} {entry} in {shown}"));
        }
        for entry in listed.difference(&wanted) {
            report.changes.push(if check {
                format!("stale entry {entry} in {shown}: its module has no README")
            } else {
                format!("removed {entry} from {shown}: its module has no README")
            });
        }
        let changed = summary.render() != before;
        if changed && listed == wanted {
            report.changes.push(if check {
                format!(
                    "{shown}: the order, nesting or titles of the chapters do not mirror {}",
                    project.show(&project.src)
                )
            } else {
                format!("updated the order, nesting or titles of the chapters in {shown}")
            });
        }
        if changed && !check {
            write(&path, &summary.render())?;
        }
        Ok(())
    }
}
