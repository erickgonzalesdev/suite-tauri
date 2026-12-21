# Design

## Context

See proposal.md for motivation. The desktop already starts one process per app, selected by `--app`. One Tauri project, one interface bundle, and one Vite server still hold all four apps. That Vite server proxies the API to port 8091, and a page that is not on http falls back to the same port. Northline, trainer, and grid-synth listen on 8092, 8093, and 8094. `separate-desktop-apps` and `command-bar-arrow-selection` are implemented and not archived.

## Goals / Non-Goals

**Goals:**

- Give each app its own Tauri project, with `npm run tauri dev` starting that app.
- Let two of those sessions run at the same time.
- Keep the shell, interface pieces, license check, and storage shared.

**Non-Goals:**

- Install packages, a suite package, or Tauri distribution bundles.
- Separate git repositories.
- A suite home, panel, compositor, or shell.
- Changing the editing behavior inside an app.

## Decisions

### One project folder per app

`lessorg`, `northline`, `trainer`, and `grid-synth` each become a project folder in this repository. Each folder has its own interface, Tauri config, and desktop program. `npm run tauri dev` in that folder starts that app. The program no longer takes `--app`.

Alternative: keep one Tauri project and pass the app name into `tauri dev`. That leaves one product, one dev URL, and one proxy, which is the problem this change removes.

Alternative: one git repository per app. That matches a finished standalone app, and it splits the shared shell across repositories while the apps are still being prototyped.

### Each session has its own ports

Each app keeps the backend port it already uses: lessorg 8091, Northline 8092, trainer 8093, grid-synth 8094. Each app also gets its own Vite port, so two development sessions do not share one interface server. The Vite proxy and the development window talk to that app's backend port.

Alternative: keep one Vite port and start only one app at a time. The user asked for separate apps, and a second session should be able to run beside the first.

### Shared code stays in this repository

The vim shell, shadcn components, license check, and Rust storage stay shared. Each app project depends on those. An app project contains that app's pages and the small entry that opens them. The old single suite project goes away as the way to start an app.

Alternative: copy the shell into each project. A shell fix would then have to be repeated four times.

### Packages stay later

This change makes each app a project that can be started and reloaded. Nix packages, a suite package, and `tauri build` bundles are left for when the apps are further along.

## Risks / Trade-offs

- [Four projects can drift] → Shared shell and storage stay in one place, and each app project only owns that app.
- [A development session talks to the wrong backend] → Each project's proxy and window use that app's backend port.
- [The main specs still describe the old suite window] → Archive `command-bar-arrow-selection` and `separate-desktop-apps` before archiving this change. This change's shell delta already describes separate apps and adds the development session.
- [Existing app data is already per app] → Keep those directories. A development session reads the same data the app already uses.

## Migration Plan

Split the current suite project into the four app projects and document `npm run tauri dev` for each one. Keep the per-app data directories. Roll back by restoring the previous single project, which still reads those directories.

## Open Questions

- None. Vite port numbers are an implementation choice, as long as each app has its own.
