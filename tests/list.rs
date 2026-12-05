//! `archbook list`: the source folder as a tree, with each README and its state.

use std::fs;
use std::path::Path;

use archbook::{Options, list, review, run};
use tempfile::TempDir;

/// Writes `text` to `root/path`, creating folders as needed.
fn put(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// The first line of a folder module's `mod.rs`.
const INCLUDE: &str = "#![doc = include_str!(\"README.md\")]\n";

/// The options for the crate at `root`.
fn options(root: &Path) -> Options {
    Options {
        root: root.to_owned(),
        src: "src".into(),
        book: "docs".into(),
        chapter_dir: "architecture".into(),
        check: false,
    }
}

/// A crate in every state `list` shows: reviewed, awaiting review, without a
/// chapter, without a README, and a folder that is not a module.
fn sample() -> TempDir {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    put(root, "docs/book.toml", "[book]\ntitle = \"t\"\n");
    put(root, "docs/src/SUMMARY.md", "# Summary\n");
    put(
        root,
        "src/lib.rs",
        "mod gpio; mod link; mod nodoc; mod uart;\n",
    );
    put(root, "src/bin/tool.rs", "fn main() {}\n");
    put(
        root,
        "src/gpio.rs",
        "#![doc = include_str!(\"gpio/README.md\")]\nmod pins;\n",
    );
    put(root, "src/gpio/pins.rs", "pub const PINS: u8 = 30;\n");
    put(root, "src/gpio/README.md", "GPIO.\n");
    put(root, "src/link/mod.rs", &format!("{INCLUDE}mod frame;\n"));
    put(root, "src/link/README.md", "The link.\n");
    put(root, "src/link/frame/mod.rs", INCLUDE);
    put(root, "src/link/frame/README.md", "Frames.\n");
    put(root, "src/nodoc/mod.rs", "//! No README.\n");
    put(
        root,
        "src/uart/mod.rs",
        &format!("{INCLUDE}mod rx; mod tx;\n"),
    );
    put(root, "src/uart/rx.rs", "pub fn take() -> u8 { 0 }\n");
    put(root, "src/uart/tx.rs", "pub fn send(b: u8) -> u8 { b }\n");
    put(root, "src/uart/README.md", "The UART.\n");
    run(&options(root)).unwrap();
    review(&options(root), None).unwrap();
    put(
        root,
        "src/uart/tx.rs",
        "pub fn send(b: u8) -> u8 { b + 1 }\n",
    );
    fs::remove_file(root.join("docs/src/architecture/link/frame.md")).unwrap();
    dir
}

/// A tree line with a state, padded as `list` pads the longest such line.
fn row(line: &str, state: &str) -> String {
    format!("{line:<21}  {state}")
}

#[test]
fn the_tree_shows_each_readme_and_its_state() {
    let dir = sample();
    let expected = [
        "src/".to_owned(),
        "├── gpio/".to_owned(),
        row("│   └── README.md", "reviewed"),
        "├── link/".to_owned(),
        row("│   ├── README.md", "reviewed"),
        "│   └── frame/".to_owned(),
        row("│       └── README.md", "reviewed, no chapter"),
        row("├── nodoc/", "no README.md"),
        "└── uart/".to_owned(),
        row("    └── README.md", "awaiting review: tx.rs changed"),
        String::new(),
        "4 READMEs in 5 module folders: 3 reviewed, 1 awaiting review, 1 without a chapter"
            .to_owned(),
    ];
    assert_eq!(
        list(&options(dir.path()), false).unwrap(),
        expected.join("\n") + "\n"
    );
}

#[test]
fn with_files_the_tree_shows_what_each_readme_covers() {
    let dir = sample();
    let expected = [
        "src/".to_owned(),
        "├── gpio/".to_owned(),
        row("│   ├── README.md", "reviewed"),
        "│   └── pins.rs".to_owned(),
        "├── gpio.rs".to_owned(),
        "├── lib.rs".to_owned(),
        "├── link/".to_owned(),
        row("│   ├── README.md", "reviewed"),
        "│   ├── frame/".to_owned(),
        row("│   │   ├── README.md", "reviewed, no chapter"),
        "│   │   └── mod.rs".to_owned(),
        "│   └── mod.rs".to_owned(),
        row("├── nodoc/", "no README.md"),
        "│   └── mod.rs".to_owned(),
        "└── uart/".to_owned(),
        row("    ├── README.md", "awaiting review: tx.rs changed"),
        "    ├── mod.rs".to_owned(),
        "    ├── rx.rs".to_owned(),
        "    └── tx.rs".to_owned(),
        String::new(),
        "4 READMEs in 5 module folders: 3 reviewed, 1 awaiting review, 1 without a chapter"
            .to_owned(),
    ];
    assert_eq!(
        list(&options(dir.path()), true).unwrap(),
        expected.join("\n") + "\n"
    );
}
