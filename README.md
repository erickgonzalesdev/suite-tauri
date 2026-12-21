# suite-tauri

**Desktop apps** — Rust + Tauri 2 + Svelte 5. The interface is plain shadcn-svelte, preset `buFzo9A`, in Geist type and Geist colors. Radius stays square.

Each app opens as its own window, with its own local backend and its own data. There is no suite home page. The window manager starts, focuses, and closes those windows.

## Run one app

```
npm install
npm run build
cargo build -p suite-desktop
SUITE_DEV=1 cargo run -p suite-desktop -- --app grid-synth
```

The grid-synth window starts its backend on `127.0.0.1:8094`. lessorg uses `8091`, Northline uses `8092`, and trainer uses `8093`. `SUITE_PORT` overrides the port for that process. App data stays in `~/.local/share/suite/<app>`. On first start, existing suite data is copied into that app directory when the new directory is empty. The old `~/.local/share/suite` directory stays in place.

`:` opens the command menu, `f` shows hints, and each app keeps its own vim keys. In grid-synth, `:songs` opens the songs page.

## Install

Build once, then install one app or all four:

```
cargo build -p suite-desktop
scripts/install.sh grid-synth
scripts/install.sh all
```

An individual install places only that app in `~/.local/bin` and `~/.local/share/applications`. A later `scripts/install.sh lessorg` adds lessorg and leaves grid-synth and its data in place. A full install places the four apps separately.

For UI work, start that app's backend and `npm run dev`, then open the app path. `cargo run -p suite-desktop -- --app grid-synth` opens the built interface and does not need a browser.

```
npm test
```

## NixOS

The desktop apps are meant to be built and run on NixOS. The flake provides the Tauri libraries and the Rust and Node toolchains. If flakes are not enabled, pass `--extra-experimental-features "nix-command flakes"`:

```
nix develop
npm install
npm run build
cargo build -p suite-desktop
SUITE_DEV=1 cargo run -p suite-desktop -- --app grid-synth
```

A release build enforces the license. `SUITE_DEV=1` keeps the check bypassed for this local test.

## License check

Development builds bypass the license check. Set `SUITE_LICENSE_ENFORCE=1` to require `SUITE_LICENSE_KEY` and `KEYGEN_ACCOUNT_ID`. Release builds enforce the check unless `SUITE_DEV=1`. A failed check shows the license reason in that app's window, and `/up` reports the app unavailable.

## Related

- Cloud OS companion: [lesscloud-tauri](https://github.com/erickgonzalesdev/lesscloud-tauri)
- Original vision: [software-suite](https://github.com/erickgonzalesdev/software-suite)

See `CONTEXT.md` for the architectural and design context.
