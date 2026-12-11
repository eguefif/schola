# Tauri + Vanilla

This template should help get you started developing with Tauri in vanilla HTML, CSS and Javascript.

## Recommended IDE Setup

- [VS Code](https://code.visualstudio.com/) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)

## Phoenix backend

The window shows the Phoenix app from `../phx_schola`. On launch, Tauri starts
the server on a free port on `127.0.0.1`, shows a "Starting…" page until it
answers, then loads it. The server is stopped when the app quits
(`src-tauri/src/phoenix.rs`).

- **Dev** (`cargo tauri dev`): runs `mix phx.server` in `../phx_schola`, so
  `mix` must be on your `PATH` and `mix setup` must have been run once.
- **Release** (`cargo tauri build`): runs a bundled `mix release`. The database
  (`phx_schola.db`) and a generated `SECRET_KEY_BASE` live in the app data
  directory, and migrations run on every launch. To bundle it:

  ```sh
  cd ../phx_schola
  MIX_ENV=prod mix assets.deploy
  MIX_ENV=prod mix release --overwrite
  ```

  Then add the release to `bundle.resources` in `src-tauri/tauri.conf.json`:

  ```json
  "resources": { "../../phx_schola/_build/prod/rel/phx_schola/": "phx_schola/" }
  ```
