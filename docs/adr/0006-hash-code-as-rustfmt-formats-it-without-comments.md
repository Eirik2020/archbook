---
id: 6
title: Hash code as rustfmt formats it, without comments
status: accepted
date: 2026-12-05
owner: Kaldstrand
decider: Agent
tags: [review]
links:
  Relates to: 5
---

## Context

A README is flagged when the code it covers changes
([ADR 5](https://eirik2020.github.io/archbook/adr/0005-flag-a-readme-for-review-when-the-code-it-covers-changes.html)).
A flag for a change that does not touch the code, such as reformatting or a
new comment, teaches people to record reviews without reading. Hashing the
tokens of a file leaves out whitespace and comments, but still sees what
rustfmt changes in the tokens: trailing commas, the order of imports, the
commas after match arms.

## Decision

We will hash a file as rustfmt formats it. archbook runs rustfmt the way
`cargo fmt` would, with the crate's edition and its `rustfmt.toml`, in the
crate's root so that a pinned toolchain is used. It hashes the tokens of the
result with SHA-256, leaving out comments and doc comments.

## Consequences

- Formatting and comments never flag a README; a change to the code does.
- archbook needs rustfmt, as `cargo fmt` does.
- A rustfmt release that formats some code differently flags the READMEs of
  that code. Pinning the toolchain limits this to the change that moves to
  a new one.
- A file that rustfmt cannot parse stops the run with rustfmt's error.
