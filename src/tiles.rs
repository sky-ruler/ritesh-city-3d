//! Zero-dependency `JPK1` v1 binary atlas parser & per-tile mesh/collider builder
//! for the real 14.4 km x 14.4 km OpenStreetMap Jamshedpur dataset (`www/jamshedpur.bin`).

use std::collections::HashMap;

use crate::mesh::MeshBuilder;

pub const TILE_SIZE: f32 = 512.0;

#[derive(Clone, Copy)]
pub struct Aabb {
    pub cx: f32,
    pub cz: f32,
    pub hx: f32,
    pub hz: f32,
}

pub struct BuiltTile {
    pub mesh: MeshBuilder,
    pub colliders: Vec<Aabb>,
}

pub struct CityAtlas {
    raw: Vec<u8>,
    index: HashMap<(i16, i16), (usize, usize)>,
}

impl CityAtlas {
    pub fn from_bytes(raw: Vec<u8>) -> Result<Self, String> {
        if raw.len() < 12 || &raw[0..4] != b"JPK1" {
            return Err("Invalid JPK1 magic header".into());
        }
        let ver = read_u16(&raw, 4);
        if ver != 1 {
            return Err(format!("Unsupported JPK1 version: {ver}"));
        }
        let tile_count = read_u32(&raw, 8) as usize;
        let dir_end = 12 + tile_count * 12;
        if raw.len() < dir_end {
            return Err("Truncated JPK1 directory".into());
        }
        let mut index = HashMap::with_capacity(tile_count);
        for i in 0..tile_count {
            let off = 12 + i * 12;
            let tx = read_i16(&raw, off);
            let tz = read_i16(&raw, off + 2);
            let data_off = read_u32(&raw, off + 4) as usize;
            let data_len = read_u32(&raw, off + 8) as usize;
            if data_off + data_len <= raw.len() {
                index.insert((tx, tz), (data_off, data_len));
            }
        }
        Ok(Self { raw, index })
    }

    pub fn has_tile(&self, tx: i16, tz: i16) -> bool {
        self.index.contains_key(&(tx, tz))
    }

    pub fn tile_count(&self) -> usize {
        self.index.len()
    }

