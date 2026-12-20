# suite-tauri

**Desktop environment / software suite** — Rust + Tauri 2 + Svelte 5 rewrite.

Based on the [tauri2-svelte5-shadcn](https://github.com/alysonhower/tauri2-svelte5-shadcn) boilerplate.

## What this is

The local shell for a coherent software suite. It is the desktop counterpart to the Cloud OS panel. The same apps (notes, wiki, contacts, documents, creative tools, etc.) can run here locally or on a lesscloud instance managed by the panel.

HCI-first: keyboard-primary modal interaction and keyboard+mouse density, both complete. One interaction model, one visual language, shared data formats across domains.

## Stack

- [Tauri 2](https://tauri.app/) — native desktop shell
- [Svelte 5](https://svelte.dev/) — UI (shared with the Cloud OS panel)
- [shadcn-svelte](https://next.shadcn-svelte.com/) — components (adapted to the suite aesthetic)
- Rust — core logic, local storage, system integration
- Embedded SQLite for local app data

## Licensing

Fair Core License (FCL) enforced via [Keygen](https://keygen.sh/).

- Production builds require a valid license key.
- Development and local experimentation bypass licensing by default (environment flag or build feature) so you can test freely without managing keys.
- The licensing path is fully wired and can be enabled or tested at any time.

## Desktop shell responsibilities

- Local launcher for the same apps the panel manages
- Prefer local backend (embedded or sidecar) by default; optionally open a remote instance
- Native windowing, system integration, file dialogs
- Dual interaction model (modal keyboard + direct mouse)
- Path-as-address navigation where it fits; dense, inspectable data views

## Related

- Original vision: [software-suite](https://github.com/erickgonzalesdev/software-suite)
- Cloud OS companion: [lesscloud-tauri](https://github.com/erickgonzalesdev/lesscloud-tauri)
- Template: [tauri2-svelte5-shadcn](https://github.com/alysonhower/tauri2-svelte5-shadcn)

See `CONTEXT.md` for the full architectural and design context.
