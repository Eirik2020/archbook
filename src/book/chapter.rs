//! The text of a mirrored chapter: the include line it needs, the title its
//! entry gets, and the includes it holds.

use std::fs;
use std::path::{Path, PathBuf};

use crate::Error;
use crate::files::relative;

/// The include line that a chapter at `chapter` needs to show `readme`.
pub fn include_line(chapter: &Path, readme: &Path) -> String {
    let folder = chapter.parent().unwrap_or(chapter);
    format!("{{{{#include {}}}}}", relative(folder, readme))
}

/// The text of a new chapter: a title, and the include line
/// ([ADR 2](https://eirik2020.github.io/archbook/adr/0002-include-each-module-readme-in-its-chapter-instead-of-copying-it.html)).
pub fn new_text(title: &str, include: &str) -> String {
    format!("# {title}\n\n{include}\n")
}

/// The text of the first `# ` heading in the chapter at `path`: the title its
/// entry in `SUMMARY.md` gets.
pub fn heading(path: &Path) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    let title = text.lines().find_map(|l| l.strip_prefix("# "))?.trim();
    (!title.is_empty()).then(|| title.to_owned())
}

/// The `{{#include …}}` lines in a chapter that are not escaped, with the
/// file each one names.
pub fn includes(text: &str) -> impl Iterator<Item = (&str, &str)> {
    text.lines().filter_map(|line| {
        let start = line.find("{{#include ")?;
        if line[..start].ends_with('\\') {
            return None;
        }
        let rest = &line[start + "{{#include ".len()..];
        let target = rest[..rest.find("}}")?].trim();
        // A target may end in `:anchor` or `:first:last`.
        let file = target.split_once(':').map_or(target, |(file, _)| file);
        Some((line.trim(), file))
    })
}

/// Every `.md` file below `dir`, sorted, or none if `dir` does not exist.
pub fn markdown_files(dir: &Path) -> Result<Vec<PathBuf>, Error> {
    let mut out = Vec::new();
    collect(dir, &mut out)?;
    out.sort();
    Ok(out)
}

/// Adds every `.md` file below `dir` to `out`.
fn collect(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), Error> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Ok(());
    };
    for entry in entries {
        let path = entry
            .map_err(|e| Error::new(format!("cannot list {}: {e}", dir.display())))?
            .path();
        if path.is_dir() {
            collect(&path, out)?;
        } else if path.extension().is_some_and(|e| e == "md") {
            out.push(path);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{include_line, includes};
    use std::path::Path;

    #[test]
    fn escaped_includes_are_text() {
        let text = "{{#include ../a.md}}\n\\{{#include ../b.md}}\n{{#include ../c.rs:anchor}}\n";
        let files: Vec<_> = includes(text).map(|(_, f)| f).collect();
        assert_eq!(files, ["../a.md", "../c.rs"]);
    }

    #[test]
    fn the_include_climbs_from_the_chapter_folder() {
        let chapter = Path::new("/c/docs/src/architecture/link/frame.md");
        let readme = Path::new("/c/src/link/frame/README.md");
        assert_eq!(
            include_line(chapter, readme),
            "{{#include ../../../../src/link/frame/README.md}}"
        );
    }
}
