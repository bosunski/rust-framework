# JavaScript Wasm clock repro

This Worker compares Rust's standard-library clocks with the clock implementation from Laravel Rust PR #766. It uses local workerd through Miniflare. No Cloudflare account is required.

Use Rust 1.99, Node.js 24, and `worker-build` 0.9.0. With rustup, the toolchain file installs the Wasm target.

```sh
npm ci
cargo install worker-build --version '=0.9.0' --locked
curl -fsSL https://raw.githubusercontent.com/bosunski/rust-framework/6c83e6334efed0297e63be4193dd33193524d1fd/crates/core/src/clock/platform.rs -o clock-platform.rs
LARAVEL_CLOCK_PLATFORM="$PWD/clock-platform.rs" worker-build --release -- --locked
node --test workerd.mjs
```

The original calls to `Instant::now()` and `SystemTime::now()` each return HTTP 500 and log `time not implemented on this platform`. The Laravel implementation returns HTTP 200 after reading both clocks. Its wall clock timestamp falls within the request's start and end times. All three test cases should pass.
