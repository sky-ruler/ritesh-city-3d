//! Zero-dependency `JFOC` v1 single-district loader & geometry builder for the
//! exact road-cleared Bistupur Contractors Area (1.1 km x 1.1 km).
//! Builds:
//!   - Layered asphalt roads + raised 3D concrete curbs & sidewalks + white edge lines + centerlines
//!   - Round asphalt junction pads + intersection zebra crosswalks
//!   - Road-cleared exact building polygons with buried foundation skirts & roof parapets
//!   - Real grass / park / pitch polygons + swimming pool / river water
//!   - Organic branching Neem/Rain trees & sidewalk streetlamps
//!   - Complete `Colliders` (OBB for ALL 1,269 buildings + Circle for ALL trees & lamps)
//!   - Real OSM road polyline graph for ambient AI traffic cars

use std::f32::consts::PI;

use crate::arch::{add_bridge_span, add_building_detailed, add_infra_prop, add_median_strip, add_utility_pole};
use crate::collision::{Circle, Colliders, Obb};
use crate::math::Vec3;
use crate::mesh::MeshBuilder;
use crate::terrain::Terrain;

pub const ROAD_Y_OFF: f32 = 0.07;

#[derive(Clone, Copy)]
pub struct BridgeDeck {
    pub ax: f32,
    pub az: f32,
    pub ay: f32,
    pub bx: f32,
    pub bz: f32,
    pub by: f32,
    pub hw: f32,
}

impl BridgeDeck {
    #[inline]
    pub fn sample(&self, x: f32, z: f32) -> Option<f32> {
        let dx = self.bx - self.ax;
        let dz = self.bz - self.az;
        let l2 = dx * dx + dz * dz;
        if l2 < 1e-4 {
            return None;
        }
        let t = ((x - self.ax) * dx + (z - self.az) * dz) / l2;
        if t < -0.05 || t > 1.05 {
            return None;
        }
        let tc = t.clamp(0.0, 1.0);
        let px = self.ax + dx * tc;
        let pz = self.az + dz * tc;
        if (x - px).hypot(z - pz) <= self.hw + 0.6 {
            Some(self.ay + (self.by - self.ay) * tc)
        } else {
            None
        }
    }
}

pub struct RoadPath {
    pub cls: u8,
    pub hw: f32,
    pub pts: Vec<(f32, f32)>,
}

pub struct FocusScene {
    pub mesh: MeshBuilder,
    pub colliders: Colliders,
    pub traffic_paths: Vec<RoadPath>,
    pub bridge_decks: Vec<BridgeDeck>,
}

