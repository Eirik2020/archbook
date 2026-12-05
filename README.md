# archbook

archbook keeps the architecture documentation of a Rust crate next to its
code. Each module folder holds a `README.md` that explains how the module
works. archbook makes that README a chapter of the project's
[mdBook](https://rust-lang.github.io/mdBook/), keeps the book's table of
contents in step with the folders, and flags a README for review when the
code it describes changes.

```text
src/                              docs/src/
  uart/                             SUMMARY.md       the Architecture part, kept in step
    mod.rs                          architecture/
    README.md        ────────►        uart.md        a title, and an include of the README
  link/                               link.md
    mod.rs                            link/
    README.md        ────────►          frame.md
    frame/
      mod.rs
      README.md      ────────►
```

The module file starts with `#![doc = include_str!("README.md")]`, so the
same README is also the module's page in rustdoc. It is written once, and
read on GitHub, in rustdoc and in the book.

## Why

- **The explanation sits with the code.** Whoever changes a module finds
  its README in the same folder, not in a book somewhere else.
- **The book follows the code.** A new module folder gets a chapter, and the
  book's sidebar nests the chapters the way the folders are, without anyone
  editing `SUMMARY.md`.
- **Documentation that has gone stale is caught.** When the code in a folder
  changes, `archbook check` fails until someone has looked at the README and
  recorded that it still holds. Changes to formatting and comments do not
  count.

## Install

```sh
cargo install archbook
```

archbook needs rustfmt, as `cargo fmt` does. It comes with rustup's default
profile, or `rustup component add rustfmt` adds it.

## Quick start

In a crate whose book is in `docs/`:

```sh
archbook sync            # create the missing chapters, and list them in SUMMARY.md
archbook review --all    # record every README as reviewed against the code as it is
archbook check           # in CI: fails if a chapter is missing or a README awaits review
```

When `check` flags a README, it exits with 1, shown as `? 1`. Read the
README, update it if the code outgrew it, and record the review:

```console
$ archbook check
? 1
review: src/uart/README.md: src/uart/tx.rs changed since its last review; check it, and when it is current run: archbook review uart

$ archbook review uart
reviewed src/uart/README.md: src/uart/tx.rs changed
```

`archbook list` shows every README in the source tree with its state.

## Documentation

- **[The archbook book](https://eirik2020.github.io/archbook/)**: getting
  started, how chapters and reviews work, using it in CI, and a command
  reference. Its Architecture part is archbook's own, mirrored by archbook.
- **[API documentation on docs.rs](https://docs.rs/archbook)**, which
  includes the READMEs of the modules. The same pages for the `main` branch
  are at <https://eirik2020.github.io/archbook/rustdoc/archbook/>.
- **[Changelog](https://github.com/Eirik2020/archbook/blob/main/CHANGELOG.md)**.

## License

Licensed under either of

- Apache License, Version 2.0
  ([LICENSE-APACHE](https://github.com/Eirik2020/archbook/blob/main/LICENSE-APACHE)
  or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license
  ([LICENSE-MIT](https://github.com/Eirik2020/archbook/blob/main/LICENSE-MIT)
  or <https://opensource.org/licenses/MIT>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms or
conditions.
