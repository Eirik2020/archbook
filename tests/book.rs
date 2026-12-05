//! Runs the examples in the book and in `README.md`.
//!
//! Every `console` code block is an example: a line that starts with `$` is
//! a command, the lines below it are what the command prints, and a line
//! `? <code>` right below the command is its exit status when it is not 0.
//! This test runs the examples with the built binary and compares the
//! output, so that the documentation cannot drift from the tool.
//!
//! [trycmd](https://docs.rs/trycmd) does the running and the comparing. The
//! examples of a chapter follow a story, such as "now someone changes
//! `tx.rs`", so each block runs in a copy of the crate as the blocks before
//! it left it. This test builds those copies: it starts from the crate of
//! the Getting started chapter, runs the commands of each block on it, and
//! makes the changes that the text between the blocks describes.
//!
//! When an example fails, the chapter and the tool disagree: fix whichever
//! of them is wrong.

use std::fs;
use std::path::Path;
use std::process::Command;

/// What a chapter's examples start from.
#[derive(Clone, Copy)]
enum Start {
    /// The crate of Getting started, before archbook has run.
    New,
    /// The same crate after `sync` and `review --all`, and with `tx.rs`
    /// changed since: a README awaits review.
    Changed,
}

/// The files with examples: the path below the repository, where the
/// examples start, and the blocks (counted from 0) before which `tx.rs`
/// changes.
const CHAPTERS: &[(&str, Start, &[usize])] = &[
    ("docs/src/getting-started.md", Start::New, &[2]),
    ("docs/src/reviews.md", Start::Changed, &[]),
    ("README.md", Start::Changed, &[]),
];

/// The crate of Getting started: its files and their text.
const CRATE: &[(&str, &str)] = &[
    (
        "Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    ),
    ("src/lib.rs", "pub mod uart;\n"),
    (
        "src/uart/mod.rs",
        "#![doc = include_str!(\"README.md\")]\n\nmod tx;\n",
    ),
    (
        "src/uart/README.md",
        "Sends bytes over the serial port, one interrupt per byte.\n\n\
         ## Transmitting\n\n`send` puts a byte in the transmit queue.\n",
    ),
    (
        "src/uart/tx.rs",
        "//! The transmit queue.\n\n/// Queues a byte.\npub fn push(_byte: u8) {}\n",
    ),
    (
        "docs/book.toml",
        "[book]\ntitle = \"Demo\"\nsrc = \"src\"\n\n[build]\ncreate-missing = false\n",
    ),
    (
        "docs/src/SUMMARY.md",
        "# Summary\n\n[Introduction](introduction.md)\n",
    ),
    ("docs/src/introduction.md", "# Introduction\n"),
];

/// Changes the code of `tx.rs`, as the chapters describe between examples.
fn change_tx(dir: &Path) {
    let path = dir.join("src/uart/tx.rs");
    let text = fs::read_to_string(&path).unwrap();
    let changed = text.replace(
        "pub fn push(_byte: u8) {}",
        "pub fn push(byte: u8) {\n    let _ = byte;\n}",
    );
    assert_ne!(text, changed, "tx.rs did not change");
    fs::write(path, changed).unwrap();
}

/// Runs `archbook` in `dir`, as an example does, and fails if it cannot run.
fn archbook(dir: &Path, args: &[&str]) {
    let output = Command::new(env!("CARGO_BIN_EXE_archbook"))
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    // `check` exits with 1 when it reports anything; only an error is 2.
    assert!(
        output.status.code().is_some_and(|code| code <= 1),
        "archbook {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Copies the folder `from` to `to`, which must not exist yet.
fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let target = to.join(path.file_name().unwrap());
        if path.is_dir() {
            copy(&path, &target);
        } else {
            fs::copy(&path, &target).unwrap();
        }
    }
}

/// The `console` blocks of a Markdown text, each as its lines, starting at
/// the left margin also when the block is part of a list.
fn examples(text: &str) -> Vec<Vec<String>> {
    let mut blocks = Vec::new();
    // The indentation and the lines of the block that the line is in.
    let mut block: Option<(usize, Vec<String>)> = None;
    for line in text.lines() {
        let trimmed = line.trim_start();
        let indent = line.len() - trimmed.len();
        match &mut block {
            None if trimmed == "```console" => block = Some((indent, Vec::new())),
            None => {}
            Some(_) if trimmed == "```" => blocks.push(block.take().unwrap().1),
            Some((indent, lines)) => {
                lines.push(line.get(*indent..).unwrap_or(trimmed).to_string());
            }
        }
    }
    blocks
}

#[test]
fn the_examples_in_the_book_work() {
    // trycmd can rewrite expected output when this variable says so. Here
    // it would rewrite the copies and report success.
    assert!(
        std::env::var_os("TRYCMD").is_none(),
        "unset TRYCMD: an example that fails is fixed in the chapter by hand"
    );
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));

    // A chapter with examples that is not in the list would never be run.
    for entry in fs::read_dir(root.join("docs/src")).unwrap() {
        let path = entry.unwrap().path();
        let name = format!("docs/src/{}", path.file_name().unwrap().to_string_lossy());
        let listed = CHAPTERS.iter().any(|(chapter, ..)| *chapter == name);
        if path.extension().is_some_and(|ext| ext == "md") && !listed {
            let text = fs::read_to_string(&path).unwrap();
            assert!(
                !text.contains("```console"),
                "{name} has examples: add it to CHAPTERS in tests/book.rs"
            );
        }
    }

    let work = tempfile::tempdir().unwrap();
    for (index, (chapter, start, changes)) in CHAPTERS.iter().enumerate() {
        let blocks = examples(&fs::read_to_string(root.join(chapter)).unwrap());
        assert!(!blocks.is_empty(), "{chapter} has no examples to run");

        // The crate as the examples find it.
        let state = work.path().join(format!("state-{index}"));
        for (file, text) in CRATE {
            let path = state.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        if let Start::Changed = start {
            archbook(&state, &["sync"]);
            archbook(&state, &["review", "--all"]);
            change_tx(&state);
        }

        for (number, block) in blocks.iter().enumerate() {
            if changes.contains(&number) {
                change_tx(&state);
            }
            let commands: Vec<Vec<&str>> = (block.iter())
                .filter_map(|line| line.strip_prefix("$ "))
                .map(|command| command.split_whitespace().collect())
                .collect();
            for command in &commands {
                // trycmd skips a command it does not know, which would pass.
                assert_eq!(
                    command.first(),
                    Some(&"archbook"),
                    "{chapter}: only `archbook` commands can be examples, not {command:?}"
                );
            }

            // The block runs in a copy of the crate as it is now. The empty
            // `.out` folder makes trycmd use that copy, and compare no files.
            let case = work.path().join(format!("{index}-{number}"));
            copy(&state, &case.with_extension("in"));
            fs::create_dir(case.with_extension("out")).unwrap();
            // The empty line at the end stands for the line break after the
            // last line of output.
            let text = format!("```console\n{}\n\n```\n", block.join("\n"));
            fs::write(case.with_extension("md"), text).unwrap();

            // The next block finds the crate as this one leaves it.
            for command in &commands {
                archbook(&state, &command[1..]);
            }
        }
    }

    let cases = trycmd::TestCases::new();
    cases.register_bin("archbook", Path::new(env!("CARGO_BIN_EXE_archbook")));
    cases.case(work.path().join("*.md"));
    cases.run();
}
