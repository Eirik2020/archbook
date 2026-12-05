# Getting started

This chapter sets up archbook in a crate with one module folder, `uart`,
and follows a change to its code through to a review.

## Install

```sh
cargo install archbook
```

archbook runs rustfmt to hash code, so rustfmt has to be installed. It comes
with rustup's default profile; if it is missing:

```sh
rustup component add rustfmt
```

## A module folder with a README

A module that needs an explanation of how it works is a folder, with its
README next to its code:

```text
src/
  lib.rs           pub mod uart;
  uart/
    mod.rs
    README.md
    tx.rs
```

`src/uart/mod.rs` starts by including the README as the module's rustdoc:

```rust,ignore
#![doc = include_str!("README.md")]

mod tx;
```

`src/uart/README.md` explains how the module works. It has no `#` title,
because the book's chapter gives it one:

```markdown
Sends bytes over the serial port, one interrupt per byte.

## Transmitting

`send` puts a byte in the transmit queue...
```

[Module folders and READMEs](module-readmes.md) says more about what goes in
a README.

## A book

archbook adds to an mdBook that exists. If the crate has none, two files
are enough. `docs/book.toml`:

```toml
[book]
title = "Demo"
src = "src"

[build]
create-missing = false
```

`create-missing = false` stops `mdbook serve` from making empty chapters;
[the mirrored chapters](chapters.md#using-it-with-mdbook-serve) explains
why it matters. Then `docs/src/SUMMARY.md`:

```markdown
# Summary

[Introduction](introduction.md)
```

and a `docs/src/introduction.md` with any text.

## The first run

Run archbook anywhere inside the crate:

```console
$ archbook sync
created docs/src/architecture/uart.md
listed architecture/uart.md in docs/src/SUMMARY.md
review: src/uart/README.md: never reviewed; check it, and when it is current run: archbook review uart
```

The new chapter holds a title made from the folder's name, and an include
of the README:

```markdown
# Uart

\{{#include ../../../src/uart/README.md}}
```

Change the title to `# UART` if you like: archbook never changes a chapter
that exists, and the next run uses the new title in `SUMMARY.md`, which now
has an Architecture part:

```markdown
# Summary

[Introduction](introduction.md)

# Architecture

- [Uart](architecture/uart.md)
```

## Recording the reviews

The README was flagged as never reviewed. Once you have read it, record
that it is current. When you start using archbook in a crate with many
READMEs, `--all` records them all at once:

```console
$ archbook review --all
reviewed src/uart/README.md: first review

$ archbook check
the book mirrors src, and every README is reviewed
```

The review is kept in `docs/readme-reviews.toml`. Commit it together with
the chapters and `SUMMARY.md`.

## A change to the code

Now someone changes `src/uart/tx.rs`. `check` notices, and exits with 1.
The line `? 1` below a command is its exit status, shown when it is not 0:

```console
$ archbook check
? 1
review: src/uart/README.md: src/uart/tx.rs changed since its last review; check it, and when it is current run: archbook review uart
```

Read the README. If the change made it wrong, fix it. Then record the
review:

```console
$ archbook review uart
reviewed src/uart/README.md: src/uart/tx.rs changed
```

A change that rustfmt would undo, or one to comments or doc comments only,
does not flag the README. [README reviews](reviews.md) has the details.

## Seeing the state

`archbook list` draws the module folders with their READMEs, and `--files`
adds the source files each README covers:

```console
$ archbook list --files
src/
├── lib.rs
└── uart/
    ├── README.md  reviewed
    ├── mod.rs
    └── tx.rs

1 README in 1 module folder: 1 reviewed, 0 awaiting review, 0 without a chapter
```

## Next

Add `archbook check` to CI, as [Using archbook in CI](ci.md) shows, so
that a pull request that changes code also answers for its READMEs.
