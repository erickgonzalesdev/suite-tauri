# Proposal

## Why

The desktop suite already runs lessorg, Northline, trainer, and grid-synth, but `openspec/specs/` is empty, so later changes have no current-behavior contract to delta against. This change records what the suite does today and keeps the OpenSpec skills in the repo so Cursor can load them.

## What Changes

- Add baseline specs for the desktop shell and the four apps it already provides.
- Keep OpenSpec skills in this repository with project scope, so `/openspec` and the other skill names are available to Cursor from the checkout.
- Record planning constraints in `openspec/config.yaml` that an agent cannot infer from the code alone.
- Leave product behavior unchanged. The Cloud OS panel is not part of this suite, and remote sync stays out until a later change adds it.

## Capabilities

### New Capabilities

- `license`: When the license check is required, bypassed, and what the suite does when it fails.
- `suite-shell`: The desktop window, local backend, path navigation, and vim-style keys and command menu.
- `lessorg`: Outline reading, editing, tags, and the keys that move through it.
- `northline`: Site desk, content, source files, build, and preview.
- `trainer`: Editor and stack drills, key capture, and saved progress.
- `grid-synth`: Pattern editing, instruments, song order, playback, and saved songs.

### Modified Capabilities

- None. The project has no specs yet.

## Impact

- Planning files under `openspec/`.
- Project skill files under `.agents/skills/`, plus `skillsScope: project` in `openspec/config.yaml`.
- No change to the suite window, the local server, or the app interfaces. Existing `cargo test` stays the check that behavior did not move.
