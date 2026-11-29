//! The conservative way to show a big TIFF, as QGIS does: not decoded whole.
//! One pass over the file keeps a small overview (at most [`OVERVIEW`]
//! pixels a side) for the views that are zoomed out; zoomed in, the chunks
//! (strips or tiles) under the tiles on screen are read from the file, the
//! last ones read kept up to [`CACHE`] bytes.

use std::collections::HashMap;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context as _, Result, bail};
use parking_lot::Mutex;

use super::{Assembler, ColorType, Pixels, Raw8Layout, Raster, TiffDecoder, decode_parallel, open_tiff};
use crate::util::Progress;

/// The longest side of the overview.
pub const OVERVIEW: u32 = 4096;
/// Decoded chunks kept for the views zoomed in.
pub const CACHE: usize = 256 << 20;

/// A decoded chunk, `w` × `h` pixels.
pub struct Chunk {
    px: Pixels,
    w: u32,
    h: u32,
}

enum Decode {
    /// Our own reader (8-bit samples).
    Raw8(Raw8Layout),
    /// The tiff crate; its decoders are kept to be used again (each reads
    /// the file's tags when opened).
    Tiff { spp: usize, decoders: Mutex<Vec<TiffDecoder>> },
}

pub struct Lazy {
    path: PathBuf,
    /// The overview is 1/`factor` of the image a side (a power of two).
    pub factor: u32,
    pub ow: u32,
    pub oh: u32,
    w: u32,
    h: u32,
    cw: u32,
    ch: u32,
    decode: Decode,
    cache: Mutex<Cache>,
}

#[derive(Default)]
struct Cache {
    chunks: HashMap<u32, (Arc<Chunk>, u64)>,
    bytes: usize,
    tick: u64,
}

/// Pixels per value of each kind, and an empty one like `p` of `n` pixels.
fn blank_like(p: &Pixels, n: usize) -> Pixels {
    match p {
        Pixels::Indexed8 { palette, .. } => Pixels::Indexed8 { data: vec![0; n], palette: palette.clone() },
        Pixels::Gray8(_) => Pixels::Gray8(vec![0; n]),
        Pixels::Gray16(_) => Pixels::Gray16(vec![0; n]),
        Pixels::GrayF32(_) => Pixels::GrayF32(vec![f32::NAN; n]),
        Pixels::Rgb8(_) => Pixels::Rgb8(vec![0; n * 3]),
        Pixels::Rgba8(_) => Pixels::Rgba8(vec![0; n * 4]),
    }
}

/// Copy a `size` block into `dst` (`dw` wide) at `d`, from `src` (`sw`
/// wide) at `s`, taking every `step`-th pixel of the source.
#[allow(clippy::too_many_arguments)]
fn blit(dst: &mut Pixels, dw: usize, d: (usize, usize), src: &Pixels, sw: usize, s: (usize, usize), size: (usize, usize), step: usize) {
    fn go<T: Copy>(dst: &mut [T], dw: usize, d: (usize, usize), src: &[T], sw: usize, s: (usize, usize), size: (usize, usize), step: usize, k: usize) {
        for j in 0..size.1 {
            let (drow, srow) = ((d.1 + j) * dw, (s.1 + j * step) * sw);
            for i in 0..size.0 {
                let (a, b) = ((drow + d.0 + i) * k, (srow + s.0 + i * step) * k);
                if let (Some(x), Some(y)) = (dst.get_mut(a..a + k), src.get(b..b + k)) {
                    x.copy_from_slice(y);
                }
            }
        }
    }
    match (dst, src) {
        (Pixels::Indexed8 { data: x, .. }, Pixels::Indexed8 { data: y, .. }) | (Pixels::Gray8(x), Pixels::Gray8(y)) => go(x, dw, d, y, sw, s, size, step, 1),
        (Pixels::Gray16(x), Pixels::Gray16(y)) => go(x, dw, d, y, sw, s, size, step, 1),
        (Pixels::GrayF32(x), Pixels::GrayF32(y)) => go(x, dw, d, y, sw, s, size, step, 1),
        (Pixels::Rgb8(x), Pixels::Rgb8(y)) => go(x, dw, d, y, sw, s, size, step, 3),
        (Pixels::Rgba8(x), Pixels::Rgba8(y)) => go(x, dw, d, y, sw, s, size, step, 4),
        _ => {}
    }
}

impl Lazy {
    fn across(&self) -> u32 {
        self.w.div_ceil(self.cw)
    }

