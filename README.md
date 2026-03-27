# hcsrecanns-extensions-manager-ui

## Build and run
Install trunk:
```sh
cargo install --locked trunk
```
Install dependencies:
```sh
cargo add reqwest -F json
cargo add serde -F derive
cargo add wasm-bindgen-futures
cargo add web-sys
```

Test with no_auth:
```sh
trunk serve --features no_auth
```