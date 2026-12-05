# Working on archbook

## Build and run

You need a Rust toolchain, 1.88 or later, with rustfmt.

```sh
cargo build
cargo run -- list          # runs the tool from source on archbook itself
cargo install --path .     # installs the `archbook` binary
```

## Tests

```sh
cargo test
```

There are four kinds of tests:

- **Unit tests** are at the bottom of the file they test, in a `tests`
  module. They cover single functions, such as rebuilding `SUMMARY.md` or
  hashing a file.
- **Library tests** in `tests/mirror.rs`, `tests/reviews.rs` and
  `tests/list.rs` build a crate in a temporary folder, call `run`, `review`
  or `list`, and check the report and the files.
- **Command-line tests** in `tests/cmd/` run the built binary with
  [trycmd](https://docs.rs/trycmd). A `.trycmd` file is a session of
  commands with their expected output. When a `.in/` folder sits next to
  it, the session runs in a copy of that crate, and the files left behind
  are compared with the `.out/` folder. A `.toml` file is one command, with
  its expected output in `.stdout` and `.stderr`.
- **The examples in the book and in `README.md`** are tests too.
  `tests/book.rs` runs every `console` block: each line that starts with `$`
  is run, and what it prints has to match the lines below it. A line `? 1`
  right below a command is its exit status when it is not 0, and an empty
  line ends the output of a command. The examples of a chapter tell one
  story in the crate of Getting started, so each block runs in that crate
  as the blocks before it left it; `tests/book.rs` makes the changes to the
  code that the text between the blocks describes. A chapter with examples
  that the test does not list fails it.

When the output of a command changes on purpose, rewrite the expected
output, and read the diff before committing it:

```sh
TRYCMD=overwrite cargo test --test cli
```

The [Command reference](commands.md) includes the help texts from
`tests/cmd/help*.stdout` and `help.stderr`, so the book shows what the
binary prints.

A change in what a command does needs a test. A bug fix needs a test that
fails without the fix.

## Format, lints and doc comments

```sh
cargo fmt
cargo clippy --all-targets
```

Both must be clean.

Every item has a doc comment, private ones included, and every module
starts with a description of what it is for. `cargo clippy` reports an item
without one, because `Cargo.toml` turns that lint on.

The doc comments on the commands and options in `src/main.rs` are the help
texts that `archbook help` prints. Write those for users of the tool.

To read the doc comments as pages, private items included:

```sh
cargo doc --no-deps --document-private-items --open
```

## Decisions

A decision about how archbook works gets a record in `docs/adr`, made with
[adrlog](https://github.com/Eirik2020/adrlog-rs):

```sh
cargo install adrlog
adrlog tag list
adrlog new --no-edit --tags review "Hash only the files that changed"
```

Pass `--agent` when an AI agent made the decision. A decision that replaces
an earlier one uses `--supersedes`; the old record is not edited.

Where a comment or a README explains a choice that a record covers, it
names the record: `See ADR 5.` in a `//` comment, and a link to the
record's page in the book in a doc comment or a README, as in
`[ADR 5](https://eirik2020.github.io/archbook/adr/0005-flag-a-readme-for-review-when-the-code-it-covers-changes.html)`.
`adrlog check` reports a reference to a record that is superseded or does
not exist.

## archbook documents itself

archbook's module folders, `src/modules`, `src/book` and `src/review`, each
have a README that explains how the module works, and the book's
Architecture part mirrors them. The rules of
[Module folders and READMEs](module-readmes.md#what-to-write-in-a-readme)
apply to them.

When you change the code of a module, check its README, and record the
review:

```sh
cargo run -- check
cargo run -- review book
```

When you add a module folder, write its README, then:

```sh
cargo run -- sync
cargo run -- review <path>
```

`cargo run -- check` must pass, and CI runs it.

## This book

The book is in `docs/`, and its chapters are in `docs/src/`. Build it with
[mdBook](https://rust-lang.github.io/mdBook/) 0.5:

```sh
mdbook serve docs --open
```

The book needs adrlog, whose preprocessor adds the records to the Decisions
chapter: `cargo install adrlog`. The output goes to `docs/book`, which git
ignores.

When you change what a command does, update the user guide in the same
change.

The book is published at <https://eirik2020.github.io/archbook/>. Every
push to `main` builds and publishes it again, through the workflow in
`.github/workflows/book.yml`. The same workflow publishes the doc comments,
private items included, at
<https://eirik2020.github.io/archbook/rustdoc/archbook/>. docs.rs builds
the same pages for each release.

## What CI checks

Every push to `main` and every pull request has to pass:

- `cargo fmt --check`, `cargo clippy` with warnings as errors, and
  `cargo test`.
- A build with the oldest supported Rust, the `rust-version` in
  `Cargo.toml`.
- `archbook check` on archbook itself.
- `adrlog check` on the records in `docs/adr`, and on the references to them
  in `src/` and `docs/`.
- `cargo package`, which builds the crate as it would be published.
- A build of the book and of the rustdoc pages, with warnings as errors.
- A link check with [lychee](https://lychee.cli.rs/) of the built book,
  `README.md` and `CHANGELOG.md`. Links to the published book are checked
  against the build, so a link to a record that the same change adds
  counts. Links to other sites are followed, so the check can fail when one
  of those is down. Run it again before you look for a mistake of your own.

## Changelog

`CHANGELOG.md` lists what changed for users in each release, and the book
shows the same file as its last chapter. It is written by hand.

A change that a user of the tool can notice gets a line under
`Unreleased`, in the same change, below one of the headings `Added`,
`Changed`, `Deprecated`, `Removed` or `Fixed`. Changes to the tests, the
workflows or the book alone get no line.

## Making a release

1. In `CHANGELOG.md`, rename `Unreleased` to the new version and today's
   date, put a new empty `Unreleased` section above it, and update the two
   links at the bottom of the file.
2. Raise `version` in `Cargo.toml`, and run `cargo build` so that
   `Cargo.lock` follows.
3. Commit both, and check that `cargo publish --dry-run` passes.
4. Push, and wait for CI to pass.
5. Publish and tag:

   ```sh
   cargo publish
   git tag v0.2.0
   git push origin v0.2.0
   ```

Before 1.0, a change that breaks a command, an option or the format of
`readme-reviews.toml` raises the second number, and everything else raises
the third. A change to how code is hashed flags READMEs in every crate that
uses archbook, so it is a breaking change too.
