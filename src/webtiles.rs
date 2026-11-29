//! Web map tiles (OpenStreetMap, satellite imagery) as a background layer:
//! fetched on a few threads, kept on disk, drawn bent into the view's
//! projection (the tiles are Web Mercator, the view usually is not).

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use crossbeam_channel::{Receiver, Sender};
use eframe::egui::{self, Align2, Color32, FontId, Mesh, Pos2, Rect, TextureHandle, pos2};
use serde::{Deserialize, Serialize};

use crate::geo::Crs;
use crate::view::DrawCtx;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum WebSource {
    #[default]
    OpenStreetMap,
    Satellite,
}

impl WebSource {
    pub const ALL: [WebSource; 2] = [WebSource::OpenStreetMap, WebSource::Satellite];

    pub fn label(self) -> &'static str {
        match self {
            WebSource::OpenStreetMap => "OpenStreetMap",
            WebSource::Satellite => "Satellite (Esri World Imagery)",
        }
    }

    /// Shown on the map while the layer is (the providers ask for it).
    pub fn attribution(self) -> &'static str {
        match self {
            WebSource::OpenStreetMap => "© OpenStreetMap contributors",
            WebSource::Satellite => "Imagery © Esri, Maxar, Earthstar Geographics, and the GIS User Community",
        }
    }

    fn url(self, z: u8, x: u32, y: u32) -> String {
        match self {
            WebSource::OpenStreetMap => format!("https://tile.openstreetmap.org/{z}/{x}/{y}.png"),
            WebSource::Satellite => format!("https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/{z}/{y}/{x}"),
        }
    }

    fn dir(self) -> &'static str {
        match self {
            WebSource::OpenStreetMap => "osm",
            WebSource::Satellite => "esri_imagery",
        }
    }

    const MAX_ZOOM: u8 = 19;
}

type Key = (WebSource, u8, u32, u32);

enum Entry {
    Pending,
    Ready(TextureHandle, u64),
    Failed,
}

/// The tiles of all web layers, fetched and on the GPU.
pub struct WebTiles {
    tiles: HashMap<Key, Entry>,
    req: Sender<Key>,
    done: Receiver<(Key, Result<egui::ColorImage, String>)>,
    frame: u64,
    /// The last error of a fetch, for the layer's panel.
    pub last_error: Option<String>,
}

/// Tiles kept on the GPU (256×256 each: ~256 KB).
const KEEP: usize = 600;
/// Fetches waiting at most (more wait for a later frame).
const IN_FLIGHT: usize = 24;
/// The tile usage policy of openstreetmap.org: two connections at most.
const THREADS: usize = 2;
/// A tile on disk is fetched again after this.
const STALE: Duration = Duration::from_secs(30 * 24 * 3600);

fn cache_path(k: Key) -> Option<PathBuf> {
    let (s, z, x, y) = k;
    Some(crate::osm::cache_dir()?.join("tiles").join(s.dir()).join(z.to_string()).join(x.to_string()).join(y.to_string()))
}

fn fetch(agent: &ureq::Agent, k: Key) -> Result<egui::ColorImage, String> {
    let path = cache_path(k);
    let fresh = path.as_ref().and_then(|p| std::fs::metadata(p).ok()).and_then(|m| m.modified().ok()).is_some_and(|t| SystemTime::now().duration_since(t).is_ok_and(|age| age < STALE));
    let bytes = match path.as_ref().filter(|_| fresh).and_then(|p| std::fs::read(p).ok()) {
        Some(b) => b,
        None => {
            let (s, z, x, y) = k;
            let b = agent.get(&s.url(z, x, y)).call().map_err(|e| e.to_string())?.body_mut().read_to_vec().map_err(|e| e.to_string())?;
            if let Some(p) = &path {
                // a cache that cannot be written only costs a fetch next time
                let _ = std::fs::create_dir_all(p.parent().unwrap()).and_then(|_| std::fs::write(p, &b));
            }
            b
        }
    };
    let img = image::load_from_memory(&bytes).map_err(|e| e.to_string())?.to_rgba8();
    Ok(egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw()))
}

