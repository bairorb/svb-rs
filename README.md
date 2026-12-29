# svb-rs

An independent Rust decoder and CPU rasterizer for a **static subset of Scalable Vector Binary v2**. It reads SVB bytes into a reusable scene and draws directly to pixels with tiny-skia. Includes a CLI, a WebAssembly adapter and a local demo.

[SVB](https://github.com/kinti/svb) is designed by Jesús Quintana. His project maintains the [specification](https://github.com/kinti/svb/blob/main/SPEC.md) and reference codec. For SVG → SVB encoding, use the upstream encoder.

## Try it

Tested with Rust 1.88. Run from the repository root.

```sh
git clone https://github.com/bairorb/svb-rs.git
cd svb-rs
cargo run --locked --release -- info fixtures/v01-icon.svb
cargo run --locked --release -- render fixtures/curves.svb curves.png 512
cargo run --locked --release -- check fixtures
```

The renderer preserves aspect ratio. The size sets the longest side in pixels. Use a new output path for each PNG. The CLI refuses to overwrite files. The check command recursively decodes files with the .svb extension.

## Use from Rust

Add the repository as a Git dependency with `cargo add svb-rs --git https://github.com/bairorb/svb-rs`. Commit your lockfile for reproducible builds.

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = std::fs::read("fixtures/v01-icon.svb")?;
    let scene = svb_rs::decode(&bytes)?;
    println!("{} ({} layers)", scene.title, scene.layer_count());
    let thumbnail = scene.render(128)?;
    let png = scene.render(512)?.encode_png()?;
    println!("{} RGBA bytes, {} PNG bytes", thumbnail.data().len(), png.len());
    Ok(())
}
```

The native pixmap stores premultiplied RGBA. Global title, description and the optional generator string are available on the scene. Use these to provide accessible text alongside a rendered image.

## Run the local demo

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --locked --manifest-path web/wasm/Cargo.toml --target wasm32-unknown-unknown
node web/test.mjs
python3 -m http.server 8000 --bind 127.0.0.1
```

Open [localhost:8000/web/](http://localhost:8000/web/) to switch between the seven examples and save PNGs. The [ES module](web/svb.mjs) accepts compiled WASM bytes and returns a synchronous renderer. It copies each result to straight RGBA for Canvas, including non-square images. Reuse one instance per worker.

## Compatibility

| Feature | Status |
| --- | --- |
| v2 raw and raw-DEFLATE payloads | Supported |
| Solid RGB/RGBA fills and strokes, winding rules, inline and shared styles | Supported |
| Rectangles, circles, ellipses, lines, polylines, polygons and paths | Supported, except rounded rectangles |
| Curves, elliptical arcs, affine transforms | Supported with floating-point approximations |
| Flat DEF templates | Translation deltas and full matrices, in reference codec order |
| Gradients, dashes, per-element labels | Unsupported |
| v1 and v3 grammar, text, masks, patterns, animation, rotation instances | Unsupported |

The instance layout follows the [reference encoder](https://github.com/kinti/svb/blob/60845cdc74212dc783a3e3d96a629da88e21ed63/src/encoder.js#L1101-L1125). It writes the template ID before the kind byte. Translation offsets accumulate from zero across translated instances. Full matrices leave that accumulator unchanged. See [the mixed-transform fixture](fixtures/mixed.svg).

### Input limits

This is an early implementation for controlled inputs. It has not been audited. Isolate untrusted files in a process with memory and time limits. Unknown chunk types are skipped. A successful decode does not establish full format conformance.

- 2 MiB input, 4 MiB inflated payload, nonzero canvas dimensions up to 16,384, longest output side 1–4,096 px.
- 4,096 output layers, 65,536 path commands and polygon/polyline points combined, 262,144 expanded instance path verbs.
- Some otherwise valid files also exceed the coordinate, transform, scale, string or style limits in [decode.rs](src/decode.rs).

## Tests and measurements

```sh
cargo test --locked --release
cargo run --locked --release --example benchmark
```

The tests compare rendered pixels to resvg at three sizes. [Benchmark notes](BENCHMARKS.md) give the input set, timings and limitations. [Contributing](CONTRIBUTING.md) covers regression cases and fixture generation.

## License and credits

[MIT](LICENSE). The upstream v01–v04 test vectors and their SVG sources come from [kinti/svb](https://github.com/kinti/svb/tree/60845cdc74212dc783a3e3d96a629da88e21ed63/vectors) under [Jesús Quintana's MIT license](SVB-LICENSE). The gradient case lives in tests/unsupported. See also [runtime dependency notices](THIRD-PARTY.txt).
