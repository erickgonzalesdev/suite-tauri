# suite-tauri — Project Context

You are building the **desktop environment / software suite** as a Rust + Tauri 2 + Svelte 5 application.

This is the rewrite of the software-suite vision: an HCI-first, coherent local environment. It is the desktop shell that launches the same apps the Cloud OS panel (`lesscloud-tauri`) manages. Local by default; remote when the user chooses.

## Core Idea

The desktop shell is the local counterpart to the Cloud OS panel. Both can launch the same apps. The backend logic is a shared Rust library:

- On desktop the library runs inside Tauri (or as a sidecar) with SQLite on the local disk.
- On the cloud the same library runs as a long-running service managed by the panel.

The Svelte UI is shared. Interaction, data models, and visual language stay consistent so learning one domain transfers to the others.

## Stack

Based on [tauri2-svelte5-shadcn](https://github.com/alysonhower/tauri2-svelte5-shadcn):

- Tauri 2 for the native desktop shell
- Svelte 5 for the UI
- shadcn-svelte components, adapted to the suite aesthetic
- Rust for core logic, local storage, and system integration
- Embedded SQLite for local app data

## Licensing

Fair Core License (FCL) enforced via Keygen.

- Production and released builds check a license key against Keygen.
- Development, local testing, and experimentation bypass the check by default (via an environment variable, compile-time feature flag, or explicit `--dev` mode). This lets you work without managing keys until you are ready.
- The licensing integration is built in from the start so it can be enabled, tested, or switched on at any time without further architectural changes.

## Philosophy

- HCI-first. Keyboard-primary modal interaction (Vim/Emacs tradition) and keyboard+mouse density (Xerox Cedar / Acme / Engelbart) are both complete. Neither is second-class.
- Coherent ecosystem. Interactions, data models, and visual language remain consistent across domains. Data is inspectable and transferable.
- Information density and clarity. Direct manipulation of data; Tufte where it helps.
- Justification. Every element earns its place.
- You own the machine. Local-first; cloud is optional and explicit.

## Dual interaction model

- Modal keyboard: compositional commands, status line, clear modes.
- Keyboard + mouse: dense, direct, chordable where useful.
- Both paths must be able to complete nearly any task.

## Backend model (shared with Cloud OS)

Rust core library with two entry points:

- **Desktop**: linked into Tauri or started as a sidecar; SQLite local.
- **Cloud**: long-running process managed by the panel; SQLite on a mounted volume.

The desktop shell prefers local. It can also open a remote instance the panel is hosting. Data stays separate until explicit sync is added.

## Domains

Initial and planned domains include the overlapping productivity tools (notes, wiki, contacts, documents) plus the creative suite (music/DAW, video, photo). Creative tools may keep native or WASM engines behind a Rust API; the UI remains Svelte.

## What to avoid

- Treating the desktop and cloud versions as unrelated products
- Forcing a pure SPA model where a simpler server-rendered or local-first path is clearer
- Second-class keyboard or mouse paths
- Locking data into opaque, non-exportable formats

## Decision rule

When in doubt, ask: "Does this keep the interaction model coherent across domains, and can the same app still run under the Cloud OS panel?"

This is the local shell of a single environment that also lives on the server.
