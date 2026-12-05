---
id: 2
title: Include each module README in its chapter instead of copying it
status: accepted
date: 2026-12-05
owner: Kaldstrand
decider: Kaldstrand
tags: [book]
---

## Context

Each module folder has a `README.md` that explains how the module works,
and the module file makes it the module's rustdoc page. The same text
belongs in the project's book. A copy in the book would have to be kept in
step with the README, and would drift from it.

## Decision

We will give each module README a chapter that includes it with mdBook's
`#include` directive, at the module's path below `architecture/` in the
book's source folder. The chapter holds a title and the include line.

## Consequences

- The README is written once, and the book, rustdoc and GitHub show the same
  text.
- A README has to read well in all three places, so it follows rules that
  they all allow: no `#` title, no intra-doc links, no relative links, and
  a language on every code block.
- Moving or removing a module leaves an include that names a missing file.
  archbook warns about it, and the chapter is moved or deleted by hand.
