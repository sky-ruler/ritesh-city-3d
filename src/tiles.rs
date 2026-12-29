//! Zero-dependency `JPK2` v2 per-tile chunk parser & terrain-conforming mesh builder
//! for the max-detail Jamshedpur 3D clone (`www/chunks/t_<tx>_<tz>.bin`).

use crate::mesh::MeshBuilder;
use crate::terrain::Terrain;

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

/// Decodes a single `JPK2` v2 chunk straight into a GPU-ready mesh + building colliders seated on real DEM terrain.
pub fn build_chunk_v2(
    tx: i16,
    tz: i16,
    slice: &[u8],
    terrain: &Terrain,
    safe_zones: &[(f32, f32)],
    quality: i32,
) -> Result<BuiltTile, String> {
    if slice.len() < 18 || &slice[0..4] != b"JPK2" {
        return Err("Invalid JPK2 magic".into());
    }
    let ver = read_u16(slice, 4);
    if ver != 2 {
        return Err(format!("Unsupported JPK2 version: {ver}"));
    }
    let road_count = read_u16(slice, 6) as usize;
    let water_count = read_u16(slice, 8) as usize;
    let dam_count = read_u16(slice, 10) as usize;
    let park_count = read_u16(slice, 12) as usize;
    let bldg_count = read_u16(slice, 14) as usize;
    let tower_count = read_u16(slice, 16) as usize;

    let ox = (tx as f32 + 0.5) * TILE_SIZE;
    let oz = (tz as f32 + 0.5) * TILE_SIZE;
    let mut p = 18usize;
    let mut m = MeshBuilder::new();
    let mut colliders = Vec::with_capacity(bldg_count.min(1200));
    let mut pts: Vec<(f32, f32)> = Vec::with_capacity(32);

    let max_lamps = match quality {
        2 => 22u32,
        1 => 14u32,
        _ => 8u32,
    };
    let max_trees = match quality {
        2 => 44u32,
        1 => 26u32,
        _ => 12u32,
    };
    let mut lamps_placed = 0u32;
    let mut trees_placed = 0u32;

    let height_fn = |x: f32, z: f32| terrain.height_at(x, z);

    // 1. Real Jamshedpur streets & last-mile galis (textured asphalt -2.0 + sidewalks + avenue trees)
    let dash_amber = [0.95, 0.72, 0.24];
    let dash_white = [0.84, 0.85, 0.86];

    for _ in 0..road_count {
        if p + 6 > slice.len() {
            break;
        }
        let cls = slice[p];
        let flags = slice[p + 1];
        let hw = slice[p + 2] as f32 * 0.1;
        let n = read_u16(slice, p + 4) as usize;
        p += 6;
        if p + n * 4 > slice.len() {
            break;
        }
        pts.clear();
        for _ in 0..n {
            let x = ox + read_i16(slice, p) as f32 * 0.02;
            let z = oz + read_i16(slice, p + 2) as f32 * 0.02;
            p += 4;
            pts.push((x, z));
        }
        let is_bridge = (flags & 1) != 0;
        let (y_off, col, dash) = match cls {
            0 => (0.20, [0.032, 0.036, 0.044], Some(dash_amber)), // NH / Trunk
            1 => (0.17, [0.036, 0.040, 0.048], Some(dash_amber)), // Primary (Bistupur/Sakchi Main)
            2 => (0.14, [0.042, 0.046, 0.055], Some(dash_white)), // Secondary
            3 => (0.11, [0.052, 0.056, 0.064], None),             // Tertiary
            _ => (0.08, [0.066, 0.068, 0.075], None),             // Local residential gali
        };
        m.add_road_ribbon(&pts, hw, y_off, col, dash, is_bridge, &height_fn);

        // Avenue streetlamps & leafy roadside trees along main corridors (iconic Jamshedpur green avenues!)
        if cls <= 2 && pts.len() >= 2 && !is_bridge {
            let (ax, az) = pts[0];
            let (bx, bz) = pts[1];
            let dx = bx - ax;
            let dz = bz - az;
            let seg_len = (dx * dx + dz * dz).sqrt();
            if seg_len > 14.0 {
                let nx = -dz / seg_len;
                let nz = dx / seg_len;
                let side = if (lamps_placed + trees_placed) % 2 == 0 { 1.0 } else { -1.0 };
                let mx = (ax + bx) * 0.5;
                let mz = (az + bz) * 0.5;
                if cls <= 1 && lamps_placed < max_lamps {
                    let lx = mx + nx * (hw + 1.8) * side;
                    let lz = mz + nz * (hw + 1.8) * side;
                    let near_spawn = (lx - 0.0).hypot(lz - 24.0) < 28.0;
                    if !near_spawn {
                        m.add_lamp(lx, height_fn(lx, lz), lz);
                        lamps_placed += 1;
                    }
                }
                if trees_placed < max_trees && seg_len > 22.0 {
                    let rx = mx - nx * (hw + 3.6) * side;
                    let rz = mz - nz * (hw + 3.6) * side;
                    let near_safe = safe_zones.iter().any(|&(sx, sz)| (rx - sx).hypot(rz - sz) < 38.0)
                        || (rx - 0.0).hypot(rz - 24.0) < 42.0
                        || crate::landmarks::is_inside_campus(rx, rz, 6.0);
                    if !near_safe {
                        m.add_tree(rx, height_fn(rx, rz), rz, 0.95 + (trees_placed % 3) as f32 * 0.22);
                        trees_placed += 1;
                    }
                }
            }
        }
    }

    // 2. Water bodies (animated reflective water shader: emit = -1.0)
    let water_col = [0.055, 0.20, 0.30];
    for _ in 0..water_count {
        if p + 6 > slice.len() {
            break;
        }
        let kind = slice[p];
        let hw = read_u16(slice, p + 2) as f32 * 0.1;
        let n = read_u16(slice, p + 4) as usize;
        p += 6;
        if p + n * 4 > slice.len() {
            break;
        }
        pts.clear();
        let mut wy_sum = 0.0f32;
        for _ in 0..n {
            let x = ox + read_i16(slice, p) as f32 * 0.02;
            let z = oz + read_i16(slice, p + 2) as f32 * 0.02;
            p += 4;
            wy_sum += height_fn(x, z);
            pts.push((x, z));
        }
        let wy = if !pts.is_empty() {
            wy_sum / pts.len() as f32 - 0.25
        } else {
            -1.8
        };
        if kind == 0 {
            let mut seg: Vec<(f32, f32)> = Vec::with_capacity(pts.len());
            for &pt in &pts {
                let clamped = (pt.0 - ox).abs() >= 632.0 || (pt.1 - oz).abs() >= 632.0;
                let on_campus = crate::landmarks::is_inside_campus(pt.0, pt.1, 16.0);
                if clamped || on_campus {
                    if seg.len() >= 2 {
                        m.add_water_ribbon(&seg, hw.max(4.5), -0.04, water_col, &height_fn);
                    }
                    seg.clear();
                } else {
                    seg.push(pt);
                }
            }
            if seg.len() >= 2 {
                m.add_water_ribbon(&seg, hw.max(4.5), -0.04, water_col, &height_fn);
            }
        } else {
            m.add_flat_poly(&pts, wy, water_col, -1.0);
        }
    }

    // 3. Real OSM Dams & Weirs extruded as solid concrete walls
    for _ in 0..dam_count {
        if p + 2 > slice.len() {
            break;
        }
        let kind = slice[p];
        let n = slice[p + 1] as usize;
        p += 2;
        if p + n * 4 > slice.len() {
            break;
        }
        pts.clear();
        let mut wy_sum = 0.0f32;
        for _ in 0..n {
            let x = ox + read_i16(slice, p) as f32 * 0.02;
            let z = oz + read_i16(slice, p + 2) as f32 * 0.02;
            p += 4;
            wy_sum += height_fn(x, z);
            pts.push((x, z));
        }
        if !pts.is_empty() {
            let base_y = wy_sum / pts.len() as f32 - 1.5;
            m.add_extruded_building(&pts, base_y, if kind == 1 { 14.0 } else { 4.2 }, 7, 0);
        }
    }

    // 4. Parks, golf courses, playgrounds & sports pitches + lush trees
    let park_col = [0.095, 0.24, 0.085];
    for _ in 0..park_count {
        if p + 2 > slice.len() {
            break;
        }
        let n = read_u16(slice, p) as usize;
        p += 2;
        if p + n * 4 > slice.len() {
            break;
        }
        pts.clear();
        let mut sx = 0.0f32;
        let mut sz = 0.0f32;
        let mut sy = 0.0f32;
        for _ in 0..n {
            let x = ox + read_i16(slice, p) as f32 * 0.02;
            let z = oz + read_i16(slice, p + 2) as f32 * 0.02;
            p += 4;
            sx += x;
            sz += z;
            sy += height_fn(x, z);
            pts.push((x, z));
        }
        if !pts.is_empty() {
            let avg_y = sy / pts.len() as f32;
            m.add_flat_poly(&pts, avg_y + 0.04, park_col, 0.0);
            if trees_placed < max_trees {
                let cx = sx / pts.len() as f32;
                let cz = sz / pts.len() as f32;
                m.add_tree(cx, avg_y, cz, 1.38);
                trees_placed += 1;
            }
        }
    }

    // 5. Real Overture + OSM Buildings (up to 191,280 across Jamshedpur!)
    let bldg_skip = if quality == 0 && bldg_count > 650 { 2usize } else { 1usize };
    for bi in 0..bldg_count {
        if p + 4 > slice.len() {
            break;
        }
        let h_m = slice[p] as f32 * 0.5;
        let style = slice[p + 1];
        let roof = slice[p + 2];
        let n = slice[p + 3] as usize;
        p += 4;
        if p + n * 4 > slice.len() {
            break;
        }
        if bi % bldg_skip != 0 {
            p += n * 4;
            continue;
        }
        pts.clear();
        let mut min_x = f32::MAX;
        let mut max_x = f32::MIN;
        let mut min_z = f32::MAX;
        let mut max_z = f32::MIN;
        for _ in 0..n {
            let x = ox + read_i16(slice, p) as f32 * 0.02;
            let z = oz + read_i16(slice, p + 2) as f32 * 0.02;
            p += 4;
            if x < min_x { min_x = x; }
            if x > max_x { max_x = x; }
            if z < min_z { min_z = z; }
            if z > max_z { max_z = z; }
            pts.push((x, z));
        }
        let cx = (min_x + max_x) * 0.5;
        let cz = (min_z + max_z) * 0.5;
        let near_anchor = safe_zones.iter().any(|&(ax, az)| (cx - ax).hypot(cz - az) < 22.0)
            || crate::landmarks::is_inside_campus(cx, cz, 1.5);
        // Omit building right inside spawn/teleport anchors or handcrafted school campuses
        if near_anchor {
            continue;
        }
        let base_y = height_fn(cx, cz);
        m.add_extruded_building(&pts, base_y, h_m, style, roof);
        if colliders.len() < 1000 && (max_x - min_x) * (max_z - min_z) > 20.0 {
            colliders.push(Aabb {
                cx,
                cz,
                hx: ((max_x - min_x) * 0.45).max(0.8),
                hz: ((max_z - min_z) * 0.45).max(0.8),
            });
        }
    }

    // 6. Real infrastructure towers (water towers & power pylons)
    for _ in 0..tower_count {
        if p + 5 > slice.len() {
            break;
        }
        let x = ox + read_i16(slice, p) as f32 * 0.02;
        let z = oz + read_i16(slice, p + 2) as f32 * 0.02;
        let tkind = slice[p + 4];
        p += 5;
        let y = height_fn(x, z);
        if tkind == 1 {
            m.add_water_tower(x, y, z);
        } else if quality >= 1 {
            m.add_power_tower(x, y, z);
        }
    }

    Ok(BuiltTile { mesh: m, colliders })
}

#[inline]
fn read_u16(b: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([b[off], b[off + 1]])
}

#[inline]
fn read_i16(b: &[u8], off: usize) -> i16 {
    i16::from_le_bytes([b[off], b[off + 1]])
}
