## Toolchain

- Stay on stable Rust: no nightly-only language feature and no nightly-only `rustfmt` or `clippy` option. If the
  project pins a toolchain in `rust-toolchain.toml`, use that one; the pin is a stable release at or above
  1.93, the `rust-version` of the `klibs-rules` crate.
