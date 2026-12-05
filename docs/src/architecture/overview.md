# Overview

archbook documents itself the way it documents any crate. The chapters
after this one are the READMEs of its module folders, mirrored by archbook,
and each one is also that module's page in the
[rustdoc of archbook](https://eirik2020.github.io/archbook/rustdoc/archbook/).
This chapter covers what no single folder owns: how the parts fit
together, and the modules that are single files.

## The parts

```text
src/
  main.rs        the command line
  lib.rs         the commands as functions, and the crate they work on
  files.rs       reading, writing and relative paths
  list.rs        the tree of `archbook list`
  modules/       finding the module folders                 (README)
  book/          chapters and SUMMARY.md                     (README)
  review/        hashing code, and the review record         (README)
```

The parts depend on each other in one direction:

- `modules` knows about the source folder only. It uses none of the others.
- `book` and `review` each use `modules`, and not each other. `book`
  knows nothing about hashes, and `review` nothing about chapters.
- `list` uses `book` and `review` to show the state of each README.
- `lib.rs` uses all of them, and `main.rs` uses only `lib.rs`.

## The command line

`main.rs` defines the commands and options with
[clap](https://docs.rs/clap). Their doc comments are the help texts that
`archbook help` prints. It turns the options into an `Options` value, calls
one function of the library, and prints the result: changes to standard
output, warnings and flags to standard error. It decides the exit code: 0,
1 when `check` found anything, and 2 for an error.

`completions` and `man` are generated from the same definitions, by
`clap_complete` and `clap_mangen`, so they cannot fall behind the commands.

## The library

`lib.rs` holds the public interface: `Options`, `Report`, `Error`, and one
function per command, `run`, `review` and `list`. Each function starts by
opening a `Project`: the crate's root, its source folder, and the module
folders that `modules` found in it. The modules are found once per command
and passed to the parts that need them.

`run`, which is `sync` and `check`, goes in this order:

1. `review` hashes every module's code and compares it with the record.
   Nothing has been written yet, so a file that rustfmt cannot format stops
   the run with nothing changed.
2. `book` creates the missing chapters, rebuilds the mirrored entries in
   `SUMMARY.md`, and collects the warnings.
3. `review` drops the record of any module that no longer has a README.

Each step adds lines to the `Report`. In check mode, the steps decide the
same things and write nothing.

## Errors

An `Error` holds one message, which names the file or command that failed
and, where it can, says what to do. archbook does not try to go on after an
error: every command either does all it was asked, or stops with an
error and exit code 2.

## The single-file modules

- `files.rs` reads and writes files with errors that name them, and makes
  the relative paths that include lines and messages use.
- `list.rs` draws the tree of `archbook list`. It walks the source folder a
  second time to find the `.rs` files to show, and takes the states of the
  READMEs from `review` and whether each has a chapter from `book`.