    fn origin(&self, i: u32) -> (u32, u32) {
        ((i % self.across()) * self.cw, (i / self.across()) * self.ch)
    }

    /// Decode chunk `i` from the file.
    fn read(&self, i: u32) -> Result<(Chunk, String)> {
        match &self.decode {
            Decode::Raw8(l) => {
                let (_, stored) = l.geom(i, self.w, self.h);
                let data = l.decode(&mut File::open(&self.path)?, i, stored)?;
                let (px, format) = l.pixels(data);
                Ok((Chunk { px, w: stored.0, h: stored.1 }, format))
            }
            Decode::Tiff { spp, decoders } => {
                let mut dec = match decoders.lock().pop() {
                    Some(d) => d,
                    None => open_tiff(&self.path)?,
                };
                let (dw, dh) = dec.chunk_data_dimensions(i);
                let res = dec.read_chunk(i);
                decoders.lock().push(dec);
                let res = res?;
                let mut asm = Assembler::new(&res, dw as usize, dh as usize, *spp)?;
                asm.put((0, 0), (dw, dh), res)?;
                let (px, format) = asm.finish()?;
                Ok((Chunk { px, w: dw, h: dh }, format))
            }
        }
    }

    /// Chunk `i`, from the cache or the file.
    fn chunk(&self, i: u32) -> Result<Arc<Chunk>> {
        {
            let mut c = self.cache.lock();
            c.tick += 1;
            let t = c.tick;
            if let Some((ch, used)) = c.chunks.get_mut(&i) {
                *used = t;
                return Ok(ch.clone());
            }
        }
        let ch = Arc::new(self.read(i)?.0);
        let bytes = ch.w as usize * ch.h as usize * bytes_per_pixel(&ch.px);
        let mut c = self.cache.lock();
        let t = c.tick;
        if c.chunks.insert(i, (ch.clone(), t)).is_none() {
            c.bytes += bytes;
        }
        while c.bytes > CACHE && c.chunks.len() > 1 {
            let Some((&old, _)) = c.chunks.iter().filter(|(k, _)| **k != i).min_by_key(|(_, (_, u))| *u) else { break };
            let (gone, _) = c.chunks.remove(&old).unwrap();
            c.bytes = c.bytes.saturating_sub(gone.w as usize * gone.h as usize * bytes_per_pixel(&gone.px));
        }
        Ok(ch)
    }

    /// The pixels of `[x0,x1) × [y0,y1)` of the image, like `template`.
    pub fn region(&self, template: &Pixels, x0: u32, y0: u32, x1: u32, y1: u32) -> Result<Pixels> {
        let (rw, rh) = (x1 - x0, y1 - y0);
        let mut out = blank_like(template, rw as usize * rh as usize);
        let across = self.across();
        for cy in y0 / self.ch..=(y1 - 1) / self.ch {
            for cx in x0 / self.cw..=(x1 - 1) / self.cw {
                let i = cy * across + cx;
                let ch = self.chunk(i)?;
                let (ox, oy) = self.origin(i);
                // the part of the chunk in the region
                let (a0, b0) = (ox.max(x0), oy.max(y0));
                let (a1, b1) = ((ox + ch.w).min(x1), (oy + ch.h).min(y1));
                if a1 <= a0 || b1 <= b0 {
                    continue;
                }
                blit(&mut out, rw as usize, ((a0 - x0) as usize, (b0 - y0) as usize), &ch.px, ch.w as usize, ((a0 - ox) as usize, (b0 - oy) as usize), ((a1 - a0) as usize, (b1 - b0) as usize), 1);
            }
        }
        Ok(out)
    }

    /// The chunk with pixel (x, y), and where the pixel is in it.
    pub fn pixel(&self, x: u32, y: u32) -> Option<(Arc<Chunk>, u32)> {
        let i = (y / self.ch) * self.across() + x / self.cw;
        let ch = self.chunk(i).ok()?;
        let (ox, oy) = self.origin(i);
        Some((ch.clone(), (y - oy) * ch.w + (x - ox)))
    }
}

impl Chunk {
    pub fn pixels(&self) -> &Pixels {
        &self.px
    }
}

fn bytes_per_pixel(p: &Pixels) -> usize {
    match p {
        Pixels::Indexed8 { .. } | Pixels::Gray8(_) => 1,
        Pixels::Gray16(_) => 2,
        Pixels::GrayF32(_) | Pixels::Rgba8(_) => 4,
        Pixels::Rgb8(_) => 3,
    }
}

