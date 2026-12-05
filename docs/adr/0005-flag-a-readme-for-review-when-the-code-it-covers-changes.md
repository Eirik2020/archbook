---
id: 5
title: Flag a README for review when the code it covers changes
status: accepted
date: 2026-12-05
owner: Kaldstrand
decider: Kaldstrand
tags: [review]
links:
  Relates to: 6
---

## Context

A README describes how the code in its folder works. When the code changes,
the README may no longer be true, and nothing says so. Pull requests that
change a module rarely mention its README.

## Decision

We will record, for each README, the code it was last reviewed against, and
flag the README when that code changes.

- A README covers its module file and the `.rs` files directly in its
  folder. A subfolder's files belong to the subfolder's README.
- `archbook review <module>` records that the README was checked against
  the code as it is now, in `readme-reviews.toml` in the book's folder.
- `archbook check` fails while a README is flagged, so CI fails until the
  review is recorded.

## Consequences

- A change to a module's code asks for a look at its README, and the review
  shows in the pull request as a change to `readme-reviews.toml`.
- The flag is a checklist item. archbook cannot tell whether the README is
  right, only whether someone said it was.
- A change in a subfolder does not flag the parent's README, even when it
  changes how the parent works.