impl WebTiles {
    pub fn new() -> Self {
        let (req, req_rx) = crossbeam_channel::unbounded::<Key>();
        let (done_tx, done) = crossbeam_channel::unbounded();
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(20)))
            .user_agent(concat!("mod-helper/", env!("CARGO_PKG_VERSION"), " (HOI4 map editor)"))
            .build()
            .into();
        for _ in 0..THREADS {
            let (rx, tx, agent) = (req_rx.clone(), done_tx.clone(), agent.clone());
            std::thread::spawn(move || {
                for k in rx {
                    if tx.send((k, fetch(&agent, k))).is_err() {
                        break;
                    }
                }
            });
        }
        WebTiles { tiles: HashMap::new(), req, done, frame: 0, last_error: None }
    }

    /// Tiles asked for and not here yet.
    pub fn pending(&self) -> usize {
        self.tiles.values().filter(|e| matches!(e, Entry::Pending)).count()
    }

    fn take_done(&mut self, ctx: &egui::Context) {
        while let Ok((k, r)) = self.done.try_recv() {
            let e = match r {
                Ok(img) => Entry::Ready(ctx.load_texture(format!("web {k:?}"), img, egui::TextureOptions::LINEAR), self.frame),
                Err(e) => {
                    log::warn!("web tile {k:?}: {e}");
                    self.last_error = Some(e);
                    Entry::Failed
                }
            };
            self.tiles.insert(k, e);
        }
    }

    /// The texture of a tile, or of the nearest coarser one that is here
    /// (with the part of it the tile is); asks for the tile when missing.
    fn texture(&mut self, k: Key) -> Option<(egui::TextureId, Rect)> {
        let pending = self.tiles.values().filter(|e| matches!(e, Entry::Pending)).count();
        if !self.tiles.contains_key(&k) && pending < IN_FLIGHT && self.req.send(k).is_ok() {
            self.tiles.insert(k, Entry::Pending);
        }
        let (s, z, x, y) = k;
        for up in 0..=z.min(6) {
            let pk = (s, z - up, x >> up, y >> up);
            if let Some(Entry::Ready(t, used)) = self.tiles.get_mut(&pk) {
                *used = self.frame;
                let n = (1u32 << up) as f32;
                let (u, v) = ((x - (pk.2 << up)) as f32 / n, (y - (pk.3 << up)) as f32 / n);
                return Some((t.id(), Rect::from_min_max(pos2(u, v), pos2(u + 1.0 / n, v + 1.0 / n))));
            }
        }
        None
    }

    /// Drop the tiles not drawn for the longest, over [`KEEP`].
    fn evict(&mut self) {
        let ready = self.tiles.values().filter(|e| matches!(e, Entry::Ready(..))).count();
        if ready <= KEEP {
            return;
        }
        let mut by_age: Vec<(u64, Key)> = self.tiles.iter().filter_map(|(k, e)| if let Entry::Ready(_, u) = e { Some((*u, *k)) } else { None }).collect();
        by_age.sort_unstable();
        for (_, k) in by_age.into_iter().take(ready - KEEP) {
            self.tiles.remove(&k);
        }
    }

    /// Draw `source` under what follows. False when the view's projection
    /// is not one the tiles can be bent into.
    pub fn draw(&mut self, dc: &DrawCtx, source: WebSource, crs: Crs, opacity: f32) -> bool {
        if !crs.is_supported() {
            return false;
        }
        self.frame += 1;
        self.take_done(dc.ctx);
        let Some((z, (x0, y0, x1, y1))) = tile_range(dc, crs) else { return true };
        let tint = Color32::WHITE.gamma_multiply(opacity);
        let mut waiting = false;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let k = (source, z, x, y);
                if let Some((tex, uv)) = self.texture(k) {
                    dc.painter.add(tile_mesh(dc, crs, z, x, y, tex, uv, tint));
                }
                waiting |= !matches!(self.tiles.get(&k), Some(Entry::Ready(..)) | Some(Entry::Failed));
            }
        }
        if waiting {
            dc.ctx.request_repaint_after(Duration::from_millis(100));
        }
        self.evict();
        true
    }
}

/// The providers' credits in the corner of the map, on a dark backing.
pub fn draw_attribution(dc: &DrawCtx, sources: &[WebSource]) {
    if sources.is_empty() {
        return;
    }
    let mut text: Vec<&str> = sources.iter().map(|s| s.attribution()).collect();
    text.dedup();
    let r = dc.rect;
    let galley = dc.painter.layout_no_wrap(text.join(" · "), FontId::proportional(10.0), Color32::from_gray(235));
    let at = Align2::RIGHT_BOTTOM.anchor_size(pos2(r.right() - 4.0, r.bottom() - 4.0), galley.size());
    dc.painter.rect_filled(at.expand(3.0), 3.0, Color32::from_black_alpha(150));
    dc.painter.galley(at.min, galley, Color32::from_gray(235));
}

/// Web Mercator tile (x, y) at zoom z, fractional → (lon, lat).
fn tile_lonlat(z: u8, x: f64, y: f64) -> (f64, f64) {
    let n = (1u64 << z) as f64;
    let lon = x / n * 360.0 - 180.0;
    let lat = (std::f64::consts::PI * (1.0 - 2.0 * y / n)).sinh().atan().to_degrees();
    (lon, lat)
}

