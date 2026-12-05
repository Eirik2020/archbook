//! Runs archbook on a crate built in a temporary folder.

use std::fs;
use std::path::Path;

use archbook::{Options, Report, run};
use tempfile::TempDir;

/// Writes `text` to `root/path`, creating folders as needed.
fn put(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// Reads `root/path`.
fn get(root: &Path, path: &str) -> String {
    fs::read_to_string(root.join(path)).unwrap()
}

/// A crate with folder modules in both styles, a nested module, a module
/// without a README, and a folder that is not a module.
fn sample() -> TempDir {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    put(
        root,
        "docs/book.toml",
        "[book]\ntitle = \"t\"\nsrc = \"pages\"\n",
    );
    put(
        root,
        "docs/pages/SUMMARY.md",
        "# Summary\n\n[Introduction](intro.md)\n",
    );
    put(
        root,
        "src/lib.rs",
        "mod gpio; mod link; mod nodoc; mod uart;\n",
    );
    put(
        root,
        "src/uart/mod.rs",
        "#![doc = include_str!(\"README.md\")]\n",
    );
    put(root, "src/uart/README.md", "The UART.\n");
    put(
        root,
        "src/link/mod.rs",
        "#![doc = include_str!(\"README.md\")]\nmod frame;\n",
    );
    put(root, "src/link/README.md", "The link.\n");
    put(root, "src/link/frame/mod.rs", "//! Forgot the include.\n");
    put(root, "src/link/frame/README.md", "Frames.\n");
    put(
        root,
        "src/gpio.rs",
        "#![doc = include_str!(\"gpio/README.md\")]\nmod pins;\n",
    );
    put(root, "src/gpio/pins.rs", "//! Pins.\n");
    put(root, "src/gpio/README.md", "GPIO.\n");
    put(root, "src/nodoc/mod.rs", "//! No README.\n");
    put(root, "src/bin/tool.rs", "fn main() {}\n");
    dir
}

/// Runs archbook on `root` with the default folders.
fn mirror(root: &Path, check: bool) -> Report {
    let options = Options {
        root: root.to_owned(),
        src: "src".into(),
        book: "docs".into(),
        chapter_dir: "architecture".into(),
        check,
    };
    run(&options).unwrap()
}

#[test]
fn the_first_run_creates_and_lists_every_chapter() {
    let dir = sample();
    let root = dir.path();
    let report = mirror(root, false);

    assert_eq!(
        get(root, "docs/pages/SUMMARY.md"),
        "# Summary\n\n[Introduction](intro.md)\n\n# Architecture\n\n\
         - [Gpio](architecture/gpio.md)\n\
         - [Link](architecture/link.md)\n  - [Frame](architecture/link/frame.md)\n\
         - [Uart](architecture/uart.md)\n"
    );
    assert_eq!(
        get(root, "docs/pages/architecture/link/frame.md"),
        "# Frame\n\n{{#include ../../../../src/link/frame/README.md}}\n"
    );
    assert_eq!(
        get(root, "docs/pages/architecture/gpio.md"),
        "# Gpio\n\n{{#include ../../../src/gpio/README.md}}\n"
    );
    assert!(!root.join("docs/pages/architecture/nodoc.md").exists());
    assert!(!root.join("docs/pages/architecture/bin.md").exists());
    assert_eq!(report.changes.len(), 8, "{report:#?}");
    assert_eq!(
        report.warnings,
        [
            "src/link/frame/mod.rs: does not include the README as rustdoc; add #![doc = include_str!(\"README.md\")]",
            "src/nodoc: no README.md, so no chapter",
        ]
    );
}

#[test]
fn a_second_run_changes_nothing_and_keeps_edits() {
    let dir = sample();
    let root = dir.path();
    mirror(root, false);
    let edited = "# UART driver\n\nIntro.\n\n{{#include ../../../src/uart/README.md}}\n";
    put(root, "docs/pages/architecture/uart.md", edited);
    let summary = get(root, "docs/pages/SUMMARY.md").replace("[Uart]", "[UART driver]");
    put(root, "docs/pages/SUMMARY.md", &summary);

    let report = mirror(root, false);
    assert!(report.changes.is_empty(), "{report:#?}");
    assert_eq!(get(root, "docs/pages/architecture/uart.md"), edited);
    assert_eq!(get(root, "docs/pages/SUMMARY.md"), summary);
}

#[test]
fn a_new_module_is_nested_under_its_parent() {
    let dir = sample();
    let root = dir.path();
    mirror(root, false);
    put(
        root,
        "src/link/crc/mod.rs",
        "#![doc = include_str!(\"README.md\")]\n",
    );
    put(root, "src/link/crc/README.md", "Checksums.\n");
    put(
        root,
        "src/adc/mod.rs",
        "#![doc = include_str!(\"README.md\")]\n",
    );
    put(root, "src/adc/README.md", "The ADC.\n");

    let report = mirror(root, false);
    assert_eq!(
        report.changes,
        [
            "created docs/pages/architecture/adc.md",
            "created docs/pages/architecture/link/crc.md",
            "listed architecture/adc.md in docs/pages/SUMMARY.md",
            "listed architecture/link/crc.md in docs/pages/SUMMARY.md",
        ]
    );
    assert!(get(root, "docs/pages/SUMMARY.md").ends_with(
        "# Architecture\n\n- [Adc](architecture/adc.md)\n- [Gpio](architecture/gpio.md)\n\
         - [Link](architecture/link.md)\n  - [Crc](architecture/link/crc.md)\n  \
         - [Frame](architecture/link/frame.md)\n- [Uart](architecture/uart.md)\n"
    ));
}

#[test]
fn a_parent_that_gets_a_readme_later_takes_its_children_under_it() {
    let dir = sample();
    let root = dir.path();
    // link/frame/deep is listed under link/frame; frame then loses its README,
    // so deep falls back under link, then frame gets its README back.
    put(
        root,
        "src/link/frame/deep/mod.rs",
        "#![doc = include_str!(\"README.md\")]\n",
    );
    put(root, "src/link/frame/deep/README.md", "Deep.\n");
    fs::remove_file(root.join("src/link/frame/README.md")).unwrap();
    mirror(root, false);
    assert!(get(root, "docs/pages/SUMMARY.md").contains(
        "- [Link](architecture/link.md)\n  - [Deep](architecture/link/frame/deep.md)\n- [Uart]"
    ));

    put(root, "src/link/frame/README.md", "Frames.\n");
    let report = mirror(root, false);
    assert_eq!(
        report.changes,
        [
            "created docs/pages/architecture/link/frame.md",
            "listed architecture/link/frame.md in docs/pages/SUMMARY.md",
        ]
    );
    assert!(get(root, "docs/pages/SUMMARY.md").contains(
        "- [Link](architecture/link.md)\n  - [Frame](architecture/link/frame.md)\n    \
         - [Deep](architecture/link/frame/deep.md)\n- [Uart]"
    ));
}

#[test]
fn the_sidebar_title_follows_the_chapter_and_edits_around_the_include_stay() {
    let dir = sample();
    let root = dir.path();
    mirror(root, false);
    let edited = "Written before the title.\n\n# UART driver\n\nIntro.\n\n\
                  {{#include ../../../src/uart/README.md}}\n\nWritten after it.\n";
    put(root, "docs/pages/architecture/uart.md", edited);

    let mut check = mirror(root, true);
    assert_eq!(
        check.changes.remove(0),
        "docs/pages/SUMMARY.md: the order, nesting or titles of the chapters do not mirror src"
    );
    mirror(root, false);
    assert!(get(root, "docs/pages/SUMMARY.md").contains("- [UART driver](architecture/uart.md)"));
    assert_eq!(get(root, "docs/pages/architecture/uart.md"), edited);
    assert!(mirror(root, false).changes.is_empty());
}

#[test]
fn hand_written_entries_keep_their_place() {
    let dir = sample();
    let root = dir.path();
    mirror(root, false);
    let summary = get(root, "docs/pages/SUMMARY.md")
        .replace(
            "# Architecture\n\n",
            "# Architecture\n\n- [Overview](architecture/overview.md)\n",
        )
        .replace(
            "- [Uart](architecture/uart.md)\n",
            "- [Uart](architecture/uart.md)\n  - [UART timing](uart-timing.md)\n\n# Appendix\n\n- [Glossary](glossary.md)\n",
        );
    put(root, "docs/pages/SUMMARY.md", &summary);
    put(
        root,
        "docs/pages/architecture/overview.md",
        "# Overview\n\nBy hand.\n",
    );
    // A new module sorts between others; the hand-written entries stay where they were.
    put(
        root,
        "src/hal/mod.rs",
        "#![doc = include_str!(\"README.md\")]\n",
    );
    put(root, "src/hal/README.md", "The HAL.\n");
    mirror(root, false);
    assert_eq!(
        get(root, "docs/pages/SUMMARY.md"),
        "# Summary\n\n[Introduction](intro.md)\n\n# Architecture\n\n\
         - [Overview](architecture/overview.md)\n- [Gpio](architecture/gpio.md)\n\
         - [Hal](architecture/hal.md)\n- [Link](architecture/link.md)\n  \
         - [Frame](architecture/link/frame.md)\n- [Uart](architecture/uart.md)\n  \
         - [UART timing](uart-timing.md)\n\n# Appendix\n\n- [Glossary](glossary.md)\n"
    );
}

#[test]
fn a_removed_module_leaves_a_warning_not_a_deletion() {
    let dir = sample();
    let root = dir.path();
    mirror(root, false);
    fs::remove_dir_all(root.join("src/uart")).unwrap();

    let report = mirror(root, false);
    assert!(root.join("docs/pages/architecture/uart.md").exists());
    assert!(
        report
            .warnings
            .iter()
            .any(|w| w.starts_with("docs/pages/architecture/uart.md: {{#include")),
        "{report:#?}"
    );
    assert!(
        report.changes.contains(
            &"removed architecture/uart.md from docs/pages/SUMMARY.md: its module has no README"
                .to_owned()
        ),
        "{report:#?}"
    );
    assert!(!get(root, "docs/pages/SUMMARY.md").contains("uart"));
}

#[test]
fn a_chapter_without_its_include_is_reported() {
    let dir = sample();
    let root = dir.path();
    put(
        root,
        "docs/pages/architecture/uart.md",
        "# UART\n\nWritten by hand.\n",
    );
    let report = mirror(root, false);
    assert_eq!(
        get(root, "docs/pages/architecture/uart.md"),
        "# UART\n\nWritten by hand.\n"
    );
    assert!(
        report
            .warnings
            .iter()
            .any(|w| w.contains("does not include src/uart/README.md"))
    );
}
