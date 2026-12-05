---
id: 8
title: Follow the clig.dev conventions for commands and exit codes
status: accepted
date: 2026-12-05
owner: Kaldstrand
decider: Kaldstrand
tags: [cli]
---

## Context

archbook runs both by hand and in CI, next to other tools of the same kind,
such as adrlog. The Command Line Interface Guidelines at clig.dev collect
the conventions that users of such tools expect.

## Decision

We will follow those guidelines for the command line:

- Subcommands that are verbs: `sync`, `check`, `review`, `list`, and
  `completions` and `man`. Without a command, archbook prints its help
  instead of doing anything.
- `check` changes nothing and is the step for CI. It exits with 1 when it
  reports anything, as `adrlog check` does.
- An error exits with 2.
- Changes go to standard output; warnings, flags and errors go to standard
  error.
- Options that every command shares are global, and the crate's root is
  found from the current folder.

## Consequences

- archbook behaves like the tools next to it in a CI job.
- `sync` exits with 0 even when it prints warnings or flags; only `check`
  fails on them.
- The completion scripts and manual pages come from the same definitions as
  the help, so they cannot fall behind.
