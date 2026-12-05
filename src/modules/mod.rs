#![doc = include_str!("README.md")]

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// A folder that holds a module.
#[derive(Debug, Clone)]
pub struct Module {
    /// The module's path below the source folder, with `/` between folders,
    /// such as `link/frame`.
    pub path: String,
    /// The folder.
    pub dir: PathBuf,
    /// The file that declares the module's contents: `mod.rs` in the folder,
    /// or `<name>.rs` next to it.
    pub module_file: PathBuf,
    /// The path `module_file` gives to `include_str!` to include the README.
    pub readme_from_module_file: String,
    /// Whether the folder has a `README.md`.
    pub has_readme: bool,
    /// Whether `module_file` includes the README as the module's rustdoc.
    pub includes_readme: bool,
}

impl Module {
    /// The folder's README.
    pub fn readme(&self) -> PathBuf {
        self.dir.join("README.md")
    }

    /// A chapter title made from the folder's name: `pin_mux` becomes `Pin mux`.
    pub fn title(&self) -> String {
        let name = self
            .path
            .rsplit('/')
            .next()
            .unwrap_or(&self.path)
            .replace('_', " ");
        let mut chars = name.chars();
        match chars.next() {
            Some(first) => first.to_uppercase().chain(chars).collect(),
            None => name,
        }
    }

    /// The module's source files, sorted: its module file and every `.rs`
    /// file directly in its folder. Files in subfolders, and a child's
    /// `<name>.rs` next to the child's folder, belong to the child module.
    pub fn sources(&self) -> io::Result<Vec<PathBuf>> {
        let mut files = vec![self.module_file.clone()];
        for entry in fs::read_dir(&self.dir)? {
            let path = entry?.path();
            let is_rust = path.is_file() && path.extension().is_some_and(|e| e == "rs");
            let is_child_root = path.with_extension("").is_dir();
            if is_rust && !is_child_root && path != self.module_file {
                files.push(path);
            }
        }
        files.sort();
        Ok(files)
    }

    /// The paths of the modules this one is inside, nearest first.
    pub fn ancestors(&self) -> Vec<String> {
        let mut out = Vec::new();
        let mut path = self.path.as_str();
        while let Some((parent, _)) = path.rsplit_once('/') {
            out.push(parent.to_owned());
            path = parent;
        }
        out
    }
}

/// Every module folder below `src`, sorted by name, each parent before its children.
pub fn discover(src: &Path) -> io::Result<Vec<Module>> {
    let mut out = Vec::new();
    walk(src, "", &mut out)?;
    Ok(out)
}

/// Adds the module folders in `dir`, whose module path is `prefix`, to `out`.
fn walk(dir: &Path, prefix: &str, out: &mut Vec<Module>) -> io::Result<()> {
    let mut folders = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            folders.push(entry.path());
        }
    }
    folders.sort();
    for folder in folders {
        let Some(name) = folder.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let mod_rs = folder.join("mod.rs");
        let sibling = dir.join(format!("{name}.rs"));
        let (module_file, readme_from_module_file) = if mod_rs.is_file() {
            (mod_rs, "README.md".to_owned())
        } else if sibling.is_file() {
            (sibling, format!("{name}/README.md"))
        } else {
            continue;
        };
        let includes_readme = fs::read_to_string(&module_file)?
            .contains(&format!("include_str!(\"{readme_from_module_file}\")"));
        let path = if prefix.is_empty() {
            name.to_owned()
        } else {
            format!("{prefix}/{name}")
        };
        out.push(Module {
            path: path.clone(),
            has_readme: folder.join("README.md").is_file(),
            dir: folder.clone(),
            module_file,
            readme_from_module_file,
            includes_readme,
        });
        walk(&folder, &path, out)?;
    }
    Ok(())
}
