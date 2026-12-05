# Module folders and READMEs

## Which folders are modules

archbook walks the source folder, `src/` unless `--src` says otherwise, and
looks for module folders. A folder is a module folder when its module has a
module file in one of the two places Rust looks:

```text
src/                          src/
  uart/                         uart.rs       the module file, next to the folder
    mod.rs    the module file   uart/
    README.md                     README.md
    tx.rs                         tx.rs
```

Both shapes work, and a crate can mix them. With `mod.rs`, the include
names `README.md`; with `uart.rs` next to the folder, it names
`uart/README.md`.

Any other folder, such as `src/bin/` or a folder of templates, is not a
module, and archbook skips it and everything below it.

Every module folder is expected to have a README. A folder without one is
reported, and makes `archbook check` fail:

```text
warning: src/uart/fifo: no README.md, so no chapter
```

So decide per module: a module that needs only a sentence or two of
explanation is a single file with a `//!` comment, and a module that needs
an explanation of how it works is a folder with a README.

## Which files a README covers

A README covers its module file and the `.rs` files directly in its folder.
A file in a subfolder belongs to the subfolder's module:

```text
src/link/
  mod.rs          covered by link/README.md
  README.md
  queue.rs        covered by link/README.md
  frame/
    mod.rs        covered by link/frame/README.md
    README.md
    cobs.rs       covered by link/frame/README.md
```

A child's module file next to its folder, such as `src/link/frame.rs` next
to `src/link/frame/`, belongs to the child too. `archbook list --files`
shows which files each README covers.

These are the files whose changes flag the README; see
[README reviews](reviews.md).

## The README as rustdoc

The module file includes the README as the module's documentation, as its
first line:

```rust,ignore
#![doc = include_str!("README.md")]
```

or, for a module file next to its folder:

```rust,ignore
#![doc = include_str!("uart/README.md")]
```

archbook warns when the include is missing. It looks for this exact text,
so keep the spacing as shown.

## What to write in a README

A README describes the architecture of its module, not its code: what the
part does, how data moves through it, why it is shaped this way, and what
it does not do. How to call a function belongs in that function's doc
comment, where rustdoc shows it next to the signature.

The same text is read in rustdoc, in the book and on GitHub, so it sticks
to what works in all three:

1. **Start with a one-sentence summary, and give it no `#` title.** rustdoc
   shows the first paragraph next to the module's name in lists, and the
   book's chapter supplies the title. Use `##` for sections.
2. **Do not use intra-doc links**, such as ``[`Port`]``, or Rust paths as
   link targets, such as `(crate::port)`. They work in rustdoc, but are
   broken text in the book. Name items in code spans instead; the rustdoc
   page below the README links to them.
3. **Do not use relative links or images.** A relative path resolves from
   a different folder in each of the three places. Use full URLs.
4. **Give every code block a language.** rustdoc compiles a block without
   one as a Rust doctest. Draw diagrams in `text` blocks.
5. **Do not write mdBook's include directive in a README.** The book
   includes the README, and mdBook would then expand the directive.

## Where the rest goes

A crate also has parts that no single folder owns: how the modules fit
together, and the single-file modules. Write those in a chapter of the
book, next to the mirrored ones, such as `architecture/overview.md`.
archbook leaves a chapter it did not make alone, and keeps it where it is
in `SUMMARY.md`.
