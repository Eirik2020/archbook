---
id: 7
title: Document the private modules, whose READMEs hold the architecture
status: accepted
date: 2026-12-05
owner: Kaldstrand
decider: Agent
tags: [docs]
---

## Context

archbook is a command-line tool with a small library behind it. The
library's modules are private, so that releases can change them freely.
Their READMEs hold the architecture of archbook, and rustdoc leaves private
modules out by default.

## Decision

We will document the private items too: on docs.rs, through
`[package.metadata.docs.rs]` in `Cargo.toml`, and in the rustdoc pages that
the book's workflow publishes next to the book.

The public interface stays small: the options, the report, the error and
one function per command. The command line is the supported interface.

## Consequences

- The module READMEs are pages on docs.rs, next to the public items.
- Readers of docs.rs see items that are not part of the public interface.
  The crate's page says so.
- A change to a private module needs no new major version.
