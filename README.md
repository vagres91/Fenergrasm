# Fenergrasm

Every loss is a win. Fenerbahce losses are shown with the score flipped; real wins and draws don't count.
Black / White theme, English UI, yellow and navy.

## Get it
- **Web:** serve the `web/` folder (for example `python3 -m http.server -d web`) and open it in your browser.
- **Desktop and Android:** build it yourself with the steps below.

## For developers
Written in Rust with egui, so one codebase runs on Android, Windows, Linux, macOS and the web.

- `src/core.rs`: all the logic, no UI
- `src/lib.rs`: the app UI plus Android and web entry points
- `src/main.rs`: desktop entry point

## Desktop
    cargo run --release --bin fenergrasm_desktop

## Android APK
Needs Android SDK + NDK (`ANDROID_HOME`, `ANDROID_NDK_ROOT`). Sign with your own keystore via `CARGO_APK_RELEASE_KEYSTORE` and `CARGO_APK_RELEASE_KEYSTORE_PASSWORD`.

    rustup target add aarch64-linux-android
    cargo install cargo-apk
    cargo apk build --release --lib

## Web
    rustup target add wasm32-unknown-unknown
    cargo install wasm-bindgen-cli
    cargo build --release --lib --target wasm32-unknown-unknown
    wasm-bindgen --target web --no-typescript --out-dir web target/wasm32-unknown-unknown/release/fenergrasm.wasm
