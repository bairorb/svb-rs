use super::decode::Reader;
use anyhow::{bail, ensure, Context, Result};
use tiny_skia::{Path, PathBuilder, Rect};

impl Reader<'_> {
    pub(crate) fn point(&mut self, pen: &mut (i64, i64)) -> Result<(f32, f32)> {
        pen.0 = pen.0.checked_add(self.int()?).context("X overflow")?;
        pen.1 = pen.1.checked_add(self.int()?).context("Y overflow")?;
        Ok((self.fixed(pen.0)?, self.fixed(pen.1)?))
    }
    pub(crate) fn geometry(&mut self, kind: u8, budget: &mut usize) -> Result<Path> {
        let mut pb = PathBuilder::new();
        let mut pen = (0, 0);
        match kind {
            1 => {
                let rect = Rect::from_xywh(self.pos()?, self.pos()?, self.size()?, self.size()?)
                    .context("bad rectangle")?;
                ensure!(
                    self.size()? == 0. && self.size()? == 0.,
                    "rounded rectangles unsupported"
                );
                return Ok(PathBuilder::from_rect(rect));
            }
            2 => {
                return PathBuilder::from_circle(self.pos()?, self.pos()?, self.size()?)
                    .context("bad circle")
            }
            3 => {
                let (x, y, u, v) = (self.pos()?, self.pos()?, self.size()?, self.size()?);
                let oval = Rect::from_xywh(x - u, y - v, u * 2., v * 2.).context("bad ellipse")?;
                return PathBuilder::from_oval(oval).context("bad ellipse");
            }
            4 => {
                pb.move_to(self.pos()?, self.pos()?);
                pb.line_to(self.pos()?, self.pos()?)
            }
            5 | 6 => {
                let count = self.count(*budget)?;
                *budget -= count;
                for i in 0..count {
                    let (x, y) = self.point(&mut pen)?;
                    if i == 0 {
                        pb.move_to(x, y)
                    } else {
                        pb.line_to(x, y)
                    }
                }
                if kind == 6 {
                    pb.close()
                }
            }
            7 => {
                // SVB deltas include control points. Close resets the pen to the subpath start.
                let mut start = pen;
                for run in 0..self.count(*budget)? {
                    let packed = self.uint()?;
                    let cmd = packed & 7;
                    let count = packed >> 3;
                    ensure!(count != 0 && count <= *budget as u64, "bad command count");
                    *budget -= count as usize;
                    ensure!(run != 0 || cmd == 0, "path must start with M");
                    for _ in 0..count {
                        match cmd {
                            0 => {
                                let (x, y) = self.point(&mut pen)?;
                                pb.move_to(x, y);
                                start = pen
                            }
                            1 => {
                                let (x, y) = self.point(&mut pen)?;
                                pb.line_to(x, y)
                            }
                            2 => {
                                let (a, b) = self.point(&mut pen)?;
                                let (c, d) = self.point(&mut pen)?;
                                let (x, y) = self.point(&mut pen)?;
                                pb.cubic_to(a, b, c, d, x, y)
                            }
                            3 => {
                                let (a, b) = self.point(&mut pen)?;
                                let (x, y) = self.point(&mut pen)?;
                                pb.quad_to(a, b, x, y)
                            }
                            4 => {
                                let from = kurbo::Point::new(
                                    self.fixed(pen.0)? as f64,
                                    self.fixed(pen.1)? as f64,
                                );
                                let radii =
                                    kurbo::Vec2::new(self.size()? as f64, self.size()? as f64);
                                let x_rotation = (self.int()? as f64).to_radians();
                                let flags = self.byte()?;
                                ensure!(flags < 4, "bad arc flags");
                                let (x, y) = self.point(&mut pen)?;
                                let to = kurbo::Point::new(x as f64, y as f64);
                                let spec = kurbo::SvgArc {
                                    from,
                                    to,
                                    radii,
                                    x_rotation,
                                    large_arc: flags & 1 != 0,
                                    sweep: flags & 2 != 0,
                                };
                                if let Some(arc) = kurbo::Arc::from_svg_arc(&spec) {
                                    ensure!(arc.radii.hypot() < 1e6, "arc exceeds profile");
                                    arc.to_cubic_beziers(0.1, |u, v, p| {
                                        pb.cubic_to(
                                            u.x as f32, u.y as f32, v.x as f32, v.y as f32,
                                            p.x as f32, p.y as f32,
                                        )
                                    });
                                } else if from != to {
                                    pb.line_to(x, y)
                                }
                            }
                            5 => {
                                pb.close();
                                pen = start
                            }
                            _ => bail!("unknown path command {cmd}"),
                        }
                    }
                }
            }
            _ => bail!("unsupported shape type {kind}"),
        }
        pb.finish().context("empty or invalid path")
    }
}
