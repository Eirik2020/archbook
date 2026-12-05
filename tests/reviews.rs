//! README reviews: a README is flagged when its folder's code changes, until
//! `archbook review` records that it was reviewed.

use std::fs;
use std::path::Path;

use archbook::{Options, RECORD_FILE, review, run};
use tempfile::TempDir;

/// Writes `text` to `root/path`, creating folders as needed.
fn put(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// The first line of a folder module's `mod.rs`.
const INCLUDE: &str = "#![doc = include_str!(\"README.md\")]\n";

/// A crate whose book mirrors it, with `uart` (three files), `link` with a
/// nested `frame`, and `gpio` in the `gpio.rs` + `gpio/` style.
fn sample() -> TempDir {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    put(root, "docs/book.toml", "[book]\ntitle = \"t\"\n");
    put(root, "docs/src/SUMMARY.md", "# Summary\n");
    put(root, "src/lib.rs", "mod gpio; mod link; mod uart;\n");
    put(
        root,
        "src/uart/mod.rs",
        &format!("{INCLUDE}mod rx; mod tx;\n"),
    );
    put(root, "src/uart/tx.rs", "pub fn send(b: u8) -> u8 { b }\n");
    put(root, "src/uart/rx.rs", "pub fn take() -> u8 { 0 }\n");
    put(root, "src/uart/README.md", "The UART.\n");
    put(root, "src/link/mod.rs", &format!("{INCLUDE}mod frame;\n"));
    put(root, "src/link/README.md", "The link.\n");
    put(
        root,
        "src/link/frame/mod.rs",
        &format!("{INCLUDE}pub fn f() {{}}\n"),
    );
    put(root, "src/link/frame/README.md", "Frames.\n");
    put(
        root,
        "src/gpio.rs",
        "#![doc = include_str!(\"gpio/README.md\")]\nmod pins;\n",
    );
    put(root, "src/gpio/pins.rs", "pub const PINS: u8 = 30;\n");
    put(root, "src/gpio/README.md", "GPIO.\n");
    let options = options(root);
    run(&options).unwrap();
    dir
}

/// The options for the crate at `root`, not in check mode.
fn options(root: &Path) -> Options {
    Options {
        root: root.to_owned(),
        src: "src".into(),
        book: "docs".into(),
        chapter_dir: "architecture".into(),
        check: false,
    }
}

/// The review lines of a check of the crate at `root`.
fn flags(root: &Path) -> Vec<String> {
    let mut options = options(root);
    options.check = true;
    run(&options).unwrap().reviews
}

/// Records every README as reviewed.
fn review_all(root: &Path) {
    review(&options(root), None).unwrap();
}

#[test]
fn every_readme_starts_out_unreviewed() {
    let dir = sample();
    let flags = flags(dir.path());
    assert_eq!(flags.len(), 4, "{flags:#?}");
    assert!(flags.contains(
        &"src/uart/README.md: never reviewed; check it, and when it is current run: archbook review uart"
            .to_owned()
    ));
}

#[test]
fn the_record_lists_each_file_of_each_module() {
    let dir = sample();
    review_all(dir.path());
    let text = fs::read_to_string(dir.path().join("docs").join(RECORD_FILE)).unwrap();
    for key in [
        "[gpio]",
        "\"gpio.rs\" =",
        "\"gpio/pins.rs\" =",
        "[link]",
        "\"link/mod.rs\" =",
        "[\"link/frame\"]",
        "\"link/frame/mod.rs\" =",
        "\"uart/rx.rs\" =",
    ] {
        assert!(text.contains(key), "{key} missing from\n{text}");
    }
    assert!(flags(dir.path()).is_empty());
}

#[test]
fn a_code_change_flags_its_own_readme_only() {
    let dir = sample();
    let root = dir.path();
    review_all(root);
    put(
        root,
        "src/uart/tx.rs",
        "pub fn send(b: u8) -> u8 { b + 1 }\n",
    );
    put(
        root,
        "src/link/frame/mod.rs",
        &format!("{INCLUDE}pub fn g() {{}}\n"),
    );
    put(
        root,
        "src/gpio.rs",
        "#![doc = include_str!(\"gpio/README.md\")]\npub mod pins;\n",
    );

    assert_eq!(
        flags(root),
        [
            "src/gpio/README.md: src/gpio.rs changed since its last review; check it, and when it is current run: archbook review gpio",
            "src/link/frame/README.md: src/link/frame/mod.rs changed since its last review; check it, and when it is current run: archbook review link/frame",
            "src/uart/README.md: src/uart/tx.rs changed since its last review; check it, and when it is current run: archbook review uart",
        ]
    );
}

#[test]
fn formatting_and_comments_do_not_flag() {
    let dir = sample();
    let root = dir.path();
    review_all(root);
    put(
        root,
        "src/uart/tx.rs",
        "//! The transmit path.\n\n/// Sends.\npub fn send(\n    b: u8,\n) -> u8 {\n    b // as is\n}\n",
    );
    assert!(flags(root).is_empty());
}

#[test]
fn added_and_removed_files_flag() {
    let dir = sample();
    let root = dir.path();
    review_all(root);
    put(root, "src/uart/buffer.rs", "pub struct Buffer;\n");
    fs::remove_file(root.join("src/uart/rx.rs")).unwrap();
    let flags = flags(root);
    assert_eq!(flags.len(), 1, "{flags:#?}");
    assert!(flags[0].contains("src/uart/buffer.rs added, src/uart/rx.rs removed"));
}

#[test]
fn a_child_in_the_sibling_style_belongs_to_the_child() {
    let dir = sample();
    let root = dir.path();
    put(
        root,
        "src/link/retry.rs",
        "#![doc = include_str!(\"retry/README.md\")]\n",
    );
    put(root, "src/link/retry/README.md", "Retries.\n");
    run(&options(root)).unwrap();
    review_all(root);
    put(
        root,
        "src/link/retry.rs",
        "#![doc = include_str!(\"retry/README.md\")]\nfn r() {}\n",
    );
    let flags = flags(root);
    assert_eq!(flags.len(), 1, "{flags:#?}");
    assert!(flags[0].starts_with("src/link/retry/README.md: src/link/retry.rs changed"));
}

#[test]
fn reviewing_one_module_clears_only_its_flag() {
    let dir = sample();
    let root = dir.path();
    review_all(root);
    put(root, "src/uart/tx.rs", "pub fn send() {}\n");
    put(
        root,
        "src/link/mod.rs",
        &format!("{INCLUDE}mod frame; mod crc;\n"),
    );

    let lines = review(&options(root), Some(&["src/uart/README.md".to_owned()])).unwrap();
    assert_eq!(
        lines,
        ["reviewed src/uart/README.md: src/uart/tx.rs changed"]
    );
    let flags = flags(root);
    assert_eq!(flags.len(), 1, "{flags:#?}");
    assert!(flags[0].starts_with("src/link/README.md:"));
}

#[test]
fn reviewing_an_unknown_module_records_nothing() {
    let dir = sample();
    let root = dir.path();
    put(root, "src/nodoc/mod.rs", "//! No README.\n");
    let names = ["uart".to_owned(), "nodoc".to_owned()];
    let error = review(&options(root), Some(&names)).unwrap_err();
    assert_eq!(error.to_string(), "nodoc has no README.md to review");
    let error = review(&options(root), Some(&["usart".to_owned()])).unwrap_err();
    assert!(error.to_string().starts_with(
        "no module folder usart with a README; there are: gpio, link, link/frame, uart"
    ));
    assert!(!root.join("docs").join(RECORD_FILE).exists());
}

#[test]
fn the_record_of_a_removed_module_is_dropped() {
    let dir = sample();
    let root = dir.path();
    review_all(root);
    fs::remove_dir_all(root.join("src/uart")).unwrap();

    let mut check = options(root);
    check.check = true;
    let changes = run(&check).unwrap().changes;
    assert_eq!(
        changes,
        [
            "stale entry architecture/uart.md in docs/src/SUMMARY.md: its module has no README",
            "stale the review record of uart in docs/readme-reviews.toml: it has no README",
        ]
    );
    let changes = run(&options(root)).unwrap().changes;
    assert_eq!(
        changes,
        [
            "removed architecture/uart.md from docs/src/SUMMARY.md: its module has no README",
            "dropped the review record of uart in docs/readme-reviews.toml: it has no README",
        ]
    );
    let text = fs::read_to_string(root.join("docs").join(RECORD_FILE)).unwrap();
    assert!(!text.contains("uart"), "{text}");
}
