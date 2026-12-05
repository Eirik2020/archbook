Keeps the book's architecture part in step with the module folders: one
chapter for each README, listed in `SUMMARY.md` and nested the way the
folders are.

## Chapters

Each module folder with a README gets a chapter at the same path below the
chapter folder, `architecture/` by default:

```text
src/                              docs/src/
  link/README.md         ->         architecture/link.md
  link/frame/README.md   ->         architecture/link/frame.md
  uart/README.md         ->         architecture/uart.md
```

A new chapter holds two things: a `# ` title, and one line with mdBook's
`#include` directive and the path from the chapter's folder to the README.

A chapter is written once, when it is missing, and never again. Its title,
and any text above or below the include, are the author's. A run only
checks that the include line is still there, and warns if it is not, or if
an include in any chapter below the chapter folder names a file that is
gone ([ADR 3](https://eirik2020.github.io/archbook/adr/0003-leave-a-chapter-to-its-author-once-it-exists.html)).

The README is included rather than copied, so the book always shows the
README as it is, and there is nothing to keep in step ([ADR 2](https://eirik2020.github.io/archbook/adr/0002-include-each-module-readme-in-its-chapter-instead-of-copying-it.html)).

## SUMMARY.md

archbook owns the entries of the mirrored chapters in `SUMMARY.md`. An
entry is one of them when it links to `architecture/<path>.md` and either
the module at `<path>` has a README, or the chapter includes a README. The
second case finds the entry of a module that was removed, so that its entry
can be removed too.

Every run rebuilds those entries from the module folders:

- in order of their paths;
- each nested under the nearest module above it that has a README, so a
  folder without one does not leave a gap;
- each titled with the first `# ` heading of its chapter.

The rebuilt entries go where the first of the old ones was. If there were
none, they go after the last top-level entry that links into the chapter
folder, such as an `architecture/overview.md` written by hand, or else in a
new part at the end of the file.

Every other line stays as it was. An entry written by hand that is nested
under a mirrored entry moves with it, and if that entry is gone, it moves
one level up.

Rebuilding, rather than inserting what is missing, is what keeps the nesting
right when a folder gets a README after its children did, and it means a
renamed chapter title shows in the sidebar on the next run. Nobody needs to
edit these entries by hand, so nothing is lost when they are rebuilt
([ADR 4](https://eirik2020.github.io/archbook/adr/0004-rebuild-the-mirrored-entries-of-summary-md-on-every-run.html)).

## Check mode

`archbook check` runs the same steps and writes nothing. Each change it
would have made is reported instead, with a word that says it is missing
rather than done: `missing` for `created`, `unlisted` for `listed`.

## Files

- `summary.rs` reads the lines of `SUMMARY.md` and rebuilds the owned
  entries. It knows nothing about modules or files: it is given the entries
  to own and the tree to put in their place.
- `chapter.rs` knows the text of a chapter: its include line, its title and
  the includes it holds.
- `mod.rs` puts them together: it finds the book's source folder in
  `book.toml`, creates the missing chapters and reports what it did.
