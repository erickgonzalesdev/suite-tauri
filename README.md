# suite-tauri

**Desktop environment / software suite** — Rust + Tauri 2 + Svelte 5 rewrite. The interface is built on [tauri2-svelte5-shadcn](https://github.com/alysonhower/tauri2-svelte5-shadcn), with shadcn-svelte components.

The suite is a desktop application. It opens in its own window and keeps local data on this machine. Notes are the first domain. The same notes app can later run under the Cloud OS panel; the desktop window is the suite itself.

## Run

```
npm install
npm run build
cargo run -p suite-desktop
```

The window starts its own local backend on `127.0.0.1:8091`. Notes are stored in `~/.local/share/suite/suite.sqlite`, and each note is also written as Markdown under `~/.local/share/suite/notes`. Set `SUITE_DATA` to keep that directory elsewhere.

For UI work, `npm run tauri dev` opens the same window against the Vite server. `cargo run -p suite-desktop` opens the built interface and does not need a browser.

Keyboard: `j` `k` move, Enter opens, `n` starts a note, `e` edits, `:` opens the command line (`notes`, `new`, `open`, `save`, `delete`, `help`), Ctrl-S saves. The same actions are available with the mouse.

```
npm test
```

## NixOS

The desktop suite is meant to be built and run on NixOS. The flake provides the Tauri libraries and the Rust and Node toolchains. If flakes are not enabled, pass `--extra-experimental-features "nix-command flakes"`:

```
nix develop
npm install
npm run build
SUITE_DEV=1 cargo run -p suite-desktop
```

A release build enforces the license. `SUITE_DEV=1` keeps the check bypassed for this local test. Notes stay in `~/.local/share/suite`.

## License check

Development builds bypass the license check. Set `SUITE_LICENSE_ENFORCE=1` to require `SUITE_LICENSE_KEY` and `KEYGEN_ACCOUNT_ID`. Release builds enforce the check unless `SUITE_DEV=1`.

## Related

- Cloud OS companion: [lesscloud-tauri](https://github.com/erickgonzalesdev/lesscloud-tauri)
- Original vision: [software-suite](https://github.com/erickgonzalesdev/software-suite)

See `CONTEXT.md` for the architectural and design context.