pub fn build_focus_scene(raw: &[u8], terrain: &Terrain) -> Result<FocusScene, String> {
    if raw.len() < 52 || &raw[0..4] != b"JFOC" {
        return Err("Invalid JFOC magic".into());
    }
    let ver = read_u16(raw, 4);
    if ver == 2 {
        return build_focus_scene_v2(raw, terrain);
    }
    if ver != 1 {
        return Err(format!("Unsupported JFOC version: {ver}"));
    }
    let road_count = read_u32(raw, 24) as usize;
    let junc_count = read_u32(raw, 28) as usize;
    let bldg_count = read_u32(raw, 32) as usize;
    let grass_count = read_u32(raw, 36) as usize;
    let water_count = read_u32(raw, 40) as usize;
    let tree_count = read_u32(raw, 44) as usize;
    let lamp_count = read_u32(raw, 48) as usize;

    let mut p = 52usize;
    let mut m = MeshBuilder::new();
    let mut colliders = Colliders::new();
    let mut traffic_paths = Vec::new();
    let hfn = |x: f32, z: f32| terrain.height_at(x, z);

    // 1. Real OSM Roads (asphalt + raised 3D curbs/sidewalks + white edge lines + centerlines)
    let dash_amber = [0.95, 0.72, 0.22];
    let dash_white = [0.88, 0.89, 0.90];
    let edge_white = [0.86, 0.87, 0.88];
    let walk_col = [0.50, 0.48, 0.44];
    let curb_face_col = [0.36, 0.35, 0.32];

    let mut pts: Vec<(f32, f32)> = Vec::with_capacity(64);
    for _ in 0..road_count {
        if p + 8 > raw.len() {
            break;
        }
        let cls = raw[p];
        let is_bridge = raw[p + 1] != 0;
        let hw = read_f32(raw, p + 2);
        let n = read_u16(raw, p + 6) as usize;
        p += 8;
        if p + n * 8 > raw.len() {
            break;
        }
        pts.clear();
        for _ in 0..n {
            let x = read_f32(raw, p);
            let z = read_f32(raw, p + 4);
            p += 8;
            pts.push((x, z));
        }

        // Subtle class-tiered asphalt tones (footways rendered as concrete paver walkways!)
        let (asph_y, sw_w, asph_col, dash, emit_mode) = match cls {
            0 => (ROAD_Y_OFF + 0.012, 1.85, [0.055, 0.060, 0.068], Some(dash_amber), -2.0),
            1 => (ROAD_Y_OFF + 0.008, 1.65, [0.060, 0.065, 0.074], Some(dash_amber), -2.0),
            2 => (ROAD_Y_OFF + 0.005, 1.45, [0.066, 0.071, 0.080], Some(dash_amber), -2.0),
            3 => (ROAD_Y_OFF,        1.25, [0.074, 0.078, 0.086], Some(dash_white), -2.0),
            4 => (ROAD_Y_OFF - 0.006, 0.85, [0.088, 0.092, 0.100], None,             -2.0),
            _ => (0.065,              0.0,  [0.52,  0.50,  0.46],  None,             -5.0),
        };

        let mut acc_dist = 0.0_f32;
        for i in 0..pts.len().saturating_sub(1) {
            let (ax, az) = pts[i];
            let (bx, bz) = pts[i + 1];
            let dx = bx - ax;
            let dz = bz - az;
            let len = (dx * dx + dz * dz).sqrt();
            if len < 0.15 {
                continue;
            }
            let nx = -dz / len;
            let nz = dx / len;
            let bridge_lift = if is_bridge { 0.85 } else { 0.0 };
            let ya = hfn(ax, az) + asph_y + bridge_lift;
            let yb = hfn(bx, bz) + asph_y + bridge_lift;

            let l0 = (ax + nx * hw, ya, az + nz * hw);
            let r0 = (ax - nx * hw, ya, az - nz * hw);
            let r1 = (bx - nx * hw, yb, bz - nz * hw);
            let l1 = (bx + nx * hw, yb, bz + nz * hw);
            m.push_flat_quad_y(l0, r0, r1, l1, asph_col, emit_mode);

            // Slightly overhang segments at ends (+0.18m) so curved bends seal tightly without gaps
            if cls <= 4 {
                let ux = dx / len;
                let uz = dz / len;
                let pax = ax - ux * 0.14;
                let paz = az - uz * 0.14;
                let pbx = bx + ux * 0.14;
                let pbz = bz + uz * 0.14;
                let pya = hfn(pax, paz) + asph_y - 0.002 + bridge_lift;
                let pyb = hfn(pbx, pbz) + asph_y - 0.002 + bridge_lift;
                m.push_flat_quad_y(
                    (pax + nx * hw, pya, paz + nz * hw),
                    (pax - nx * hw, pya, paz - nz * hw),
                    (pbx - nx * hw, pyb, pbz - nz * hw),
                    (pbx + nx * hw, pyb, pbz + nz * hw),
                    asph_col,
                    emit_mode,
                );
            }

            // Raised 3D concrete sidewalk + vertical curb face (dropped cleanly into terrain!)
            if sw_w > 0.2 {
                let cur_h = 0.12;
                let cw = hw + sw_w;
                let ya_sw = ya + cur_h;
                let yb_sw = yb + cur_h;
                let ya_bt = ya - 0.26;
                let yb_bt = yb - 0.26;
                for side in [-1.0_f32, 1.0_f32] {
                    // Clean driveway curb cuts where roads meet DAV Bistupur Gate & RVS Academy Gate!
                    let smx = (ax + bx) * 0.5 + nx * (hw + sw_w * 0.5) * side;
                    let smz = (az + bz) * 0.5 + nz * (hw + sw_w * 0.5) * side;
                    let dlx_g = (smx + 2680.0) * 0.165_f32.cos() - (smz - 825.0) * 0.165_f32.sin();
                    let dlz_g = (smx + 2680.0) * 0.165_f32.sin() + (smz - 825.0) * 0.165_f32.cos();
                    let rlx_g = (smx - 3025.0) * (-0.262_f32).cos() - (smz + 4382.0) * (-0.262_f32).sin();
                    let rlz_g = (smx - 3025.0) * (-0.262_f32).sin() + (smz + 4382.0) * (-0.262_f32).cos();
                    if ((dlx_g + 1.0).abs() < 8.4 && dlz_g > -76.5 && dlz_g < -66.5)
                        || ((rlx_g - 12.0).abs() < 8.6 && rlz_g > 42.0 && rlz_g < 58.0)
                    {
                        continue;
                    }
                    let s_in_a = (ax + nx * hw * side, ya_sw, az + nz * hw * side);
                    let s_in_b = (bx + nx * hw * side, yb_sw, bz + nz * hw * side);
                    let s_out_a = (ax + nx * cw * side, ya_sw, az + nz * cw * side);
                    let s_out_b = (bx + nx * cw * side, yb_sw, bz + nz * cw * side);
                    let c_bot_a = (ax + nx * hw * side, ya_bt, az + nz * hw * side);
                    let c_bot_b = (bx + nx * hw * side, yb_bt, bz + nz * hw * side);
                    let o_bot_a = (ax + nx * cw * side, ya_bt, az + nz * cw * side);
                    let o_bot_b = (bx + nx * cw * side, yb_bt, bz + nz * cw * side);

                    // Top sidewalk paver surface
                    if side > 0.0 {
                        m.push_flat_quad_y(s_out_a, s_in_a, s_in_b, s_out_b, walk_col, -5.0);
                        // Inner vertical curb wall facing road
                        m.push_quad(
                            Vec3::new(c_bot_a.0, c_bot_a.1, c_bot_a.2),
                            Vec3::new(c_bot_b.0, c_bot_b.1, c_bot_b.2),
                            Vec3::new(s_in_b.0, s_in_b.1, s_in_b.2),
                            Vec3::new(s_in_a.0, s_in_a.1, s_in_a.2),
                            curb_face_col,
                            0.0,
                        );
                        // Outer skirt wall into grass verge
                        m.push_quad(
                            Vec3::new(o_bot_b.0, o_bot_b.1, o_bot_b.2),
                            Vec3::new(o_bot_a.0, o_bot_a.1, o_bot_a.2),
                            Vec3::new(s_out_a.0, s_out_a.1, s_out_a.2),
                            Vec3::new(s_out_b.0, s_out_b.1, s_out_b.2),
                            curb_face_col,
                            0.0,
                        );
                    } else {
                        m.push_flat_quad_y(s_in_a, s_out_a, s_out_b, s_in_b, walk_col, -5.0);
                        m.push_quad(
                            Vec3::new(c_bot_b.0, c_bot_b.1, c_bot_b.2),
                            Vec3::new(c_bot_a.0, c_bot_a.1, c_bot_a.2),
                            Vec3::new(s_in_a.0, s_in_a.1, s_in_a.2),
                            Vec3::new(s_in_b.0, s_in_b.1, s_in_b.2),
                            curb_face_col,
                            0.0,
                        );
                        m.push_quad(
                            Vec3::new(o_bot_a.0, o_bot_a.1, o_bot_a.2),
                            Vec3::new(o_bot_b.0, o_bot_b.1, o_bot_b.2),
                            Vec3::new(s_out_b.0, s_out_b.1, s_out_b.2),
                            Vec3::new(s_out_a.0, s_out_a.1, s_out_a.2),
                            curb_face_col,
                            0.0,
                        );
                    }
                }
            }

            // Crisp solid white road edge lines on primary/secondary/residential streets
            if cls <= 3 {
                let lw = 0.13;
                let eo = hw - 0.28;
                for side in [-1.0_f32, 1.0_f32] {
                    let e0 = eo * side - lw * 0.5;
                    let e1 = eo * side + lw * 0.5;
                    m.push_flat_quad_y(
                        (ax + nx * e1, ya + 0.024, az + nz * e1),
                        (ax + nx * e0, ya + 0.024, az + nz * e0),
                        (bx + nx * e0, yb + 0.024, bz + nz * e0),
                        (bx + nx * e1, yb + 0.024, bz + nz * e1),
                        edge_white,
                        0.08,
                    );
                }
            }

            // Dashed centerlines
            if let Some(dc) = dash {
                let dw = 0.11;
                let period = 6.5_f32;
                let dash_len = 2.8_f32;
                let mut t = 0.0_f32;
                let mut guard = 0u32;
                while t < len && guard < 64 {
                    guard += 1;
                    let phase = (acc_dist + t).rem_euclid(period);
                    if phase < dash_len {
                        let rem = dash_len - phase;
                        let s0 = t / len;
                        let s1 = (t + rem).min(len) / len;
                        if (s1 - s0) * len > 0.25 {
                            let p0x = ax + dx * s0;
                            let p0z = az + dz * s0;
                            let p1x = ax + dx * s1;
                            let p1z = az + dz * s1;
                            let y0 = ya + (yb - ya) * s0 + 0.026;
                            let y1 = ya + (yb - ya) * s1 + 0.026;
                            m.push_flat_quad_y(
                                (p0x + nx * dw, y0, p0z + nz * dw),
                                (p0x - nx * dw, y0, p0z - nz * dw),
                                (p1x - nx * dw, y1, p1z - nz * dw),
                                (p1x + nx * dw, y1, p1z + nz * dw),
                                dc,
                                0.12,
                            );
                        }
                        t += rem.max(0.25);
                    } else {
                        t += (period - phase).max(0.25);
                    }
                }
            }
            acc_dist += len;
        }

        if cls <= 3 && pts.len() >= 3 && !is_bridge {
            traffic_paths.push(RoadPath {
                cls,
                hw,
                pts: pts.clone(),
            });
        }
    }

    // 2. Round asphalt junction discs (seals every intersection & curve with zero cracks!)
    for _ in 0..junc_count {
        if p + 14 > raw.len() {
            break;
        }
        let jx = read_f32(raw, p);
        let jz = read_f32(raw, p + 4);
        let hw = read_f32(raw, p + 8);
        let cls = raw[p + 12];
        let is_cross = raw[p + 13] != 0;
        p += 14;

        let jy = hfn(jx, jz) + ROAD_Y_OFF + match cls {
            0 => 0.015,
            1 => 0.011,
            2 => 0.008,
            3 => 0.004,
            _ => -0.003,
        };
        let jcol = match cls {
            0 => [0.055, 0.060, 0.068],
            1 => [0.060, 0.065, 0.074],
            2 => [0.066, 0.071, 0.080],
            3 => [0.074, 0.078, 0.086],
            _ => [0.088, 0.092, 0.100],
        };
        let rad = hw + 0.35;
        let segs = 12usize;
        let center_idx = m.push_vert(Vec3::new(jx, jy, jz), Vec3::new(0.0, 1.0, 0.0), jcol, -2.0);
        let mut ring = Vec::with_capacity(segs);
        for s in 0..segs {
            let a = (s as f32 / segs as f32) * 2.0 * PI;
            let px = jx + a.cos() * rad;
            let pz = jz + a.sin() * rad;
            ring.push(m.push_vert(Vec3::new(px, jy, pz), Vec3::new(0.0, 1.0, 0.0), jcol, -2.0));
        }
        for s in 0..segs {
            let next = (s + 1) % segs;
            m.indices.extend_from_slice(&[center_idx, ring[next], ring[s]]);
        }
        // Subtle painted junction ring/box highlight for major intersections
        if is_cross {
            for k in -2..=2 {
                let off = k as f32 * 0.9;
                m.push_flat_quad_y(
                    (jx + off - 0.18, jy + 0.022, jz - hw * 0.65),
                    (jx + off + 0.18, jy + 0.022, jz - hw * 0.65),
                    (jx + off + 0.18, jy + 0.022, jz - hw * 0.65 + 1.5),
                    (jx + off - 0.18, jy + 0.022, jz - hw * 0.65 + 1.5),
                    edge_white,
                    0.06,
                );
            }
        }
    }

    // 3. Road-cleared exact building polygons + buried foundations + roof parapets + OBB colliders
    for _ in 0..bldg_count {
        if p + 32 > raw.len() {
            break;
        }
        let h_m = read_f32(raw, p);
        let style = raw[p + 4];
        let roof = raw[p + 5];
        let n = read_u16(raw, p + 6) as usize;
        let obb_cx = read_f32(raw, p + 8);
        let obb_cz = read_f32(raw, p + 12);
        let obb_cy = read_f32(raw, p + 16);
        let obb_sy = read_f32(raw, p + 20);
        let obb_hx = read_f32(raw, p + 24);
        let obb_hz = read_f32(raw, p + 28);
        p += 32;
        if p + n * 8 > raw.len() {
            break;
        }
        pts.clear();
        let mut min_y = f32::MAX;
        let mut avg_y = 0.0_f32;
        for _ in 0..n {
            let x = read_f32(raw, p);
            let z = read_f32(raw, p + 4);
            p += 8;
            let hy = hfn(x, z);
            if hy < min_y {
                min_y = hy;
            }
            avg_y += hy;
            pts.push((x, z));
        }
        if pts.len() < 3 {
            continue;
        }
        avg_y /= pts.len() as f32;
        // Start wall base below the LOWEST corner so buildings NEVER float on ANY slope!
        let base_y = min_y - 0.15;
        let top_h = (avg_y - base_y).max(0.0) + h_m;
        m.add_extruded_building(&pts, base_y, top_h, style, roof);

        // Emit subtle rooftop parapet rim on flat-roofed residential/commercial buildings
        if roof == 0 && h_m >= 3.5 && pts.len() <= 16 {
            let pr_y = base_y + top_h;
            let par_col = [0.34, 0.33, 0.31];
            for i in 0..pts.len() {
                let (ax, az) = pts[i];
                let (bx, bz) = pts[(i + 1) % pts.len()];
                let len = (bx - ax).hypot(bz - az);
                if len < 0.8 {
                    continue;
                }
                let mx = (ax + bx) * 0.5;
                let mz = (az + bz) * 0.5;
                let yaw = (bx - ax).atan2(bz - az);
                m.add_box_yaw(Vec3::new(mx, pr_y + 0.28, mz), Vec3::new(0.28, 0.56, len), yaw, par_col, 0.0);
            }
        }

        // Solid OBB collider for EVERY SINGLE real building (zero cap!)
        colliders.obbs.push(Obb {
            cx: obb_cx,
            cz: obb_cz,
            cos_y: obb_cy,
            sin_y: obb_sy,
            hx: obb_hx.max(0.6),
            hz: obb_hz.max(0.6),
        });
    }

    // 4. Real Grass, Parks, Pitches, Playgrounds & Forest Floor polygons (terrain-conforming!)
    for _ in 0..grass_count {
        if p + 4 > raw.len() {
            break;
        }
        let kind = raw[p];
        let n = read_u16(raw, p + 2) as usize;
        p += 4;
        if p + n * 8 > raw.len() {
            break;
        }
        pts.clear();
        let mut sy = 0.0_f32;
        for _ in 0..n {
            let x = read_f32(raw, p);
            let z = read_f32(raw, p + 4);
            p += 8;
            sy += hfn(x, z);
            pts.push((x, z));
        }
        if pts.len() >= 3 {
            let col = match kind {
                1 => [0.044, 0.148, 0.042], // Dense shady forest turf
                2 => [0.118, 0.245, 0.072], // Sports pitch / playground green
                _ => [0.078, 0.228, 0.062], // Managed garden / park lawn
            };
            // Render slightly above terrain grid to avoid z-fighting; conform vertex Y per point
            add_terrain_poly(&mut m, &pts, 0.032, col, -6.0, &hfn);
            let _ = sy;
        }
    }

    // 5. Real Clipped Water Polygons (G Town Club Swimming Pool + Kharkai River corner)
    for _ in 0..water_count {
        if p + 4 > raw.len() {
            break;
        }
        let kind = raw[p];
        let n = read_u16(raw, p + 2) as usize;
        p += 4;
        if p + n * 8 > raw.len() {
            break;
        }
        pts.clear();
        let mut min_wy = f32::MAX;
        for _ in 0..n {
            let x = read_f32(raw, p);
            let z = read_f32(raw, p + 4);
            p += 8;
            let wy = hfn(x, z);
            if wy < min_wy {
                min_wy = wy;
            }
            pts.push((x, z));
        }
        if pts.len() >= 3 {
            let (col, off) = if kind == 1 {
                ([0.08, 0.42, 0.62], 0.08) // G Town Club bright blue swimming pool
            } else {
                ([0.055, 0.20, 0.30], -0.05) // Kharkai River
            };
            m.add_flat_poly(&pts, min_wy + off, col, -1.0);
        }
    }

    // 6. Real Clearance-Checked Organic Branching Trees + solid Circle trunk colliders
    for _ in 0..tree_count {
        if p + 16 > raw.len() {
            break;
        }
        let tx = read_f32(raw, p);
        let tz = read_f32(raw, p + 4);
        let sc = read_f32(raw, p + 8);
        let seed = read_u32(raw, p + 12);
        p += 16;
        let ty = hfn(tx, tz);
        add_lean_organic_tree(&mut m, tx, ty, tz, sc, seed);
        colliders.circles.push(Circle {
            cx: tx,
            cz: tz,
            r: (0.42 * sc).clamp(0.32, 0.72),
        });
    }

    // 7. Sidewalk Streetlamps + solid Circle pole colliders
    for _ in 0..lamp_count {
        if p + 12 > raw.len() {
            break;
        }
        let lx = read_f32(raw, p);
        let lz = read_f32(raw, p + 4);
        let yaw = read_f32(raw, p + 8);
        p += 12;
        let ly = hfn(lx, lz) + 0.16; // seated flush on top of raised concrete sidewalk!
        add_streetlamp(&mut m, lx, ly, lz, yaw);
        colliders.circles.push(Circle { cx: lx, cz: lz, r: 0.24 });
    }

    Ok(FocusScene {
        mesh: m,
        colliders,
        traffic_paths,
        bridge_decks: Vec::new(),
    })
}

