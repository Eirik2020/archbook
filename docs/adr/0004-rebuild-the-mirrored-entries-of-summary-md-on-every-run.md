---
id: 4
title: Rebuild the mirrored entries of SUMMARY.md on every run
status: accepted
date: 2026-12-05
owner: Kaldstrand
decider: Agent
tags: [book]
links:
  Relates to: 3
---

## Context

The book's sidebar should nest the chapters the way the module folders are
nested. Inserting only the missing entries into `SUMMARY.md` leaves the
nesting wrong when a parent module gets a README after its children did,
and keeps an old title after a chapter is renamed. The order of the
mirrored entries carries no meaning that a person would want to keep;
what matters is that the chapters' own text is not overwritten
([ADR 3](https://eirik2020.github.io/archbook/adr/0003-leave-a-chapter-to-its-author-once-it-exists.html)).

## Decision

We will own the entries of the mirrored chapters in `SUMMARY.md`, and
rebuild them on every run: in order of their paths, each nested under the
nearest module above it that has a README, and each titled with its
chapter's heading.

- The tree goes where the first owned entry was.
- Every other line of `SUMMARY.md` stays, and an entry nested under an
  owned one moves with it.
- The entry of a module that is gone is removed.

## Consequences

- The sidebar always mirrors `src/`, and nobody edits the owned entries.
- An order of the mirrored entries chosen by hand is not kept.
- `sync` twice in a row changes nothing the second time.
