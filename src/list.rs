//! Draws the source folder as a tree, with each module folder's README and
//! its state, for `archbook list`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::book::Book;
use crate::files::relative;
use crate::review::{Reviews, State};
use crate::{Error, Project};

/// The tree of `project`'s module folders with the state of each README,
/// and a line that counts them. Folders that are not modules are left out;
/// with `files`, the `.rs` files each README covers are shown too.
pub fn tree(project: &Project, files: bool) -> Result<String, Error> {
    let reviews = Reviews::open(project)?;
    let book = Book::open(project)?;
    let summary = book.summary()?;

    // The state shown after a README, or after a module folder without one.
    let mut states: BTreeMap<PathBuf, String> = BTreeMap::new();
    let (mut reviewed, mut awaiting, mut unlisted) = (0, 0, 0);
    for module in &project.modules {
        if !module.has_readme {
            states.insert(module.dir.clone(), "no README.md".to_owned());
            continue;
        }
        let mut parts = Vec::new();
        match reviews.state(project, module)?.0 {
            State::Unreviewed => {
                awaiting += 1;
                parts.push("never reviewed".to_owned());
            }
            State::Reviewed => {
                reviewed += 1;
                parts.push("reviewed".to_owned());
            }
            State::Changed(found) => {
                awaiting += 1;
                // Each file relative to the README's folder: `tx.rs`, or
                // `../d.rs` for a module file next to its folder.
                let found: Vec<String> = (found.iter())
                    .map(|d| {
                        let file = relative(&module.dir, &project.src.join(&d.file));
                        format!("{file} {}", d.what)
                    })
                    .collect();
                parts.push(format!("awaiting review: {}", found.join(", ")));
            }
        }
        if !(book.chapter(module).is_file() && summary.has(&book.link(&module.path))) {
            unlisted += 1;
            parts.push("no chapter".to_owned());
        }
        states.insert(module.readme(), parts.join(", "));
    }

    let folders: BTreeSet<&Path> = project.modules.iter().map(|m| m.dir.as_path()).collect();
    let mut lines = vec![(format!("{}/", project.show(&project.src)), String::new())];
    branch(&project.src, "", files, &folders, &states, &mut lines)?;

    let width = (lines.iter())
        .filter(|(_, state)| !state.is_empty())
        .map(|(line, _)| line.chars().count())
        .max()
        .unwrap_or(0);
    let mut out = String::new();
    for (line, state) in lines {
        if state.is_empty() {
            out.push_str(&line);
        } else {
            out.push_str(&format!("{line:<width$}  {state}"));
        }
        out.push('\n');
    }
    let count =
        |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
    out.push_str(&format!(
        "\n{} in {}: {reviewed} reviewed, {awaiting} awaiting review, {unlisted} without a chapter\n",
        count(reviewed + awaiting, "README", "READMEs"),
        count(project.modules.len(), "module folder", "module folders"),
    ));
    Ok(out)
}

/// Adds the tree lines below `dir`, each with its state, to `out`. A module
/// folder's README comes first, then its child module folders and, with
/// `files`, its `.rs` files, by name.
fn branch(
    dir: &Path,
    indent: &str,
    files: bool,
    folders: &BTreeSet<&Path>,
    states: &BTreeMap<PathBuf, String>,
    out: &mut Vec<(String, String)>,
) -> Result<(), Error> {
    let fail = |e: std::io::Error| Error::new(format!("cannot list {}: {e}", dir.display()));
    // Each child: its name as shown, the path its state is kept under, and
    // whether it is a folder to descend into.
    let mut children: Vec<(String, PathBuf, bool)> = Vec::new();
    for entry in fs::read_dir(dir).map_err(fail)? {
        let path = entry.map_err(fail)?.path();
        let name = (path.file_name())
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        if path.is_dir() {
            if folders.contains(path.as_path()) {
                children.push((format!("{name}/"), path, true));
            }
        } else if files && name.ends_with(".rs") {
            children.push((name, path, false));
        }
    }
    children.sort_by(|a, b| a.0.trim_end_matches('/').cmp(b.0.trim_end_matches('/')));
    let readme = dir.join("README.md");
    if folders.contains(dir) && readme.is_file() {
        children.insert(0, ("README.md".to_owned(), readme, false));
    }

    let count = children.len();
    for (index, (name, path, is_folder)) in children.into_iter().enumerate() {
        let last = index + 1 == count;
        let joint = if last { "└── " } else { "├── " };
        let state = states.get(&path).cloned().unwrap_or_default();
        out.push((format!("{indent}{joint}{name}"), state));
        if is_folder {
            let deeper = format!("{indent}{}", if last { "    " } else { "│   " });
            branch(&path, &deeper, files, folders, states, out)?;
        }
    }
    Ok(())
}
