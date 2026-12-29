//! SVB v2 bytes -> reusable vector scene -> premultiplied RGBA.
//! Static profile only. No XML parser, DOM, browser or JavaScript is involved.
#![forbid(unsafe_code)]
mod decode;
mod geometry;
use anyhow::{ensure, Context, Result};
pub use decode::decode;
pub use tiny_skia::Pixmap;
use tiny_skia::{Color, FillRule, LineCap, LineJoin, Paint, Path, Stroke, Transform};
pub const MAX_FILE: usize = 2 * 1024 * 1024;

#[derive(Clone, Copy)]
struct Style {
    fill: Option<Color>,
    stroke: Option<Color>,
    width: f32,
    rule: FillRule,
    cap: LineCap,
    join: LineJoin,
}
#[derive(Clone)]
struct Layer {
    style: Style,
    path: std::sync::Arc<Path>,
    transform: Transform,
}

/// Decoded paths and presentation data. Cache this for multiple sizes.
pub struct Scene {
    pub width: u32,
    pub height: u32,
    pub title: String,
    pub description: String,
    /// Exact UTF-8 META.generator field, if present.
    pub generator: Option<String>,
    layers: Vec<Layer>,
}
impl Scene {
    pub fn layer_count(&self) -> usize {
        self.layers.len()
    }
    /// Fit inside a square of this side, preserving aspect ratio.
    pub fn render(&self, side: u32) -> Result<Pixmap> {
        ensure!((1..=4096).contains(&side), "side must be 1..4096");
        let scale = side as f32 / self.width.max(self.height) as f32;
        let px = |v: u32| ((v as f32 * scale).round() as u32).max(1);
        let mut pix =
            Pixmap::new(px(self.width), px(self.height)).context("invalid target size")?;
        let root = Transform::from_scale(scale, scale);
        let mut paint = Paint::default();
        for layer in &self.layers {
            let s = layer.style;
            let tx = root.pre_concat(layer.transform);
            if let Some(f) = s.fill {
                paint.set_color(f);
                pix.fill_path(&layer.path, &paint, s.rule, tx, None);
            }
            if let Some(c) = s.stroke.filter(|_| s.width > 0.) {
                paint.set_color(c);
                let stroke = Stroke {
                    width: s.width,
                    line_cap: s.cap,
                    line_join: s.join,
                    ..Default::default()
                };
                pix.stroke_path(&layer.path, &paint, &stroke, tx, None);
            }
        }
        Ok(pix)
    }
}
