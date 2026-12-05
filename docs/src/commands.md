# Command reference

Run archbook anywhere inside a crate. It finds the crate's root by looking
for the nearest `Cargo.toml` at or above the current folder, and every other
path is relative to that root. Run without a command, it prints its help.

The help texts below are the ones that `archbook help` prints. The tests
compare them with the binary, so they are those of this version.

## Options for every command

| Option | Default | Meaning |
|---|---|---|
| `--root <DIR>` | the nearest folder at or above the current one that holds a `Cargo.toml` | The crate's root. |
| `--src <DIR>` | `src` | The folder to walk, relative to the root. |
| `--book <DIR>` | `docs` | The book's folder, relative to the root. It holds `book.toml` and `readme-reviews.toml`. |
| `--chapter-dir <DIR>` | `architecture` | The folder, in the book's source folder, that holds the mirrored chapters. |

## Exit codes

| Code | Meaning |
|---|---|
| 0 | Done; for `check`, nothing to report. |
| 1 | `check` found something to create, fix or review. |
| 2 | An error, such as no crate, an unreadable file or a wrong argument. |

Changes go to standard output; warnings, `review:` lines and errors go to
standard error.

## archbook

```text
{{#include ../../tests/cmd/help.stderr}}
```

## archbook sync

Creates the missing chapters and rebuilds the mirrored entries in
`SUMMARY.md`, as [The mirrored chapters](chapters.md) describes. It also
prints the warnings and the READMEs awaiting review, and exits with 0 even
when there are some.

```text
{{#include ../../tests/cmd/help-sync.stdout}}
```

## archbook check

Does what `sync` does without writing anything, and reports each change it
would have made. Exits with 1 if it reports anything: a change, a warning,
or a README awaiting review.

```text
{{#include ../../tests/cmd/help-check.stdout}}
```

## archbook review

Records that READMEs were reviewed against their code as it is now; see
[README reviews](reviews.md).

```text
{{#include ../../tests/cmd/help-review.stdout}}
```

## archbook list

Shows the module folders as a tree, with each README and its state:
`reviewed`, `never reviewed` or `awaiting review` with the files that
changed, and `no chapter` if it has no listed chapter. A module folder
without a README shows `no README.md`.

```text
{{#include ../../tests/cmd/help-list.stdout}}
```

For example:

```text
src/
├── link/
│   ├── README.md      reviewed
│   └── frame/
│       └── README.md  reviewed, no chapter
├── nodoc/             no README.md
└── uart/
    └── README.md      awaiting review: tx.rs changed

3 READMEs in 4 module folders: 2 reviewed, 1 awaiting review, 1 without a chapter
```

## archbook completions

Prints a script that makes a shell complete archbook's commands and
options. For example, for bash:

```sh
archbook completions bash > ~/.local/share/bash-completion/completions/archbook
```

```text
{{#include ../../tests/cmd/help-completions.stdout}}
```

## archbook man

Writes a manual page for archbook and one for each command to a folder.

```sh
archbook man ~/.local/share/man/man1
```

```text
{{#include ../../tests/cmd/help-man.stdout}}
```
