# archbook

archbook keeps the architecture documentation of a Rust crate next to its
code, and keeps it honest.

Each module folder holds a `README.md` that explains how the module works:
what it does, how data moves through it, why it is shaped the way it is. The
module file includes that README as the module's rustdoc page. archbook then
does three things with it:

- **It mirrors the folders in the book.** Each README gets a chapter in the
  project's [mdBook](https://rust-lang.github.io/mdBook/), and the book's
  table of contents nests the chapters the way the folders are nested.
- **It flags a README when its code changes.** archbook records the code
  that each README was last reviewed against. When that code changes,
  `archbook check` fails until someone has read the README and recorded that
  it still holds.
- **It shows where the READMEs are.** `archbook list` draws the source tree
  with each README and its state.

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

## Why a README per folder

Documentation that lives away from the code is not read by the person who
changes the code, and so it drifts. Doc comments stay close, but they
describe one item at a time: how to call a function, what a type holds. The
question of how a part works as a whole, such as how a UART driver moves a
byte from a buffer to the wire, has no item to hang on.

A README in the module's folder answers that question where the code is. The
same file is the module's page in rustdoc, a chapter of the book, and what
GitHub shows when someone opens the folder. It is written once.

What archbook adds is the upkeep. Without a tool, a new module's README is
not in the book until someone remembers to add it, and a README whose code
has changed under it stays as it was until someone notices it is wrong.

## Where to go next

- [Getting started](getting-started.md) sets up a crate from nothing.
- [Module folders and READMEs](module-readmes.md) says which folders get a
  README, and what to write in it.
- [The mirrored chapters](chapters.md) and [README reviews](reviews.md)
  explain the two things archbook keeps up.
- [Using archbook in CI](ci.md) makes the checks part of every pull
  request.
- The [Architecture](architecture/overview.md) part documents archbook
  itself, the way it documents any crate: its chapters are the READMEs of
  archbook's own module folders.
- The [Decisions](adr.md) part records why archbook works the way it does,
  with [adrlog](https://github.com/Eirik2020/adrlog-rs).
- The API documentation of the library is on
  [docs.rs](https://docs.rs/archbook), and for the `main` branch
  [next to this book](https://eirik2020.github.io/archbook/rustdoc/archbook/).
