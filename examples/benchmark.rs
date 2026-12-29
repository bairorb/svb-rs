//! Compare end-to-end CPU decode + rasterization with resident inputs.
use anyhow::Result;
use resvg::usvg;
use std::{hint::black_box, time::Instant};
use svb_rs::Pixmap;
use tiny_skia::Transform;

const SIDE: u32 = 160;
const REPEATS: usize = 100;
const ROUNDS: usize = 9;

fn svg(bytes: &[u8]) -> Result<Pixmap> {
    let tree = usvg::Tree::from_data(bytes, &Default::default())?;
    let size = tree.size();
    let scale = SIDE as f32 / size.width().max(size.height());
    let mut image = Pixmap::new(
        (size.width() * scale).round() as u32,
        (size.height() * scale).round() as u32,
    )
    .unwrap();
    resvg::render(
        &tree,
        Transform::from_scale(scale, scale),
        &mut image.as_mut(),
    );
    Ok(image)
}

fn time_batch(batch: &impl Fn() -> Result<()>) -> Result<f64> {
    let start = Instant::now();
    for _ in 0..REPEATS {
        batch()?;
    }
    Ok(start.elapsed().as_secs_f64() * 1e6 / REPEATS as f64)
}

fn main() -> Result<()> {
    let names = [
        "v01-icon",
        "v03-negative",
        "v04-template",
        "offset",
        "mixed",
        "curves",
        "grid",
    ];
    let read = |name: &str, ext: &str| std::fs::read(format!("fixtures/{name}.{ext}"));
    let mut inputs = Vec::new();
    for name in names {
        let (bin, xml) = (read(name, "svb")?, read(name, "svg")?);
        let a = svb_rs::decode(&bin)?.render(SIDE)?;
        let b = svg(&xml)?;
        assert_eq!((a.width(), a.height()), (b.width(), b.height()));
        let error = a
            .data()
            .iter()
            .zip(b.data())
            .map(|(x, y)| x.abs_diff(*y) as u64)
            .sum::<u64>();
        println!(
            "{name}: {} SVB bytes, {} SVG bytes, RGBA MAE {:.5}",
            bin.len(),
            xml.len(),
            error as f64 / a.data().len() as f64
        );
        inputs.push((bin, xml));
    }
    let binary = || -> Result<()> {
        for (bin, _) in &inputs {
            black_box(svb_rs::decode(black_box(bin))?.render(SIDE)?);
        }
        Ok(())
    };
    let xml = || -> Result<()> {
        for (_, src) in &inputs {
            black_box(svg(black_box(src))?);
        }
        Ok(())
    };
    for _ in 0..10 {
        binary()?;
        xml()?;
    }
    let (mut a, mut b) = (Vec::new(), Vec::new());
    for i in 0..ROUNDS {
        if i % 2 == 0 {
            a.push(time_batch(&binary)?);
            b.push(time_batch(&xml)?);
        } else {
            b.push(time_batch(&xml)?);
            a.push(time_batch(&binary)?);
        }
        println!("round {}: {:.1} us SVB, {:.1} us SVG", i + 1, a[i], b[i]);
    }
    a.sort_by(f64::total_cmp);
    b.sort_by(f64::total_cmp);
    println!(
        "Median per seven-image batch: {:.1} us SVB, {:.1} us SVG",
        a[ROUNDS / 2],
        b[ROUNDS / 2]
    );
    Ok(())
}
