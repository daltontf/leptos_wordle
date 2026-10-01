# Leptos Wordle

A [Wordle](https://www.nytimes.com/games/wordle/index.html) clone built with the [Leptos](https://github.com/leptos-rs/leptos) Rust web framework, server-rendered and hydrated via [Axum](https://github.com/tokio-rs/axum).

## How it plays

- A random five-letter target word is chosen from `resources/target_words.txt` when the page loads.
- Type letters (keyboard or on-screen keys) and press `Enter` to submit a guess.
- Guesses are validated against the combined word list in `resources/legal_guesses.txt` and `resources/target_words.txt`; guesses not on either list are rejected with a "Not in word list" message.
- After each valid guess, letters and the on-screen keyboard are colored:
  - **Correct** — right letter, right position
  - **In word** — right letter, wrong position
  - **Not in word** — letter isn't in the target word
- You have 6 guesses to find the word. A different success message is shown depending on which guess you win on, and the target word is revealed if you run out of guesses.

## Project structure

- `src/app.rs` — all application logic and UI: game state (`AppState`), the on-screen keyboard, guess grid, and keyboard/click input handling.
- `src/lib.rs` — client-side hydration entry point.
- `src/main.rs` — Axum server entry point (SSR).
- `resources/target_words.txt` — possible target (answer) words.
- `resources/legal_guesses.txt` — additional words accepted as valid guesses.
- `style/main.scss` — styling for the board and keyboard.
- `public/` — static assets copied as-is into the site output.

## Prerequisites

This project uses [`cargo-leptos`](https://github.com/akesson/cargo-leptos), which requires Rust nightly, the `wasm32-unknown-unknown` target, and `sass`.

```bash
cargo install cargo-leptos --locked
rustup toolchain install nightly --allow-downgrade
rustup target add wasm32-unknown-unknown
npm install -g sass
```

## Running locally

```bash
cargo leptos watch
```

Then open http://127.0.0.1:3000 in your browser. The app rebuilds and reloads automatically as you edit source files.

## Building for release

```bash
cargo leptos build --release
```

This produces the server binary in `target/release` and the site assets (JS/WASM/CSS) in `target/site`.

## Deploying

After `cargo leptos build --release`, copy the following to your server:

1. The server binary from `target/release`
2. The `target/site` directory (renamed/placed as `site` next to the binary)

```text
leptos_wordle   (server binary)
site/           (static assets)
```

Set the environment variables the server expects, then run the binary:

```sh
export LEPTOS_OUTPUT_NAME="leptos_wordle"
export LEPTOS_SITE_ROOT="site"
export LEPTOS_SITE_PKG_DIR="pkg"
export LEPTOS_SITE_ADDR="127.0.0.1:3000"
export LEPTOS_RELOAD_PORT="3001"
```

## License

This project is released under the Unlicense — see [LICENSE](LICENSE).