/// Lean, lush organic branching Neem/Rain tree (~96 tris per tree, zero flat cones!)
fn add_lean_organic_tree(m: &mut MeshBuilder, x: f32, y: f32, z: f32, sc: f32, seed: u32) {
    let bark = [0.22, 0.14, 0.08];
    let base_y = y - 0.32;
    let trunk_h = 3.1 * sc;
    m.add_cylinder(Vec3::new(x, base_y, z), 0.34 * sc, 0.18 * sc, trunk_h, 5, bark, 0.0);

    // 3 organic overlapping foliage puffs oriented deterministically per tree
    let ang = (seed % 360) as f32 * PI / 180.0;
    let crown_y = base_y + trunk_h;
    let greens = [
        [0.055, 0.195, 0.048],
        [0.075, 0.245, 0.056],
        [0.095, 0.285, 0.068],
    ];
    let offsets: [(f32, f32, f32, f32, f32); 3] = [
        (0.0, 1.35 * sc, 0.0, 2.25 * sc, 1.65 * sc),
        (ang.cos() * 1.15 * sc, 0.85 * sc, ang.sin() * 1.15 * sc, 1.65 * sc, 1.25 * sc),
        ((ang + 2.2).cos() * 1.05 * sc, 0.95 * sc, (ang + 2.2).sin() * 1.05 * sc, 1.55 * sc, 1.20 * sc),
    ];
    for (i, (ox, oy, oz, rx, ry)) in offsets.into_iter().enumerate() {
        let g = greens[(i + (seed as usize)) % greens.len()];
        m.add_cylinder(
            Vec3::new(x + ox, crown_y + oy - ry * 0.55, z + oz),
            rx * 0.82,
            rx * 0.62,
            ry * 0.62,
            6,
            g,
            0.0,
        );
        m.add_cylinder(
            Vec3::new(x + ox, crown_y + oy + ry * 0.07, z + oz),
            rx * 0.62,
            rx * 0.18,
            ry * 0.42,
            6,
            [g[0] * 1.14, g[1] * 1.14, g[2] * 1.08],
            0.0,
        );
    }
}

