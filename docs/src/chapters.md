# The mirrored chapters

`archbook sync` gives each module folder with a README a chapter in the
book, and keeps the chapters' entries in `SUMMARY.md` in step with the
folders. `archbook check` reports what `sync` would do, and changes nothing.

## Where the chapters go

A module's chapter has the module's path below the chapter folder, which is
`architecture/` in the book's source folder unless `--chapter-dir` says
otherwise:

```text
src/link/README.md          docs/src/architecture/link.md
src/link/frame/README.md    docs/src/architecture/link/frame.md
src/uart/README.md          docs/src/architecture/uart.md
```

The book's source folder is read from `[book] src` in `book.toml`, as
mdBook reads it. The book is looked for in `docs/` unless `--book` says
otherwise.

## The chapter is yours

A new chapter holds a title made from the folder's name, and a line that
includes the README:

```markdown
# Frame

\{{#include ../../../../src/link/frame/README.md}}
```

archbook writes a chapter only when it is missing. Once it exists, it is
never changed: rename it, or write text before or after the include, and
archbook keeps all of it. It only checks that the include line is still
there, and warns if it is not:

```text
warning: docs/src/architecture/uart.md: does not include src/uart/README.md; expected the line \{{#include ../../../src/uart/README.md}}
```

## The entries in SUMMARY.md

archbook owns the entries of the mirrored chapters in `SUMMARY.md`, and
rebuilds them on every run, so the sidebar always mirrors `src/`:

- The entries are in order of their paths, each nested under the chapter
  of the nearest module above it that has a README. When a module gets a
  README after its children did, the children move under it.
- An entry's title is its chapter's `# ` heading. Rename a chapter in its
  file, not in `SUMMARY.md`.
- The entry of a module that is gone, or that lost its README, is removed.
  Its chapter file stays; delete or move it by hand.

Everything else in `SUMMARY.md` is left as it was:

- Entries for other chapters, such as a hand-written
  `architecture/overview.md`, stay where they are.
- An entry that you nest under a mirrored one moves with it.
- All other lines, such as part titles and prefix chapters, stay.

The first time, the mirrored entries go after the last top-level entry
that links into the chapter folder, such as the overview. If there is none,
they go in a new part, named after the chapter folder, at the end of the
file. From then on, they stay where they are.

Running `sync` twice in a row changes nothing the second time.

## What sync reports

Each change is one line on standard output:

| Line from `sync` | Line from `check` | Meaning |
|---|---|---|
| `created <chapter>` | `missing <chapter>` | A module with a README had no chapter. |
| `listed <entry> in SUMMARY.md` | `unlisted <entry> in SUMMARY.md` | A chapter had no entry. |
| `removed <entry> from SUMMARY.md` | `stale entry <entry> in SUMMARY.md` | An entry's module has no README any more. |
| `updated the order, nesting or titles…` | `…do not mirror src` | The entries were all there, but not as the folders are. |
| `dropped the review record of <module>` | `stale the review record of <module>` | A module with a review record has no README any more. |

Problems that archbook does not fix are warnings, on standard error:

- a module folder has no README;
- a module file does not include its README as rustdoc;
- a chapter does not include its module's README;
- a chapter in the chapter folder includes a file that does not exist,
  usually because its module was moved or removed.

Flagged READMEs follow, on standard error, as `review:` lines; see
[README reviews](reviews.md). `sync` exits with 0 even when there are
warnings or flags. `check` exits with 1 if it reports anything at all.

## Using it with mdbook serve

mdBook creates any chapter that `SUMMARY.md` lists but that does not exist,
as a file holding only its title. While `mdbook serve` runs, a chapter you
delete comes straight back as a bare title, and archbook then keeps it,
because it exists. Turn that off in `book.toml`:

```toml
[build]
create-missing = false
```

mdBook then reports a missing chapter as an error instead, until archbook
creates it. Adding a module needs nothing more: archbook writes a chapter
before it lists it in `SUMMARY.md`.

To have `mdbook serve` rebuild the book when a README changes, add the
source folder to the folders it watches:

```toml
[build]
extra-watch-dirs = ["../src"]
```
