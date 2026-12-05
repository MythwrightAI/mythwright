# 0005: three.js is the one library the app ships to pages

## Status

proposed

## Date

2026-12-05

## Context

The owner approved three.js for 3D on pages and sites (card 559, extended
by card 910), and sites will lean on other libraries that agents bring.
Nothing leaves the machine unasked (the `offline` gate), and a page's
frame may fetch only from its own way in.

## Decision

three.js, as the client's build copies it (`_app/three/`), is served under
every way in and written beside an exported site whose frames import it,
named by one import map the daemon puts in each page. Anything else a site
uses is the project's own files, kept where the project lists them.

## Reasons

One library the app ships keeps what the app carries small and known;
the project's own files keep every other library under the person's
control, its licence theirs to keep, and nothing fetched from anywhere.

## Alternatives considered

- **A CDN.** Breaks the `offline` rule, and a frame's policy refuses it.
- **A package manager the factory runs.** The factory would fetch on the
  person's behalf, which nothing in it does.

## Consequences

Addons that need WebGPU, fetch from a CDN or decode in a worker are not
shipped, and nor is anything that imports one of them. A replacement for
three.js changes the import map and the viewer, and nothing a page says.

## Where it lives

`ui/threeshipped.mjs`, `ui/build.mjs`, `crates/kernel/src/importmap.rs`,
`crates/served/src/three.rs`, `crates/served/src/exported.rs`.