/// Realistic curved-arm Indian avenue streetlight seated on concrete sidewalk.
fn add_streetlamp(m: &mut MeshBuilder, x: f32, y: f32, z: f32, yaw: f32) {
    let pole = [0.22, 0.25, 0.28];
    let (sy, cy) = yaw.sin_cos();
    m.add_cylinder(Vec3::new(x, y - 0.25, z), 0.14, 0.08, 5.4, 5, pole, 0.0);
    // Short outreach arm towards carriageway
    let ax = x - sy * 0.55;
    let az = z - cy * 0.55;
    m.add_box_yaw(Vec3::new(ax, y + 5.1, az), Vec3::new(0.10, 0.10, 1.2), yaw, pole, 0.0);
    let lx = x - sy * 1.05;
    let lz = z - cy * 1.05;
    m.add_box_yaw(Vec3::new(lx, y + 5.05, lz), Vec3::new(0.38, 0.14, 0.58), yaw, [1.0, 0.85, 0.56], 1.45);
}

/// Ear-clipped polygon conforming per vertex to `height_fn` (zero floating grass slabs!).
fn add_terrain_poly<F: Fn(f32, f32) -> f32>(
    m: &mut MeshBuilder,
    pts: &[(f32, f32)],
    y_off: f32,
    col: [f32; 3],
    emit: f32,
    height_fn: &F,
) {
    if pts.len() < 3 {
        return;
    }
    let area = signed_area_xz(pts);
    if area.abs() < 0.2 {
        return;
    }
    let base = (m.vertices.len() / 10) as u32;
    let n = Vec3::new(0.0, 1.0, 0.0);
    for &(x, z) in pts {
        m.push_vert(Vec3::new(x, height_fn(x, z) + y_off, z), n, col, emit);
    }
    let mut idx: Vec<usize> = if area > 0.0 {
        (0..pts.len()).collect()
    } else {
        (0..pts.len()).rev().collect()
    };
    let mut guard = pts.len() * pts.len() + 16;
    while idx.len() > 3 && guard > 0 {
        guard -= 1;
        let mut found = false;
        let len = idx.len();
        for i in 0..len {
            let a = idx[(i + len - 1) % len];
            let b = idx[i];
            let c = idx[(i + 1) % len];
            let pa = pts[a];
            let pb = pts[b];
            let pc = pts[c];
            if cross_2d(pa, pb, pc) <= 1e-4 {
                continue;
            }
            let mut inside = false;
            for &k in &idx {
                if k == a || k == b || k == c {
                    continue;
                }
                if point_in_tri(pts[k], pa, pb, pc) {
                    inside = true;
                    break;
                }
            }
            if !inside {
                m.indices.extend_from_slice(&[base + a as u32, base + c as u32, base + b as u32]);
                idx.remove(i);
                found = true;
                break;
            }
        }
        if !found {
            break;
        }
    }
    if idx.len() == 3 {
        m.indices.extend_from_slice(&[base + idx[0] as u32, base + idx[2] as u32, base + idx[1] as u32]);
    }
}

