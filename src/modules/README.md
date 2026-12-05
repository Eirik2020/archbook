Finds the module folders under the source folder: the folders that can have
a README, and so a chapter in the book.

## What counts as a module folder

A folder below `src/` is a module folder when the module it holds has a
module file in one of the two places Rust looks for one:

- `mod.rs` inside the folder, or
- a file with the folder's name next to it, such as `uart.rs` next to
  `uart/`.

Any other folder, such as one that holds only templates or test data, is not
a module. It is skipped, together with everything below it.

The walk goes depth first and sorts by name, so a parent always comes before
its children. Everything that comes later, the chapters, the nesting in
`SUMMARY.md` and the tree of `archbook list`, relies on that order.

## Which files a README covers

A module's README covers its module file and every `.rs` file directly in
its folder. Files in a subfolder belong to that subfolder's module, and so
does a child's module file that sits next to the child's folder
([ADR 5](https://eirik2020.github.io/archbook/adr/0005-flag-a-readme-for-review-when-the-code-it-covers-changes.html)):

```text
src/link/
  mod.rs          link
  README.md       link's README
  queue.rs        link
  frame.rs        link/frame: the module file of the folder next to it
  frame/
    README.md     link/frame's README
    cobs.rs       link/frame
```

This is the set of files that the review hashes, so a change to
`frame/cobs.rs` flags the README of `link/frame` and not the one of `link`.

## The README as rustdoc

A module file includes its README as the module's rustdoc with
`#![doc = include_str!("README.md")]`, or with the folder's name in front
when the module file sits next to the folder. Whether it does is found by
looking for that exact text in the module file. An include built by a macro,
or written with other spacing, is not seen.

## A chapter's title

A new chapter's title is made from the folder's name: underscores become
spaces, and the first letter is upper case, so `pin_mux` becomes `Pin mux`.
The title is only a starting point. Once the chapter exists, its own heading
is used.

## What it does not do

It does not parse Rust. It does not follow `mod` declarations or `#[path]`
attributes, so a module folder that no `mod` declares still counts, and a
module whose file is somewhere else is not found.