    /// Build GPU-ready mesh + AABB building colliders for a single `512m x 512m` tile.
    pub fn build_tile(&self, tx: i16, tz: i16, safe_zones: &[(f32, f32)]) -> Option<BuiltTile> {
        let &(start, len) = self.index.get(&(tx, tz))?;
        let slice = &self.raw[start..start + len];
        if slice.len() < 8 {
            return None;
        }

        let road_count = read_u16(slice, 0) as usize;
        let water_count = read_u16(slice, 2) as usize;
        let park_count = read_u16(slice, 4) as usize;
        let bldg_count = read_u16(slice, 6) as usize;

        let mut p = 8usize;
        let mut m = MeshBuilder::new();
        let mut colliders = Vec::new();
        let mut pts: Vec<(f32, f32)> = Vec::with_capacity(32);
        let mut lamps_placed = 0u32;

        // 1. Roads (exact real OSM street ribbons + elevated bridges + lane dashes)
        let dash_warm = [0.92, 0.56, 0.22];
        let dash_cool = [0.58, 0.68, 0.78];

        for _ in 0..road_count {
            if p + 6 > slice.len() {
                break;
            }
            let cls = slice[p];
            let flags = slice[p + 1];
            let hw = read_u16(slice, p + 2) as f32 * 0.1;
            let n = read_u16(slice, p + 4) as usize;
            p += 6;
            if p + n * 8 > slice.len() {
                break;
            }
            pts.clear();
            for _ in 0..n {
                let x = read_i32(slice, p) as f32 * 0.1;
                let z = read_i32(slice, p + 4) as f32 * 0.1;
                p += 8;
                pts.push((x, z));
            }
            let is_bridge = (flags & 1) != 0;
            let (y, col, dash) = match cls {
                0 => (0.145, [0.020, 0.024, 0.032], Some(dash_warm)),
                1 => (0.132, [0.022, 0.026, 0.034], Some(dash_warm)),
                2 => (0.118, [0.024, 0.028, 0.036], Some(dash_cool)),
                3 => (0.105, [0.027, 0.031, 0.040], None),
                _ => (0.092, [0.030, 0.034, 0.044], None),
            };
            m.add_road_ribbon(&pts, hw, y, col, dash, is_bridge);

            // Place sparse warm boulevard lamps along major roads (capped per tile for lean tris)
            if cls <= 1 && lamps_placed < 14 && pts.len() >= 2 {
                let (ax, az) = pts[0];
                let (bx, bz) = pts[1];
                let dx = bx - ax;
                let dz = bz - az;
                let seg_len = (dx * dx + dz * dz).sqrt();
                if seg_len > 14.0 {
                    let nx = -dz / seg_len;
                    let nz = dx / seg_len;
                    let side = if lamps_placed % 2 == 0 { 1.0 } else { -1.0 };
                    let lx = (ax + bx) * 0.5 + nx * (hw + 1.8) * side;
                    let lz = (az + bz) * 0.5 + nz * (hw + 1.8) * side;
                    m.add_lamp(lx, lz);
                    lamps_placed += 1;
                }
            }
        }

        // 2. Water bodies (emit = -1.0 triggers animated rippling water shader)
        let water_col = [0.015, 0.055, 0.092];
        for _ in 0..water_count {
            if p + 6 > slice.len() {
                break;
            }
            let kind = slice[p];
            let hw = read_u16(slice, p + 2) as f32 * 0.1;
            let n = read_u16(slice, p + 4) as usize;
            p += 6;
            if p + n * 8 > slice.len() {
                break;
            }
            pts.clear();
            for _ in 0..n {
                let x = read_i32(slice, p) as f32 * 0.1;
                let z = read_i32(slice, p + 4) as f32 * 0.1;
                p += 8;
                pts.push((x, z));
            }
            if kind == 0 {
                // River/canal ribbon with negative emit flag per vertex
                let before = m.vertices.len();
                m.add_water_ribbon(&pts, hw.max(4.0), -0.25, water_col);
                mark_emit_water(&mut m.vertices, before);
            } else {
                let before = m.vertices.len();
                m.add_flat_poly(&pts, -0.25, water_col, -1.0);
                mark_emit_water(&mut m.vertices, before);
            }
        }

        // 3. Parks (Jubilee Park, Agrico Maidan, Golmuri Park, etc.) + trees
        let park_col = [0.020, 0.088, 0.062];
        let mut trees_placed = 0u32;
        for _ in 0..park_count {
            if p + 2 > slice.len() {
                break;
            }
            let n = read_u16(slice, p) as usize;
            p += 2;
            if p + n * 8 > slice.len() {
                break;
            }
            pts.clear();
            let mut sx = 0.0f32;
            let mut sz = 0.0f32;
            for _ in 0..n {
                let x = read_i32(slice, p) as f32 * 0.1;
                let z = read_i32(slice, p + 4) as f32 * 0.1;
                p += 8;
                sx += x;
                sz += z;
                pts.push((x, z));
            }
            m.add_flat_poly(&pts, 0.04, park_col, 0.0);
            if trees_placed < 18 && !pts.is_empty() {
                let cx = sx / pts.len() as f32;
                let cz = sz / pts.len() as f32;
                m.add_tree(cx, cz, 1.35);
                trees_placed += 1;
                if pts.len() >= 4 {
                    for k in (0..pts.len()).step_by(2) {
                        if trees_placed >= 18 {
                            break;
                        }
                        let tx_p = (cx + pts[k].0) * 0.5;
                        let tz_p = (cz + pts[k].1) * 0.5;
                        m.add_tree(tx_p, tz_p, 1.05 + (trees_placed % 3) as f32 * 0.22);
                        trees_placed += 1;
                    }
                }
            }
        }

        // 4. Extruded real OSM buildings + AABB colliders
        for _ in 0..bldg_count {
            if p + 4 > slice.len() {
                break;
            }
            let h = read_u16(slice, p) as f32 * 0.1;
            let style = slice[p + 2];
            let n = slice[p + 3] as usize;
            p += 4;
            if p + n * 8 > slice.len() {
                break;
            }
            pts.clear();
            let mut min_x = f32::MAX;
            let mut max_x = f32::MIN;
            let mut min_z = f32::MAX;
            let mut max_z = f32::MIN;
            for _ in 0..n {
                let x = read_i32(slice, p) as f32 * 0.1;
                let z = read_i32(slice, p + 4) as f32 * 0.1;
                p += 8;
                if x < min_x { min_x = x; }
                if x > max_x { max_x = x; }
                if z < min_z { min_z = z; }
                if z > max_z { max_z = z; }
                pts.push((x, z));
            }
            m.add_extruded_building(&pts, h, style);

            // Skip adding collider right on top of spawn/teleport anchors so cars never spawn trapped
            let cx = (min_x + max_x) * 0.5;
            let cz = (min_z + max_z) * 0.5;
            let near_anchor = safe_zones
                .iter()
                .any(|&(ax, az)| (cx - ax).hypot(cz - az) < 22.0);
            if !near_anchor {
                colliders.push(Aabb {
                    cx,
                    cz,
                    hx: ((max_x - min_x) * 0.46).max(0.8),
                    hz: ((max_z - min_z) * 0.46).max(0.8),
                });
            }
        }

        Some(BuiltTile { mesh: m, colliders })
    }
}

#[inline]
fn mark_emit_water(verts: &mut [f32], start: usize) {
    let mut i = start + 9;
    while i < verts.len() {
        verts[i] = -1.0;
        i += 10;
    }
}

#[inline]
fn read_u16(b: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([b[off], b[off + 1]])
}

#[inline]
fn read_i16(b: &[u8], off: usize) -> i16 {
    i16::from_le_bytes([b[off], b[off + 1]])
}

#[inline]
fn read_u32(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

#[inline]
fn read_i32(b: &[u8], off: usize) -> i32 {
    i32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}