/// The bytes a TIFF takes decoded whole (about).
pub fn decoded_size(dec: &mut TiffDecoder) -> Option<u64> {
    let (w, h) = dec.dimensions().ok()?;
    let bits: u64 = dec.find_tag_unsigned_vec::<u16>(tiff::tags::Tag::BitsPerSample).ok().flatten()?.iter().map(|&b| b as u64).sum();
    Some(w as u64 * h as u64 * bits.div_ceil(8))
}

/// Open a TIFF the conservative way: the overview in memory, the rest read
/// when shown. `pixels` of the raster are the overview's.
pub fn load(path: &Path, progress: &Progress, mut dec: TiffDecoder, w: u32, h: u32, nodata: Option<f64>) -> Result<Raster> {
    let decode = match Raw8Layout::detect(&mut dec, w, h)? {
        Some(l) => Decode::Raw8(l),
        None => {
            let spp = match dec.colortype()? {
                ColorType::Gray(_) => 1,
                ColorType::GrayA(_) => 2,
                ColorType::RGB(_) => 3,
                ColorType::RGBA(_) => 4,
                other => bail!("unsupported TIFF colour type {other:?}"),
            };
            if dec.find_tag_unsigned::<u16>(tiff::tags::Tag::PlanarConfiguration)?.unwrap_or(1) == 2 && spp > 1 {
                bail!("band-separate (planar) multi-band TIFFs are not supported yet");
            }
            Decode::Tiff { spp, decoders: Mutex::new(Vec::new()) }
        }
    };
    let (cw, ch) = match &decode {
        Decode::Raw8(l) => (l.cw, l.ch),
        Decode::Tiff { .. } => dec.chunk_dimensions(),
    };
    let n = match &decode {
        Decode::Raw8(l) => l.offsets.len() as u32,
        Decode::Tiff { .. } => match dec.get_chunk_type() {
            tiff::decoder::ChunkType::Strip => dec.strip_count()?,
            tiff::decoder::ChunkType::Tile => dec.tile_count()?,
        },
    };
    if let Decode::Tiff { decoders, .. } = &decode {
        decoders.lock().push(dec);
    }
    let mut factor = 1u32;
    while w.max(h).div_ceil(factor) > OVERVIEW {
        factor *= 2;
    }
    let (ow, oh) = (w.div_ceil(factor), h.div_ceil(factor));
    let lazy = Lazy { path: path.to_path_buf(), factor, ow, oh, w, h, cw, ch, decode, cache: Mutex::new(Cache::default()) };

    // the overview: every factor-th pixel of each chunk, the chunk then dropped
    progress.set_stage("Reading an overview");
    let (first, format) = lazy.read(0).context("chunk 0")?;
    let mut over = blank_like(&first.px, ow as usize * oh as usize);
    let mut put = |i: u32, c: Chunk| -> Result<()> {
        let (x, y) = lazy.origin(i);
        let (x1, y1) = ((x + c.w).min(w), (y + c.h).min(h));
        let (ox0, oy0) = (x.div_ceil(factor), y.div_ceil(factor));
        let (ox1, oy1) = (x1.div_ceil(factor), y1.div_ceil(factor));
        if ox1 > ox0 && oy1 > oy0 {
            let s = ((ox0 * factor - x) as usize, (oy0 * factor - y) as usize);
            blit(&mut over, ow as usize, (ox0 as usize, oy0 as usize), &c.px, c.w as usize, s, ((ox1 - ox0) as usize, (oy1 - oy0) as usize), factor as usize);
        }
        Ok(())
    };
    put(0, first)?;
    // only the chunks with a pixel in the overview (every factor-th row)
    let wanted: Vec<u32> = (1..n)
        .filter(|&i| {
            let (x, y) = lazy.origin(i);
            let (x1, y1) = ((x + cw).min(w), (y + ch).min(h));
            x1.div_ceil(factor) > x.div_ceil(factor) && y1.div_ceil(factor) > y.div_ceil(factor)
        })
        .collect();
    decode_parallel(wanted.len() as u32, progress, || Ok(()), |_, k| Ok(lazy.read(wanted[k as usize])?.0), |k, c| put(wanted[k as usize], c))?;
    let format = format!("{format} · conservative: overview 1/{factor}, the rest read when shown");
    Ok(Raster { width: w, height: h, pixels: over, nodata, data_range: None, format, lazy: Some(Arc::new(lazy)) })
}
