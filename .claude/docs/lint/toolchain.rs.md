## Toolchain

- Stay on stable Rust: no nightly-only language feature and no nightly-only `rustfmt` or `clippy` option. If the
  project pins a toolchain in `rust-toolchain.toml`, use that one; the pin is a stable release at or above
  1.93, the `rust-version` of the `klibs-rules` crate.
- Kotlin's note to ignore warnings about experimental features has no Rust counterpart: stable rustc refuses an
  unstable feature with an error (E0554 for `#![feature]`, E0658 for its use), not a warning, and every warning it
  does print is a finding under `-D warnings`.
