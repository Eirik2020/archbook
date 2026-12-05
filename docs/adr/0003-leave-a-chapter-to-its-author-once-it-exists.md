---
id: 3
title: Leave a chapter to its author once it exists
status: accepted
date: 2026-12-05
owner: Kaldstrand
decider: Kaldstrand
tags: [book]
links:
  Relates to: 4
---

## Context

archbook creates the chapter of a module when it is missing. People then
change the title of a chapter, or write text before or after the include,
such as a note that only belongs in the book. A tool that rewrites chapters
would lose that text.

## Decision

We will write a chapter only when it is missing, and never change a chapter
that exists. archbook only checks that its include line is still there, and
warns if it is not.

## Consequences

- Everything in a chapter outside the include line is the author's, and
  survives every run.
- The title in the sidebar comes from the chapter's heading, so a chapter
  is renamed in its own file.
- archbook cannot repair a chapter whose include was removed: it warns, and
  a person puts the line back.
- `mdbook serve` must not create a missing chapter as a bare title, or
  archbook would keep it. Books set `create-missing = false`.