#[inline]
fn signed_area_xz(pts: &[(f32, f32)]) -> f32 {
    let mut s = 0.0f32;
    for i in 0..pts.len() {
        let (x1, z1) = pts[i];
        let (x2, z2) = pts[(i + 1) % pts.len()];
        s += x1 * z2 - x2 * z1;
    }
    s * 0.5
}

#[inline]
fn cross_2d(a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> f32 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}

#[inline]
fn point_in_tri(p: (f32, f32), a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> bool {
    cross_2d(a, b, p) >= -1e-5 && cross_2d(b, c, p) >= -1e-5 && cross_2d(c, a, p) >= -1e-5
}

#[inline]
fn read_u16(b: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([b[off], b[off + 1]])
}

#[inline]
fn read_u32(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

#[inline]
fn read_f32(b: &[u8], off: usize) -> f32 {
    f32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

/// Lifelike `JFOC` v2 tile builder for ALL of Mango & Dimna (512 m x 512 m tiles).
fn build_focus_scene_v2(raw: &[u8], terrain: &Terrain) -> Result<FocusScene, String> {
    if raw.len() < 60 {
        return Err("JFOC v2 header too short".into());
    }
    let road_count = read_u32(raw, 24) as usize;
    let junc_count = read_u32(raw, 28) as usize;
    let bldg_count = read_u32(raw, 32) as usize;
    let grass_count = read_u32(raw, 36) as usize;
    let water_count = read_u32(raw, 40) as usize;
    let tree_count = read_u32(raw, 44) as usize;
    let lamp_count = read_u32(raw, 48) as usize;
    let pole_count = read_u32(raw, 52) as usize;
    let infra_count = read_u32(raw, 56) as usize;

    let mut p = 60usize;
    let mut m = MeshBuilder::new();
    let mut colliders = Colliders::new();
    let mut traffic_paths = Vec::new();
    let mut bridge_decks = Vec::new();
    let hfn = |x: f32, z: f32| terrain.height_at(x, z);

    let dash_amber = [0.95, 0.72, 0.22];
    let dash_white = [0.88, 0.89, 0.90];
    let edge_white = [0.86, 0.87, 0.88];
    let walk_col = [0.50, 0.48, 0.44];
    let curb_face_col = [0.36, 0.35, 0.32];
    let mut pts: Vec<(f32, f32)> = Vec::with_capacity(64);

    // 1. Real OSM Roads + Elevated Concrete Box-Girder Bridges + Black/Yellow Medians
    for _ in 0..road_count {
        if p + 8 > raw.len() {
            break;
        }
        let cls = raw[p];
        let flags = raw[p + 1];
        let is_bridge = (flags & 1) != 0;
        let has_median = (flags & 2) != 0;
        let hw = read_f32(raw, p + 2);
        let n = read_u16(raw, p + 6) as usize;
        p += 8;
        if p + n * 8 > raw.len() {
            break;
        }
        pts.clear();
        for _ in 0..n {
            let x = read_f32(raw, p);
            let z = read_f32(raw, p + 4);
            p += 8;
            pts.push((x, z));
        }

        if is_bridge && pts.len() >= 2 {
            add_bridge_span(&mut m, &mut colliders, &pts, hw, cls, &hfn);
            // Record exact flush bridge deck height segments so cars drive smoothly across the deck!
            let y_start = hfn(pts[0].0, pts[0].1) + ROAD_Y_OFF;
            let y_end = hfn(pts[pts.len() - 1].0, pts[pts.len() - 1].1) + ROAD_Y_OFF;
            let mut total_len = 0.0_f32;
            let mut cum = Vec::with_capacity(pts.len());
            cum.push(0.0_f32);
            for i in 0..pts.len() - 1 {
                total_len += (pts[i + 1].0 - pts[i].0).hypot(pts[i + 1].1 - pts[i].1);
                cum.push(total_len);
            }
            if total_len >= 1.5 {
                let crown_lift = if total_len > 60.0 { 3.6 } else { 1.4 };
                let deck_y = |t: f32| y_start + (y_end - y_start) * t + (t * PI).sin() * crown_lift;
                for i in 0..pts.len() - 1 {
                    bridge_decks.push(BridgeDeck {
                        ax: pts[i].0,
                        az: pts[i].1,
                        ay: deck_y(cum[i] / total_len),
                        bx: pts[i + 1].0,
                        bz: pts[i + 1].1,
                        by: deck_y(cum[i + 1] / total_len),
                        hw,
                    });
                }
            }
            continue;
        }

        let (asph_y, sw_w, asph_col, dash, emit_mode) = match cls {
            0 => (ROAD_Y_OFF + 0.012, 1.85, [0.055, 0.060, 0.068], Some(dash_amber), -2.0),
            1 => (ROAD_Y_OFF + 0.008, 1.65, [0.060, 0.065, 0.074], Some(dash_amber), -2.0),
            2 => (ROAD_Y_OFF + 0.005, 1.40, [0.066, 0.071, 0.080], Some(dash_amber), -2.0),
            3 => (ROAD_Y_OFF,        1.15, [0.074, 0.078, 0.086], Some(dash_white), -2.0),
            4 => (ROAD_Y_OFF - 0.006, 0.75, [0.088, 0.092, 0.100], None,             -2.0),
            _ => (0.065,              0.0,  [0.52,  0.50,  0.46],  None,             -5.0),
        };

        let mut acc_dist = 0.0_f32;
        for i in 0..pts.len().saturating_sub(1) {
            let (ax, az) = pts[i];
            let (bx, bz) = pts[i + 1];
            let dx = bx - ax;
            let dz = bz - az;
            let len = (dx * dx + dz * dz).sqrt();
            if len < 0.15 {
                continue;
            }
            let nx = -dz / len;
            let nz = dx / len;
            let ya = hfn(ax, az) + asph_y;
            let yb = hfn(bx, bz) + asph_y;

            m.push_flat_quad_y(
                (ax + nx * hw, ya, az + nz * hw),
                (ax - nx * hw, ya, az - nz * hw),
                (bx - nx * hw, yb, bz - nz * hw),
                (bx + nx * hw, yb, bz + nz * hw),
                asph_col,
                emit_mode,
            );
            if cls <= 4 {
                let ux = dx / len;
                let uz = dz / len;
                let pax = ax - ux * 0.14;
                let paz = az - uz * 0.14;
                let pbx = bx + ux * 0.14;
                let pbz = bz + uz * 0.14;
                let pya = hfn(pax, paz) + asph_y - 0.002;
                let pyb = hfn(pbx, pbz) + asph_y - 0.002;
                m.push_flat_quad_y(
                    (pax + nx * hw, pya, paz + nz * hw),
                    (pax - nx * hw, pya, paz - nz * hw),
                    (pbx - nx * hw, pyb, pbz - nz * hw),
                    (pbx + nx * hw, pyb, pbz + nz * hw),
                    asph_col,
                    emit_mode,
                );
            }

            if has_median && cls <= 1 {
                add_median_strip(&mut m, ax, ya, az, bx, yb, bz, i);
            }

            // Raised concrete sidewalks (skip curb at RVS gate opening!)
            if sw_w > 0.2 && cls <= 3 {
                let cur_h = 0.12;
                let cw = hw + sw_w;
                let ya_sw = ya + cur_h;
                let yb_sw = yb + cur_h;
                let ya_bt = ya - 0.26;
                let yb_bt = yb - 0.26;
                for side in [-1.0_f32, 1.0_f32] {
                    let smx = (ax + bx) * 0.5 + nx * (hw + sw_w * 0.5) * side;
                    let smz = (az + bz) * 0.5 + nz * (hw + sw_w * 0.5) * side;
                    let rlx_g = (smx - 3025.0) * (-0.262_f32).cos() - (smz + 4382.0) * (-0.262_f32).sin();
                    let rlz_g = (smx - 3025.0) * (-0.262_f32).sin() + (smz + 4382.0) * (-0.262_f32).cos();
                    if (rlx_g - 12.0).abs() < 8.6 && rlz_g > 42.0 && rlz_g < 58.0 {
                        continue;
                    }
                    let s_in_a = (ax + nx * hw * side, ya_sw, az + nz * hw * side);
                    let s_in_b = (bx + nx * hw * side, yb_sw, bz + nz * hw * side);
                    let s_out_a = (ax + nx * cw * side, ya_sw, az + nz * cw * side);
                    let s_out_b = (bx + nx * cw * side, yb_sw, bz + nz * cw * side);
                    let c_bot_a = (ax + nx * hw * side, ya_bt, az + nz * hw * side);
                    let c_bot_b = (bx + nx * hw * side, yb_bt, bz + nz * hw * side);
                    if side > 0.0 {
                        m.push_flat_quad_y(s_out_a, s_in_a, s_in_b, s_out_b, walk_col, -5.0);
                        m.push_quad(
                            Vec3::new(c_bot_a.0, c_bot_a.1, c_bot_a.2),
                            Vec3::new(c_bot_b.0, c_bot_b.1, c_bot_b.2),
                            Vec3::new(s_in_b.0, s_in_b.1, s_in_b.2),
                            Vec3::new(s_in_a.0, s_in_a.1, s_in_a.2),
                            curb_face_col,
                            0.0,
                        );
                    } else {
                        m.push_flat_quad_y(s_in_a, s_out_a, s_out_b, s_in_b, walk_col, -5.0);
                        m.push_quad(
                            Vec3::new(c_bot_b.0, c_bot_b.1, c_bot_b.2),
                            Vec3::new(c_bot_a.0, c_bot_a.1, c_bot_a.2),
                            Vec3::new(s_in_a.0, s_in_a.1, s_in_a.2),
                            Vec3::new(s_in_b.0, s_in_b.1, s_in_b.2),
                            curb_face_col,
                            0.0,
                        );
                    }
                }
            }

            if cls <= 3 {
                let eo = hw - 0.26;
                for side in [-1.0_f32, 1.0_f32] {
                    let e0 = eo * side - 0.065;
                    let e1 = eo * side + 0.065;
                    m.push_flat_quad_y(
                        (ax + nx * e1, ya + 0.024, az + nz * e1),
                        (ax + nx * e0, ya + 0.024, az + nz * e0),
                        (bx + nx * e0, yb + 0.024, bz + nz * e0),
                        (bx + nx * e1, yb + 0.024, bz + nz * e1),
                        edge_white,
                        0.08,
                    );
                }
            }
            if !has_median {
                if let Some(dc) = dash {
                    let period = 6.5_f32;
                    let dash_len = 2.8_f32;
                    let mut t = 0.0_f32;
                    let mut guard = 0u32;
                    while t < len && guard < 48 {
                        guard += 1;
                        let phase = (acc_dist + t).rem_euclid(period);
                        if phase < dash_len {
                            let rem = dash_len - phase;
                            let s0 = t / len;
                            let s1 = (t + rem).min(len) / len;
                            if (s1 - s0) * len > 0.25 {
                                let p0x = ax + dx * s0;
                                let p0z = az + dz * s0;
                                let p1x = ax + dx * s1;
                                let p1z = az + dz * s1;
                                let y0 = ya + (yb - ya) * s0 + 0.026;
                                let y1 = ya + (yb - ya) * s1 + 0.026;
                                m.push_flat_quad_y(
                                    (p0x + nx * 0.11, y0, p0z + nz * 0.11),
                                    (p0x - nx * 0.11, y0, p0z - nz * 0.11),
                                    (p1x - nx * 0.11, y1, p1z - nz * 0.11),
                                    (p1x + nx * 0.11, y1, p1z + nz * 0.11),
                                    dc,
                                    0.12,
                                );
                            }
                            t += rem.max(0.25);
                        } else {
                            t += (period - phase).max(0.25);
                        }
                    }
                }
            }
            acc_dist += len;
        }
        if cls <= 3 && pts.len() >= 3 {
            traffic_paths.push(RoadPath { cls, hw, pts: pts.clone() });
        }
    }

    // 2. Round asphalt junction pads
    for _ in 0..junc_count {
        if p + 14 > raw.len() {
            break;
        }
        let jx = read_f32(raw, p);
        let jz = read_f32(raw, p + 4);
        let hw = read_f32(raw, p + 8);
        let cls = raw[p + 12];
        let is_cross = raw[p + 13] != 0;
        p += 14;
        let jy = hfn(jx, jz) + ROAD_Y_OFF + match cls {
            0 => 0.015,
            1 => 0.011,
            2 => 0.008,
            3 => 0.004,
            _ => -0.003,
        };
        let jcol = match cls {
            0 => [0.055, 0.060, 0.068],
            1 => [0.060, 0.065, 0.074],
            2 => [0.066, 0.071, 0.080],
            3 => [0.074, 0.078, 0.086],
            _ => [0.088, 0.092, 0.100],
        };
        let rad = hw + 0.35;
        let segs = 10usize;
        let center_idx = m.push_vert(Vec3::new(jx, jy, jz), Vec3::new(0.0, 1.0, 0.0), jcol, -2.0);
        let mut ring = Vec::with_capacity(segs);
        for s in 0..segs {
            let a = (s as f32 / segs as f32) * 2.0 * PI;
            ring.push(m.push_vert(Vec3::new(jx + a.cos() * rad, jy, jz + a.sin() * rad), Vec3::new(0.0, 1.0, 0.0), jcol, -2.0));
        }
        for s in 0..segs {
            m.indices.extend_from_slice(&[center_idx, ring[(s + 1) % segs], ring[s]]);
        }
        if is_cross {
            for k in -2..=2 {
                let off = k as f32 * 0.9;
                m.push_flat_quad_y(
                    (jx + off - 0.18, jy + 0.022, jz - hw * 0.65),
                    (jx + off + 0.18, jy + 0.022, jz - hw * 0.65),
                    (jx + off + 0.18, jy + 0.022, jz - hw * 0.65 + 1.5),
                    (jx + off - 0.18, jy + 0.022, jz - hw * 0.65 + 1.5),
                    edge_white,
                    0.06,
                );
            }
        }
    }

    // 3. ALL Classified Lifelike Buildings (houses, shops, banks, schools, hospitals, mandirs, masjids, churches, gurudwaras!)
    for _ in 0..bldg_count {
        if p + 34 > raw.len() {
            break;
        }
        let h_m = read_f32(raw, p);
        let style = raw[p + 4];
        let roof = raw[p + 5];
        let flags = raw[p + 6];
        let cseed = raw[p + 7];
        let n = read_u16(raw, p + 8) as usize;
        let obb = Obb {
            cx: read_f32(raw, p + 10),
            cz: read_f32(raw, p + 14),
            cos_y: read_f32(raw, p + 18),
            sin_y: read_f32(raw, p + 22),
            hx: read_f32(raw, p + 26).max(0.6),
            hz: read_f32(raw, p + 30).max(0.6),
        };
        p += 34;
        if p + n * 8 > raw.len() {
            break;
        }
        pts.clear();
        let mut min_y = f32::MAX;
        for _ in 0..n {
            let x = read_f32(raw, p);
            let z = read_f32(raw, p + 4);
            p += 8;
            let hy = hfn(x, z);
            if hy < min_y {
                min_y = hy;
            }
            pts.push((x, z));
        }
        if pts.len() < 3 {
            continue;
        }
        add_building_detailed(&mut m, &pts, min_y - 0.15, h_m, style, roof, flags, cseed, &obb);
        colliders.obbs.push(obb);
    }

    // 4. Grass / Forest / Park polygons
    for _ in 0..grass_count {
        if p + 4 > raw.len() {
            break;
        }
        let kind = raw[p];
        let n = read_u16(raw, p + 2) as usize;
        p += 4;
        if p + n * 8 > raw.len() {
            break;
        }
        pts.clear();
        for _ in 0..n {
            pts.push((read_f32(raw, p), read_f32(raw, p + 4)));
            p += 8;
        }
        if pts.len() >= 3 {
            let col = if kind == 1 { [0.044, 0.148, 0.042] } else { [0.078, 0.228, 0.062] };
            add_terrain_poly(&mut m, &pts, 0.032, col, -6.0, &hfn);
        }
    }

    // 5. Water Polygons (Subarnarekha River, Dimna Lake, ponds!)
    for _ in 0..water_count {
        if p + 4 > raw.len() {
            break;
        }
        let kind = raw[p];
        let n = read_u16(raw, p + 2) as usize;
        p += 4;
        if p + n * 8 > raw.len() {
            break;
        }
        pts.clear();
        let mut min_wy = f32::MAX;
        for _ in 0..n {
            let x = read_f32(raw, p);
            let z = read_f32(raw, p + 4);
            p += 8;
            let wy = hfn(x, z);
            if wy < min_wy {
                min_wy = wy;
            }
            pts.push((x, z));
        }
        if pts.len() >= 3 {
            let col = if kind == 1 { [0.07, 0.34, 0.50] } else { [0.055, 0.20, 0.30] };
            m.add_flat_poly(&pts, min_wy + 0.05, col, -1.0);
        }
    }

    // 6. Organic Branching Trees + solid Circle trunk colliders
    for _ in 0..tree_count {
        if p + 16 > raw.len() {
            break;
        }
        let tx = read_f32(raw, p);
        let tz = read_f32(raw, p + 4);
        let sc = read_f32(raw, p + 8);
        let seed = read_u32(raw, p + 12);
        p += 16;
        add_lean_organic_tree(&mut m, tx, hfn(tx, tz), tz, sc, seed);
        colliders.circles.push(Circle { cx: tx, cz: tz, r: (0.42 * sc).clamp(0.32, 0.72) });
    }

    // 7. Sidewalk Streetlamps
    for _ in 0..lamp_count {
        if p + 12 > raw.len() {
            break;
        }
        let lx = read_f32(raw, p);
        let lz = read_f32(raw, p + 4);
        let yaw = read_f32(raw, p + 8);
        p += 12;
        add_streetlamp(&mut m, lx, hfn(lx, lz) + 0.16, lz, yaw);
        colliders.circles.push(Circle { cx: lx, cz: lz, r: 0.24 });
    }

    // 8. Indian Concrete Electric Utility Poles
    for _ in 0..pole_count {
        if p + 12 > raw.len() {
            break;
        }
        let px = read_f32(raw, p);
        let pz = read_f32(raw, p + 4);
        let yaw = read_f32(raw, p + 8);
        p += 12;
        add_utility_pole(&mut m, px, hfn(px, pz) + 0.10, pz, yaw);
        colliders.circles.push(Circle { cx: px, cz: pz, r: 0.22 });
    }

    // 9. Real Overture Infrastructure (Power Towers, Water Towers, Dimna Dam)
    for _ in 0..infra_count {
        if p + 20 > raw.len() {
            break;
        }
        let kind = raw[p];
        let x = read_f32(raw, p + 4);
        let z = read_f32(raw, p + 8);
        let yaw = read_f32(raw, p + 12);
        let sc = read_f32(raw, p + 16);
        p += 20;
        add_infra_prop(&mut m, &mut colliders, kind, x, hfn(x, z), z, yaw, sc);
    }

    Ok(FocusScene {
        mesh: m,
        colliders,
        traffic_paths,
        bridge_decks,
    })
}
