# Contributing

A useful bug report includes a small shareable input, the command, expected output, actual output, operating system and Rust version. Remove personal metadata before sharing files. For sensitive reports, use GitHub private vulnerability reporting if available or contact the maintainer privately. Avoid posting sensitive samples publicly.

For a change, fork the project, work on a topic branch and add a focused regression test. Keep the supported subset explicit. Link the relevant SVB specification section and document any difference from the reference codec. Please discuss new format features upstream first.

## Local checks

```sh
cargo fmt --all --check
cargo fmt --manifest-path web/wasm/Cargo.toml --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --release --locked
cargo run --release --locked -- check fixtures
```

For changes to rendering or the browser adapter, run the WebAssembly checks in the README. Include the command, fixture set and toolchain for performance claims.

## Fixtures

The upstream v01–v04 vectors are copied byte for byte from the reference project, including the unsupported gradient. Keep them intact. The other four pairs exercise arcs, non-square output, translated templates, full matrices and a repeated grid. To regenerate those four pairs, use Node 24 with a separate checkout of the upstream encoder.

```sh
git clone https://github.com/kinti/svb.git ../svb-reference
git -C ../svb-reference checkout --detach 60845cdc74212dc783a3e3d96a629da88e21ed63
node fixtures/generate.mjs ../svb-reference
git diff --stat -- fixtures
```

Deflate bytes may differ between zlib builds. Compare decoded images as well. Submissions should be your own work or have compatible licensing and attribution.
