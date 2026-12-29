# Decode and render benchmark

Run `cargo run --locked --release --example benchmark` at the repository root. All seven inputs are checked in. There is no random generator or network input.

The benchmark decodes and draws each image at a longest side of 160 px, on one CPU thread. It compares svb-rs including DEFLATE to usvg + resvg reading uncompressed SVG, both using tiny-skia. It excludes file I/O, pixel comparisons, PNG encoding, browser startup and GPU work. Both paths start from resident bytes with no scene cache.

After 10 warm-up batches per path, nine rounds alternate which path goes first. Each measurement averages 100 complete seven-image batches. The reported value is the median of the nine batch times for each path.

## Example run

Linux x86-64, Intel Xeon Platinum 8573C, Rust 1.88.0, release profile, resvg 0.45.1. This small corpus emphasizes repeated geometry. The grid alone contains 256 paths. Results will vary with the input mix, machine and system load. This measures two specific implementations and does not predict page load time.

| Path | Median per batch | Range across rounds |
| --- | ---: | ---: |
| svb-rs | 823.2 µs | 780.0–903.6 µs |
| usvg + resvg | 1,353.4 µs | 1,251.5–1,534.6 µs |

Mean absolute error uses premultiplied red, green, blue and alpha channels on a 0–255 scale. A low average can hide local differences. The regression suite separately checks the exact position of both scaled rectangles.

```text
v01-icon: 120 SVB bytes, 255 SVG bytes, RGBA MAE 0.01091
v03-negative: 78 SVB bytes, 186 SVG bytes, RGBA MAE 0.00423
v04-template: 78 SVB bytes, 477 SVG bytes, RGBA MAE 0.00000
offset: 79 SVB bytes, 182 SVG bytes, RGBA MAE 0.00000
mixed: 89 SVB bytes, 287 SVG bytes, RGBA MAE 0.00000
curves: 105 SVB bytes, 311 SVG bytes, RGBA MAE 0.01008
grid: 103 SVB bytes, 7792 SVG bytes, RGBA MAE 0.00000
round 1: 823.2 us SVB, 1275.7 us SVG
round 2: 780.0 us SVB, 1365.8 us SVG
round 3: 857.6 us SVB, 1353.4 us SVG
round 4: 830.8 us SVB, 1358.0 us SVG
round 5: 797.0 us SVB, 1466.4 us SVG
round 6: 903.6 us SVB, 1292.9 us SVG
round 7: 813.2 us SVB, 1342.9 us SVG
round 8: 796.6 us SVB, 1251.5 us SVG
round 9: 857.1 us SVB, 1534.6 us SVG
Median per seven-image batch: 823.2 us SVB, 1353.4 us SVG
```
