# Treasure Hunt

A small game written in Rust with [raylib-rs](https://github.com/raylib-rs/raylib-rs). The idea is that there is a treasure is buried somewhere, and you have five digs to find it. Why? Because.

**Play it in the browser:** https://bi3mer.github.io/treasure-hunt/

## How to Run

```sh
cargo run
```

## License

[MIT](LICENSE)

## Web Build

**DISCLOSURE** Claude handled the web build, so the documentation below is from it, not me.

The web version is built and deployed by GitHub Actions ([`.github/workflows/pages.yml`](.github/workflows/pages.yml)) on every push to `main`. The workflow compiles the game to WebAssembly with Emscripten, then publishes `index.html` and the build output to GitHub Pages.

The game keeps the usual raylib loop (`while !rl.window_should_close()`). In the browser, raylib pauses that loop every frame to let the page update, which needs JavaScript Promise Integration (JSPI). The build uses `-sJSPI`, so the game runs only in browsers that support JSPI; other browsers see a message saying so.

To build the web version yourself, install the `wasm32-unknown-emscripten` target with rustup and [Emscripten](https://emscripten.org/docs/getting_started/downloads.html) 5.0.7, then run:

```sh
export EMCC_CFLAGS="-O3 -sUSE_GLFW=3 -sWASM=1 -sJSPI -sGL_ENABLE_GET_PROC_ADDRESS=1"
export BINDGEN_EXTRA_CLANG_ARGS="--sysroot=$EMSDK/upstream/emscripten/cache/sysroot"
cargo build --release --target wasm32-unknown-emscripten
```

Copy `index.html`, `treasure-hunt.js`, and `treasure_hunt.wasm` (from `target/wasm32-unknown-emscripten/release/`) into one folder and serve it over HTTP, for example with `python3 -m http.server`. Opening `index.html` straight from disk does not work, because browsers will not load the `.wasm` file from a `file://` URL.
