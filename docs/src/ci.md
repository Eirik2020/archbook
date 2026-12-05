# Using archbook in CI

`archbook check` is the step for CI. It changes nothing, prints what it
found, and exits with:

| Exit code | Meaning |
|---|---|
| 0 | Every chapter exists and is listed, there are no warnings, and every README is reviewed. |
| 1 | `check` found something to create, fix or review. |
| 2 | An error, such as no crate, an unreadable file, or a wrong argument. |

## GitHub Actions

The runners of GitHub Actions come with a stable Rust toolchain and its
rustfmt, so a job needs only to install archbook and run it:

```yaml
name: Architecture docs

on:
  push:
    branches: [main]
  pull_request:

permissions:
  contents: read

jobs:
  archbook:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - name: Install archbook
        run: cargo install archbook --locked
      - name: Check the book and the README reviews
        run: archbook check
```

If the crate pins its toolchain in `rust-toolchain.toml`, install that
toolchain and its rustfmt component first, so that archbook hashes code as
it does on a developer's machine.

## What a failing check asks for

| `check` reports | What to do |
|---|---|
| `missing …`, `unlisted …`, `stale …`, `…do not mirror src` | Run `archbook sync` and commit the result. |
| `review: …` | Read the README, update it if needed, run `archbook review <module>`, and commit `readme-reviews.toml`. |
| `warning: … no README.md` | Write the README, or make the module a single file. |
| `warning: … does not include the README as rustdoc` | Add `#![doc = include_str!("README.md")]` to the module file. |
| `warning: … does not include …; expected the line …` | Put the include line back in the chapter. |
| `warning: … names a file that does not exist` | Move or delete the chapter of a module that was moved or removed. |

## Before committing

Run `archbook sync` before each commit, by habit or in a pre-commit hook,
and CI does not have to find what is quick to fix locally. `sync` creates
and lists the chapters, and prints the READMEs that await review.
