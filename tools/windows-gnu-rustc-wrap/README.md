# rustc wrapper for Windows GNU toolchains without dlltool

Not part of Writiq. A local build aid used when building the WebAssembly engine on a Windows
machine whose Rust toolchain is `x86_64-pc-windows-gnu` without a full MinGW (no `dlltool`).
Build scripts compile `getrandom` for the host, and its default Windows backend links through
`raw-dylib`, which needs `dlltool`. This wrapper adds `--cfg getrandom_backend="windows_legacy"`
for host builds of `getrandom` only (it links `advapi32` instead). WebAssembly builds are untouched.

```
cargo build --release --manifest-path tools/windows-gnu-rustc-wrap/Cargo.toml
$env:RUSTC_WRAPPER = "<repo>\tools\windows-gnu-rustc-wrap\target\release\rustc-wrap.exe"
pnpm wasm
```

The MSVC toolchain or a full MinGW installation doesn't need it. CI doesn't use it. It does not
help the Windows desktop crate, whose other dependencies (windows-sys, parking_lot_core) also
need `dlltool`; build that with MSVC or in CI.
