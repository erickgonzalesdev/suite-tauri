# suite-tauri

This repository has moved. New work belongs in [suite](https://github.com/erickgonzalesdev/suite), under `desktop/`. This repository stays in place.

**Desktop apps** — Rust + Tauri 2 + Svelte 5. The interface is plain shadcn-svelte, preset `buFzo9A`, in Geist type and Geist colors. Radius stays square.

lessorg, Northline, trainer, and grid-synth are separate projects in this repository. Each app opens as its own window, with its own local backend and its own data. There is no suite home page. The window manager starts, focuses, and closes those windows.

The shell, interface pieces, license check, and storage stay shared.

## Run one app

From the app project, start a development session:

```
npm install
cd grid-synth
npm run tauri dev
```

The same command starts the other apps from `lessorg`, `northline`, and `trainer`. Each session opens only that app. grid-synth uses interface port `5174` and backend port `8094`. lessorg uses `5171` and `8091`. Northline uses `5172` and `8092`. trainer uses `5173` and `8093`. `SUITE_PORT` overrides the backend port for that process. App data stays in `~/.local/share/suite/<app>`. On first start, existing suite data is copied into that app directory when the new directory is empty. The old `~/.local/share/suite` directory stays in place.

`:` opens the command menu, `f` shows hints, and each app keeps its own vim keys. In grid-synth, `:songs` opens the songs page.

A second app can have its own development session at the same time.

## Install

Packages stay for later. A local install still places one app or all four:

```
cd grid-synth
npm run build
cargo build -p grid-synth-desktop
cd ..
scripts/install.sh grid-synth
scripts/install.sh all
```

An individual install places only that app in `~/.local/bin` and `~/.local/share/applications`. A later `scripts/install.sh lessorg` adds lessorg and leaves grid-synth and its data in place. A full install places the four apps separately.

```
npm test
```

## NixOS

The desktop apps are meant to be built and run on NixOS. The flake provides the Tauri libraries and the Rust and Node toolchains. If flakes are not enabled, pass `--extra-experimental-features "nix-command flakes"`:

```
nix develop
npm install
cd grid-synth
npm run tauri dev
```

Start lessorg, Northline, or trainer the same way from that app's project. A release build enforces the license. A development session keeps the check bypassed.

## License check

Development builds bypass the license check. Set `SUITE_LICENSE_ENFORCE=1` to require `SUITE_LICENSE_KEY` and `KEYGEN_ACCOUNT_ID`. Release builds enforce the check unless `SUITE_DEV=1`. A failed check shows the license reason in that app's window, and `/up` reports the app unavailable.

## Related

- Cloud OS companion: [lesscloud-tauri](https://github.com/erickgonzalesdev/lesscloud-tauri)
- Original vision: [software-suite](https://github.com/erickgonzalesdev/software-suite)

See `CONTEXT.md` for the architectural and design context.
