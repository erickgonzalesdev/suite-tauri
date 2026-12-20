# suite-tauri

**Desktop environment / software suite** — Rust + Tauri 2 + Svelte 5 rewrite.

The local shell launches the same kinds of tools the Cloud OS panel manages. Notes are the first local domain. The same interface runs in the browser during development and inside the Tauri window.

## Run

```
npm install
npm run build
cargo run -p suite-server
```

Open http://127.0.0.1:8091. Notes are stored in `data/suite.sqlite`, and each note is also written as Markdown under `data/notes`. Set `SUITE_DATA` to keep that directory elsewhere.

```
cargo run -p suite-server
npm run dev
```

Keyboard: `j` `k` move, Enter opens, `n` starts a note, `e` edits, `:` opens the command line (`notes`, `new`, `open`, `save`, `delete`, `help`), Ctrl-S saves. The same actions are available with the mouse.

```
npm test
```

## License check

Development builds bypass the license check. Set `SUITE_LICENSE_ENFORCE=1` to require `SUITE_LICENSE_KEY` and `KEYGEN_ACCOUNT_ID`. Release builds enforce the check unless `SUITE_DEV=1`.

## Related

- Cloud OS companion: [lesscloud-tauri](https://github.com/erickgonzalesdev/lesscloud-tauri)
- Original vision: [software-suite](https://github.com/erickgonzalesdev/software-suite)

See `CONTEXT.md` for the architectural and design context.
