use super::*;
use anyhow::bail;
use flate2::{Decompress, FlushDecompress, Status};

const MAX_PAYLOAD: usize = 4 * 1024 * 1024;
pub(crate) struct Reader<'a> {
    pub data: &'a [u8],
    pub scale: f64,
}
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        ensure!(n <= self.data.len(), "truncated SVB");
        let (a, b) = self.data.split_at(n);
        self.data = b;
        Ok(a)
    }
    pub fn byte(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }
    pub fn uint(&mut self) -> Result<u64> {
        let mut value = 0;
        for i in 0..7 {
            let x = self.byte()?;
            value |= ((x & 127) as u64) << (7 * i);
            if x < 128 {
                return Ok(value);
            }
        }
        bail!("varint too long")
    }
    pub fn count(&mut self, max: usize) -> Result<usize> {
        let n = self.uint()?;
        ensure!(n <= max as u64, "value {n} exceeds limit {max}");
        Ok(n as usize)
    }
    pub fn int(&mut self) -> Result<i64> {
        let v = self.uint()? as i64;
        Ok((v >> 1) ^ -(v & 1))
    }
    pub fn fixed(&self, n: i64) -> Result<f32> {
        let value = n as f64 / self.scale;
        ensure!(value.abs() <= 100000., "coordinate exceeds profile");
        Ok(value as f32)
    }
    pub fn pos(&mut self) -> Result<f32> {
        let n = self.int()?;
        self.fixed(n)
    }
    pub fn size(&mut self) -> Result<f32> {
        let n = self.uint()?;
        self.fixed(n as i64)
    }
    fn text(&mut self) -> Result<String> {
        let n = self.count(65536)?;
        Ok(std::str::from_utf8(self.take(n)?)?.to_owned())
    }
    fn color(&mut self, kind: u8) -> Result<Option<Color>> {
        if kind == 0 {
            return Ok(None);
        }
        ensure!(kind < 3, "gradients not supported");
        Ok(Some(Color::from_rgba8(
            self.byte()?,
            self.byte()?,
            self.byte()?,
            if kind == 2 { self.byte()? } else { 255 },
        )))
    }
    fn matrix(&mut self) -> Result<Transform> {
        let (a, b, c, d) = (self.pos()?, self.pos()?, self.pos()?, self.pos()?);
        ensure!(
            [a, b, c, d].iter().all(|v| v.abs() <= 256.),
            "excessive transform"
        );
        Ok(Transform::from_row(a, b, c, d, self.pos()?, self.pos()?))
    }
    fn layer(&mut self, bits: u8, styles: &[Style], budget: &mut usize) -> Result<Layer> {
        ensure!(
            bits & 192 == 0 && (1..=7).contains(&(bits & 15)),
            "invalid shape or nested instance"
        );
        let style = if bits & 32 != 0 {
            self.style()?
        } else {
            *styles.get(self.count(4095)?).context("missing style")?
        };
        let transform = if bits & 16 != 0 {
            self.matrix()?
        } else {
            Transform::identity()
        };
        Ok(Layer {
            path: self.geometry(bits & 15, budget)?.into(),
            style,
            transform,
        })
    }
    fn style(&mut self) -> Result<Style> {
        let bits = self.byte()?;
        ensure!(bits & 64 == 0, "dash arrays not supported");
        let fill = self.color(bits & 3)?;
        let stroke = self.color((bits >> 2) & 3)?;
        let width = if bits & 16 != 0 { self.size()? } else { 1.0 };
        let cj = if bits & 32 != 0 { self.byte()? } else { 0 };
        let cap = match cj & 15 {
            0 => LineCap::Butt,
            1 => LineCap::Round,
            2 => LineCap::Square,
            _ => bail!("bad cap"),
        };
        let join = match cj >> 4 {
            0 => LineJoin::Miter,
            1 => LineJoin::Round,
            2 => LineJoin::Bevel,
            _ => bail!("bad join"),
        };
        Ok(Style {
            fill,
            stroke,
            width,
            cap,
            join,
            rule: if bits & 128 != 0 {
                FillRule::EvenOdd
            } else {
                FillRule::Winding
            },
        })
    }
}

fn inflate(data: &[u8]) -> Result<Vec<u8>> {
    let mut stream = Decompress::new(false);
    let mut output = Vec::with_capacity(4096);
    loop {
        let mut buf = [0u8; 8192];
        let i = stream.total_in() as usize;
        let start = stream.total_out();
        let state = stream.decompress(&data[i..], &mut buf, FlushDecompress::None)?;
        let written = (stream.total_out() - start) as usize;
        ensure!(output.len() + written <= MAX_PAYLOAD, "payload too large");
        output.extend_from_slice(&buf[..written]);
        if state == Status::StreamEnd {
            ensure!(
                stream.total_in() as usize == data.len(),
                "trailing compressed bytes"
            );
            return Ok(output);
        }
        ensure!(
            written != 0 || stream.total_in() as usize > i,
            "incomplete DEFLATE stream"
        )
    }
}

