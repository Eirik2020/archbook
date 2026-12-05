//! Runs rustfmt on source files as `cargo fmt` would, with the crate's
//! edition and its `rustfmt.toml`, and hashes what it prints
//! ([ADR 6](https://eirik2020.github.io/archbook/adr/0006-hash-code-as-rustfmt-formats-it-without-comments.html)).

use std::ffi::OsString;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use super::tokens;

/// How to run rustfmt for one crate.
#[derive(Debug, Clone)]
pub struct Rustfmt {
    /// The program: `$RUSTFMT` if set, as for `cargo fmt`, or `rustfmt`.
    program: OsString,
    /// The crate's root. rustfmt runs there, so rustup picks the crate's
    /// pinned toolchain if it has one.
    root: PathBuf,
    /// The crate's edition, as `cargo fmt` passes it.
    edition: String,
    /// The `rustfmt.toml` nearest the crate's root, if any.
    config: Option<PathBuf>,
}

impl Rustfmt {
    /// rustfmt as `cargo fmt` would run it for the crate at `root`.
    pub fn for_crate(root: &Path) -> Result<Self, String> {
        Ok(Self {
            program: std::env::var_os("RUSTFMT").unwrap_or_else(|| "rustfmt".into()),
            root: root.to_owned(),
            edition: edition(root)?,
            config: (root.ancestors())
                .flat_map(|dir| [dir.join(".rustfmt.toml"), dir.join("rustfmt.toml")])
                .find(|path| path.is_file()),
        })
    }

    /// The hash of each of `files`, in order. The files are formatted in
    /// parallel, one rustfmt process each.
    pub fn hash_files(&self, files: &[PathBuf]) -> Result<Vec<String>, String> {
        let mut running: Vec<(&PathBuf, Child)> = Vec::new();
        for file in files {
            let text =
                fs::read(file).map_err(|e| format!("cannot read {}: {e}", file.display()))?;
            let mut child = self.command().spawn().map_err(|e| {
                format!(
                    "cannot run {}: {e}; archbook hashes code as rustfmt formats it, \
                     so it needs rustfmt: rustup component add rustfmt",
                    self.program.to_string_lossy()
                )
            })?;
            // rustfmt reads all its input before it writes, so this cannot block on its output.
            let mut stdin = child.stdin.take().expect("stdin is piped");
            stdin
                .write_all(&text)
                .map_err(|e| format!("cannot pass {} to rustfmt: {e}", file.display()))?;
            drop(stdin);
            running.push((file, child));
        }
        (running.into_iter())
            .map(|(file, child)| {
                let output = (child.wait_with_output())
                    .map_err(|e| format!("rustfmt failed on {}: {e}", file.display()))?;
                if !output.status.success() {
                    return Err(format!(
                        "rustfmt cannot format {}:\n{}",
                        file.display(),
                        String::from_utf8_lossy(&output.stderr).trim_end()
                    ));
                }
                let text = String::from_utf8(output.stdout)
                    .map_err(|e| format!("rustfmt's output for {}: {e}", file.display()))?;
                tokens::hash(&text)
                    .map_err(|e| format!("cannot read the tokens of {}: {e}", file.display()))
            })
            .collect()
    }

    /// A rustfmt command that formats its input to its output.
    fn command(&self) -> Command {
        let mut command = Command::new(&self.program);
        command
            .current_dir(&self.root)
            .args(["--emit", "stdout", "--edition", &self.edition])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(config) = &self.config {
            command.arg("--config-path").arg(config);
        }
        command
    }
}

/// The edition of the crate at `root`, from `package.edition` in its
/// `Cargo.toml`, or from `workspace.package.edition` in the workspace's if it
/// is inherited. Cargo's default, 2015, if there is none.
fn edition(root: &Path) -> Result<String, String> {
    let manifest = |dir: &Path| -> Result<Option<toml::Table>, String> {
        let path = dir.join("Cargo.toml");
        let Ok(text) = fs::read_to_string(&path) else {
            return Ok(None);
        };
        text.parse()
            .map(Some)
            .map_err(|e| format!("cannot parse {}: {e}", path.display()))
    };
    let Some(package) = manifest(root)? else {
        return Ok("2015".to_owned());
    };
    let edition = package.get("package").and_then(|p| p.get("edition"));
    if let Some(edition) = edition.and_then(|e| e.as_str()) {
        return Ok(edition.to_owned());
    }
    let inherited = edition
        .and_then(|e| e.get("workspace"))
        .and_then(|w| w.as_bool());
    if inherited != Some(true) {
        return Ok("2015".to_owned());
    }
    for dir in root.ancestors() {
        if let Some(workspace) = manifest(dir)?.as_ref().and_then(|m| m.get("workspace")) {
            return (workspace.get("package"))
                .and_then(|p| p.get("edition"))
                .and_then(|e| e.as_str())
                .map(str::to_owned)
                .ok_or_else(|| {
                    format!(
                        "{}/Cargo.toml sets no workspace.package.edition",
                        dir.display()
                    )
                });
        }
    }
    Err(format!(
        "{}/Cargo.toml inherits its edition, but no workspace above it sets one",
        root.display()
    ))
}

