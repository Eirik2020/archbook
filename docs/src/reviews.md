# README reviews

A README describes how the code in its folder works. When that code
changes, someone should check that the README still holds. archbook keeps a
checklist of it: for each README, the code it was last reviewed against.

## The flag

`sync` and `check` compare each module's code with its record, and flag
each README whose code differs, naming the files:

```text
review: src/uart/README.md: src/uart/tx.rs changed, src/uart/buffer.rs added since its last review; check it, and when it is current run: archbook review uart
```

A README that was never reviewed is flagged too.

`archbook check` exits with 1 while any README is flagged, so with `check`
in CI, a pull request that changes a module's code cannot pass until its
README has been looked at.

## Answering a flag

Read the README. If the change made it wrong or incomplete, fix it. Then
record the review:

```console
$ archbook review uart
reviewed src/uart/README.md: src/uart/tx.rs changed
```

A module can be named the way a shell completes it: `uart`, `src/uart/` and
`src/uart/README.md` are the same module. Several can be given at once, and
`--all` records every README, such as when you start using archbook in a
crate.

A flag is a checklist item, not a judgement of the text. archbook cannot
tell whether the README is right; it only makes sure that someone was asked.

## The record

The reviews are kept in `readme-reviews.toml` in the book's folder: one
table per module, and in it one hash per source file.

```toml
# Written by `archbook review`: the code each module's README was last
# reviewed against. A README whose code no longer matches is flagged until it
# has been reviewed again.

[uart]
"uart/mod.rs" = "69752d10082978425f267691d7eeb4fdcc92b2f5ffeadec45c927b73b16895a2"
"uart/tx.rs" = "b725cf3af5d886f3fdb46708fff519542a5b1e55c08270367636676cc24dce20"
```

Commit it. The change to it shows in the pull request, as a record that the
README was reviewed. `archbook review` writes it, and so does `sync` when it
drops the table of a module that no longer has a README; `check` reports
such a table as stale.

## What counts as a change

These flag a README:

- a change to the code of a file it covers, including attributes and the
  text of string literals;
- a file added to its folder, or removed from it.

These do not:

- **Formatting.** Each file is formatted with rustfmt before it is hashed,
  the way `cargo fmt` would format it, so two versions that rustfmt formats
  the same hash the same: line breaks, indentation, trailing commas, the
  order of imports and the commas after match arms do not count. Anything
  that rustfmt keeps, such as the comma in the one-element tuple `(a,)`,
  does.
- **Comments and doc comments.** The hash covers the tokens of the code, and
  comments are not tokens. Doc comments, and the `#![doc = include_str!(…)]`
  line, are left out too.
- **A change in a subfolder.** It flags the subfolder's README, not the
  parent's. [Module folders and READMEs](module-readmes.md#which-files-a-readme-covers)
  shows which files a README covers.

## rustfmt and toolchains

archbook runs rustfmt as `cargo fmt` would: with the crate's edition, from
its `Cargo.toml` or the workspace's, and with the nearest `rustfmt.toml`. It
runs rustfmt in the crate's root, so if the crate pins a toolchain in
`rust-toolchain.toml`, rustup picks that toolchain's rustfmt. Set `$RUSTFMT`
to use another rustfmt binary.

rustfmt's formatting of stable Rust is stable across releases, so a laptop
and CI with different stable toolchains agree on the hashes. A release that
formats some code differently would flag the READMEs of that code. Pinning
the toolchain keeps that to the change that moves to a new one.

A file that rustfmt cannot parse stops the run with rustfmt's error, before
archbook writes anything.
