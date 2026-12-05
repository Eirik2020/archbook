//! Reading and writing files with errors that name them, and the relative
//! paths that includes and messages use.

use std::fs;
use std::path::{Component, Path};

use crate::Error;

/// Reads a text file, naming it in the error.
pub fn read(path: &Path) -> Result<String, Error> {
    fs::read_to_string(path).map_err(|e| Error::new(format!("cannot read {}: {e}", path.display())))
}

/// Writes a text file and any missing parent folders, naming it in the error.
pub fn write(path: &Path, text: &str) -> Result<(), Error> {
    let fail = |e: std::io::Error| Error::new(format!("cannot write {}: {e}", path.display()));
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(fail)?;
    }
    fs::write(path, text).map_err(fail)
}

/// The path from folder `from` to `to`, with `/` between components. Both are
/// absolute and free of `.` and `..`.
pub fn relative(from: &Path, to: &Path) -> String {
    let from: Vec<Component> = from.components().collect();
    let to: Vec<Component> = to.components().collect();
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let ups = std::iter::repeat_n("..".to_owned(), from.len() - common);
    let downs = to[common..]
        .iter()
        .map(|c| c.as_os_str().to_string_lossy().into_owned());
    ups.chain(downs).collect::<Vec<_>>().join("/")
}

#[cfg(test)]
mod tests {
    use super::relative;
    use std::path::Path;

    #[test]
    fn relative_paths_climb_to_the_common_folder() {
        let from = Path::new("/c/docs/src/architecture/link");
        let to = Path::new("/c/src/link/frame/README.md");
        assert_eq!(relative(from, to), "../../../../src/link/frame/README.md");
    }
}
