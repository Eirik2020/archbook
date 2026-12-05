# Changelog

This file lists what changed for users of `archbook` in each release. The
format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and
the version numbers follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-05

The first release.

### Added

- `archbook sync`, which creates a chapter for each module folder with a
  README, and keeps the chapters' entries in `SUMMARY.md` nested the way the
  folders are.
- `archbook check`, which reports what `sync` would change, the warnings,
  and the READMEs awaiting review, and exits with 1 if there are any.
- README reviews: `archbook review` records that a README was checked
  against its code, in `readme-reviews.toml`. A README whose code changed
  since is flagged. Changes that rustfmt would undo, and changes to
  comments, do not flag it.
- `archbook list`, which shows the module folders as a tree with each
  README's state, and with `--files` the source files each README covers.
- `archbook completions <SHELL>` for completion with Tab, and
  `archbook man <DIR>` for manual pages.

[Unreleased]: https://github.com/Eirik2020/archbook/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Eirik2020/archbook/releases/tag/v0.1.0