#[cfg(test)]
mod tests {
    use super::{Rustfmt, edition};
    use crate::review::tokens;
    use std::fs;
    use std::path::Path;

    /// Hashes `text` as a file of a crate whose `Cargo.toml` is `manifest`.
    fn hash(manifest: &str, text: &str) -> Result<String, String> {
        let dir = tempfile::TempDir::new().unwrap();
        fs::write(dir.path().join("Cargo.toml"), manifest).unwrap();
        let file = dir.path().join("lib.rs");
        fs::write(&file, text).unwrap();
        let rustfmt = Rustfmt::for_crate(dir.path())?;
        Ok(rustfmt.hash_files(&[file])?.remove(0))
    }

    /// A manifest for edition 2024.
    const MANIFEST: &str = "[package]\nname = \"c\"\nedition = \"2024\"\n";

    #[test]
    fn what_rustfmt_decides_does_not_change_the_hash() {
        let unformatted = "use std::fmt;\nuse std::cmp;\n\
            fn f(a: u8, b: u8,) -> u8 { match a { 0 => { b }, _ => b } }\n\
            fn g<T>(t: T) -> T where T: Copy, { t }\n";
        let formatted = "use std::cmp;\nuse std::fmt;\n\n\
            fn f(a: u8, b: u8) -> u8 {\n    match a {\n        0 => b,\n        _ => b,\n    }\n}\n\n\
            fn g<T>(t: T) -> T\nwhere\n    T: Copy,\n{\n    t\n}\n";
        assert_ne!(
            tokens::hash(unformatted).unwrap(),
            tokens::hash(formatted).unwrap(),
            "tokens alone differ"
        );
        let a = hash(MANIFEST, unformatted).unwrap();
        let b = hash(MANIFEST, formatted.replace("0 => b", "0 => { b }").as_str()).unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn what_rustfmt_keeps_does_change_the_hash() {
        let one_tuple = hash(MANIFEST, "fn f(a: u8) -> (u8,) { (a,) }\n").unwrap();
        let plain = hash(MANIFEST, "fn f(a: u8) -> u8 { (a) }\n").unwrap();
        assert_ne!(one_tuple, plain);
    }

    #[test]
    fn the_crate_edition_is_used() {
        // `gen` is a keyword from edition 2024 on, so this parses only before it.
        let code = "fn f() { let gen = 1; }\n";
        assert!(hash("[package]\nname = \"c\"\nedition = \"2021\"\n", code).is_ok());
        let error = hash(MANIFEST, code).unwrap_err();
        assert!(error.starts_with("rustfmt cannot format"), "{error}");
    }

    #[test]
    fn an_inherited_edition_comes_from_the_workspace() {
        let dir = tempfile::TempDir::new().unwrap();
        let member = dir.path().join("crates/a");
        fs::create_dir_all(&member).unwrap();
        fs::write(
            dir.path().join("Cargo.toml"),
            "[workspace]\nmembers = [\"crates/a\"]\n[workspace.package]\nedition = \"2021\"\n",
        )
        .unwrap();
        fs::write(
            member.join("Cargo.toml"),
            "[package]\nname = \"a\"\nedition.workspace = true\n",
        )
        .unwrap();
        assert_eq!(edition(&member).unwrap(), "2021");
        assert_eq!(edition(Path::new("/nonexistent")).unwrap(), "2015");
    }

    #[test]
    fn a_file_rustfmt_cannot_parse_is_an_error() {
        let error = hash(MANIFEST, "fn f( {\n").unwrap_err();
        assert!(error.contains("unclosed delimiter"), "{error}");
    }
}