/// Read one self-contained v2 file. Unsupported visual features fail explicitly.
pub fn decode(bytes: &[u8]) -> Result<Scene> {
    ensure!(bytes.len() <= MAX_FILE, "file too large");
    let mut h = Reader {
        data: bytes,
        scale: 1.,
    };
    ensure!(h.take(3)? == b"SVB", "bad signature");
    ensure!(h.byte()? == 2, "only SVB grammar v2 is supported");
    let flags = h.byte()?;
    ensure!(flags & !0x1b == 0, "unsupported SVB flags {flags:#x}");
    let width = h.count(16384)? as u32;
    let height = h.count(16384)? as u32;
    let scale = h.count(1 << 20)? as f64;
    ensure!(width > 0 && height > 0 && scale > 0., "invalid header");
    let unpacked;
    let data = if flags & 1 != 0 {
        unpacked = inflate(h.data)?;
        &unpacked[..]
    } else {
        h.data
    };
    let mut r = Reader { data, scale };
    let mut chunks = [None; 7];
    while !r.data.is_empty() {
        let tag = r.byte()? as usize;
        let len = r.count(MAX_PAYLOAD)?;
        let blob = r.take(len)?;
        match tag {
            1 | 2 | 3 | 5 | 6 => {
                ensure!(chunks[tag].replace(blob).is_none(), "duplicate chunk {tag}")
            }
            4 | 7 | 8 => bail!("unsupported chunk {tag}"),
            _ => continue,
        }
    }
    ensure!(
        chunks[1].is_some() == (flags & 8 != 0)
            && chunks[3].is_some() == (flags & 2 != 0)
            && chunks[6].is_some() == (flags & 16 != 0),
        "inconsistent flags"
    );
    let mut styles = vec![];
    let mut layers = vec![];
    let mut title = String::new();
    let mut description = String::new();
    let mut generator = None;
    let mut budget = 65536usize;
    let mut templates = std::collections::BTreeMap::<u64, Vec<Layer>>::new();
    for tag in [1, 6, 2, 3, 5] {
        let Some(data) = chunks[tag] else { continue };
        let mut body = Reader { data, scale };
        match tag {
            1 => {
                for _ in 0..body.count(4096)? {
                    styles.push(body.style()?)
                }
            }
            6 => {
                let mut remaining = 4096;
                for _ in 0..body.count(4096)? {
                    let id = body.uint()?;
                    let count = body.count(remaining)?;
                    ensure!(
                        count > 0 && !templates.contains_key(&id),
                        "empty or duplicate template"
                    );
                    remaining -= count;
                    let mut parts = Vec::with_capacity(count);
                    for _ in 0..count {
                        let bits = body.byte()?;
                        parts.push(body.layer(bits, &styles, &mut budget)?);
                    }
                    templates.insert(id, parts);
                }
            }
            2 => {
                // Reference encoder v0.3.0 writes the ID before the kind, and chains
                // translation deltas across all templates in this GEOM chunk.
                let mut offset = (0, 0);
                let mut expanded_verbs = 0usize;
                for _ in 0..body.count(4096)? {
                    let bits = body.byte()?;
                    if bits == 8 {
                        let parts = templates.get(&body.uint()?).context("missing template")?;
                        let tx = match body.byte()? {
                            0 => {
                                let (x, y) = body.point(&mut offset)?;
                                Transform::from_translate(x, y)
                            }
                            1 => body.matrix()?,
                            _ => bail!("unsupported instance kind"),
                        };
                        ensure!(layers.len() + parts.len() <= 4096, "too many layers");
                        for part in parts {
                            expanded_verbs += part.path.len();
                            ensure!(expanded_verbs <= 262144, "instance drawing budget exceeded");
                            let mut layer = part.clone();
                            layer.transform = tx.pre_concat(part.transform);
                            layers.push(layer);
                        }
                    } else {
                        ensure!(layers.len() < 4096, "too many layers");
                        layers.push(body.layer(bits, &styles, &mut budget)?);
                    }
                }
            }
            3 => {
                title = body.text()?;
                description = body.text()?;
                ensure!(body.uint()? == 0, "per-element labels not supported")
            }
            5 => generator = Some(body.text()?),
            _ => unreachable!(),
        }
        ensure!(body.data.is_empty(), "invalid length in chunk {tag}")
    }
    ensure!(!layers.is_empty(), "missing geometry");
    Ok(Scene {
        width,
        height,
        title,
        description,
        generator,
        layers,
    })
}
