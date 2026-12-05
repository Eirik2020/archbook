Flags a module's README for review when the code it covers changes, and
records when it was reviewed.

## Why

A README describes how the code in its folder works. When that code
changes, the README may no longer be true, and nothing else will say so. A
flag makes the question explicit: `archbook check` fails until someone has
looked at the README and recorded that it is current. It is a checklist
item, not a judgement of the text ([ADR 5](https://eirik2020.github.io/archbook/adr/0005-flag-a-readme-for-review-when-the-code-it-covers-changes.html)).

## The record

The reviews are kept in `readme-reviews.toml`, in the book's folder. It
holds one table per module, and in it one hash per source file, keyed by the
file's path below the source folder:

```toml
[uart]
"uart/mod.rs" = "9f2c…"
"uart/rx.rs" = "41d0…"
"uart/tx.rs" = "c7e8…"
```

`archbook review` writes it, and so does `archbook sync` when it drops the
table of a module that no longer has a README. It is meant to be committed,
so that a review shows in the diff of the change that needed it.

A README is in one of three states:

- **never reviewed**: its module has no table;
- **reviewed**: every file's hash matches its table;
- **awaiting review**: a file changed, was added, or was removed since.

## What counts as a change

The hash of a file is meant to change when its code changes, and not when
only its comments or its layout do ([ADR 6](https://eirik2020.github.io/archbook/adr/0006-hash-code-as-rustfmt-formats-it-without-comments.html)). A file is hashed in three
steps:

```text
file.rs --rustfmt--> formatted text --lexer--> tokens --drop doc attributes--> SHA-256
```

1. **rustfmt** formats the file the way `cargo fmt` would: with the crate's
   edition, inherited from the workspace if need be, and with the nearest
   `rustfmt.toml`. It runs in the crate's root, so rustup picks the
   toolchain that the crate's `rust-toolchain.toml` names. `$RUSTFMT`
   chooses another binary, as it does for `cargo fmt`. This step settles
   what the lexer would otherwise see as a change: trailing commas, the
   order of imports, the commas after match arms.
2. **The lexer** of `proc-macro2` splits the result into tokens. It drops
   whitespace and comments, and turns doc comments into `doc` attributes,
   which are then dropped too. So is `#![doc = include_str!("README.md")]`.
3. **SHA-256** of the tokens, written one per word, with a mark on each
   punctuation character that joins the next one, so that `->` and `- >`
   stay different.

Everything else is a change: code, other attributes, and the text of string
literals.

The files of a module are hashed in parallel, one rustfmt process each. A
file that rustfmt cannot parse stops the run with rustfmt's error, before
any file is written.

## Limits

- A rustfmt release that formats some code differently changes the hash of
  that code, and flags its README. A crate that pins its toolchain in
  `rust-toolchain.toml` sees this only when it moves to a new toolchain.
- A change in a subfolder flags only the subfolder's README. When a change
  there also affects how the parent works, the parent's README has to be
  checked without a flag.

## Files

- `record.rs` reads and writes the record file, and compares a module's
  hashes with it.
- `rustfmt.rs` runs rustfmt for a crate, as `cargo fmt` would.
- `tokens.rs` hashes the tokens of a file.
- `mod.rs` holds the states, the flags that `check` reports, and the
  `review` command.