/// (lon, lat) → fractional Web Mercator tile coordinates at zoom z.
fn lonlat_tile(z: u8, lon: f64, lat: f64) -> (f64, f64) {
    let n = (1u64 << z) as f64;
    let lat = lat.clamp(-85.05, 85.05).to_radians();
    ((lon + 180.0) / 360.0 * n, (1.0 - (lat.tan() + 1.0 / lat.cos()).ln() / std::f64::consts::PI) / 2.0 * n)
}

/// The zoom whose tile pixels are about the screen's pixels, and the tiles
/// the view covers at it (fewer than ~150: coarser when more).
fn tile_range(dc: &DrawCtx, crs: Crs) -> Option<(u8, (u32, u32, u32, u32))> {
    let r = dc.rect;
    // lon/lat of a grid over the view (the edges of a bent view are not straight)
    let mut pts = Vec::new();
    for i in 0..=8 {
        for j in 0..=8 {
            let p = pos2(r.left() + r.width() * i as f32 / 8.0, r.top() + r.height() * j as f32 / 8.0);
            let w = dc.cam.to_world(r, p);
            if let Some(ll) = crs.to_lonlat(w[0], w[1]).filter(|(lon, lat)| lon.abs() <= 180.0 && lat.abs() <= 85.05) {
                pts.push(ll);
            }
        }
    }
    let (clon, clat) = {
        let w = dc.cam.center;
        crs.to_lonlat(w[0], w[1]).or_else(|| pts.first().copied())?
    };
    // metres of the ground per screen pixel, near the centre
    let w = dc.cam.center;
    let east = crs.to_lonlat(w[0] + dc.cam.mpp, w[1])?;
    let m_per_point = (east.0 - clon).abs() * clat.to_radians().cos() * 111_320.0 + (east.1 - clat).abs() * 110_540.0;
    let m_per_px = m_per_point / dc.pixels_per_point as f64;
    let ground0 = 156_543.03 * clat.to_radians().cos();
    let mut z = (ground0 / m_per_px.max(1e-6)).log2().round().clamp(0.0, WebSource::MAX_ZOOM as f64) as u8;
    loop {
        let n = 1u32 << z;
        let (mut a, mut b) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
        for &(lon, lat) in &pts {
            let (x, y) = lonlat_tile(z, lon, lat);
            a = (a.0.min(x), a.1.min(y));
            b = (b.0.max(x), b.1.max(y));
        }
        if pts.is_empty() {
            return None;
        }
        let clampu = |v: f64| (v.max(0.0) as u32).min(n - 1);
        let range = (clampu(a.0), clampu(a.1), clampu(b.0), clampu(b.1));
        let count = (range.2 - range.0 + 1) as u64 * (range.3 - range.1 + 1) as u64;
        if count <= 150 || z == 0 {
            return Some((z, range));
        }
        z -= 1;
    }
}

/// A tile as a mesh of 8×8 cells, each corner put where its lon/lat is in
/// the view.
#[allow(clippy::too_many_arguments)]
fn tile_mesh(dc: &DrawCtx, crs: Crs, z: u8, x: u32, y: u32, tex: egui::TextureId, uv: Rect, tint: Color32) -> Mesh {
    const N: u32 = 8;
    let mut m = Mesh::with_texture(tex);
    let mut ok = vec![true; ((N + 1) * (N + 1)) as usize];
    for j in 0..=N {
        for i in 0..=N {
            let (fx, fy) = (i as f64 / N as f64, j as f64 / N as f64);
            let (lon, lat) = tile_lonlat(z, x as f64 + fx, y as f64 + fy);
            let p = match crs.from_lonlat(lon, lat) {
                Some((wx, wy)) => dc.cam.to_screen(dc.rect, [wx, wy]),
                None => {
                    ok[(j * (N + 1) + i) as usize] = false;
                    Pos2::ZERO
                }
            };
            let t = pos2(uv.left() + uv.width() * fx as f32, uv.top() + uv.height() * fy as f32);
            m.vertices.push(egui::epaint::Vertex { pos: p, uv: t, color: tint });
        }
    }
    for j in 0..N {
        for i in 0..N {
            let a = j * (N + 1) + i;
            let (b, c, d) = (a + 1, a + N + 1, a + N + 2);
            if [a, b, c, d].iter().all(|&v| ok[v as usize]) {
                m.add_triangle(a, b, c);
                m.add_triangle(b, d, c);
            }
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_numbers() {
        // Bozen at zoom 10: tile 544, 362
        let (x, y) = lonlat_tile(10, 11.354, 46.498);
        assert_eq!((x as u32, y as u32), (544, 362));
        let (lon, lat) = tile_lonlat(10, x, y);
        assert!((lon - 11.354).abs() < 1e-9 && (lat - 46.498).abs() < 1e-9);
        assert_eq!(tile_lonlat(0, 0.0, 0.0).0, -180.0);
    }
}
