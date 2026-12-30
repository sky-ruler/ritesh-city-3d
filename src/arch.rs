//! Lifelike Jamshedpur / Mango & Dimna Architectural Geometry Builder.
//! Builds distinct multi-part 3D structures for every single real building class:
//!   0 = Indian Residential House (8 pastel palettes, floor chhajjas, parapet, mumty, Sintex tank)
//!   1 = Shop / Market / Showroom (rolling shutters, striped awnings, lit fascia signboards)
//!   2 = Bank / ATM / Office (glass/ACP corporate cladding, entrance canopy, lit header)
//!   3 = School / College / Academy (corridor floor bands + steel safety grille)
//!   4 = Hospital / Clinic (clinical white/teal + glowing 3D Red Cross + canopy)
//!   5 = Hindu Temple / Mandir (stepped plinth, mandap porch, Nagara shikhara, kalash, flag)
//!   6 = Apartment / Enclave / Hotel (wraparound balcony slabs, lift mumty, tanks)
//!   7 = Mosque / Masjid (arched facade, bulbous white dome, twin corner minarets)
//!   8 = Church (pitched nave, bell steeple tower, glowing white 3D Cross)
//!   9 = Gurudwara (marble hall, golden fluted dome, saffron Nishan Sahib)
//! Plus real concrete box-girder bridges with piers/parapets/lamps, black/yellow road medians,
//! concrete electric utility poles, power towers, water towers, and Dimna Dam crest blocks.

use std::f32::consts::PI;

use crate::collision::{Colliders, Obb};
use crate::math::Vec3;
use crate::mesh::MeshBuilder;

#[allow(clippy::too_many_arguments)]
pub fn add_building_detailed(
    m: &mut MeshBuilder,
    pts: &[(f32, f32)],
    base_y: f32,
    h_m: f32,
    style: u8,
    roof: u8,
    flags: u8,
    cseed: u8,
    obb: &Obb,
) {
    if pts.len() < 3 {
        return;
    }

    // Authentic Mango / Jamshedpur architectural plaster palettes
    let house_palettes: [[f32; 3]; 8] = [
        [0.64, 0.58, 0.46], // Warm cream
        [0.68, 0.60, 0.34], // Butter yellow
        [0.62, 0.44, 0.34], // Soft terracotta
        [0.54, 0.58, 0.52], // Pale sage
        [0.48, 0.56, 0.64], // Powder blue
        [0.66, 0.50, 0.46], // Dusty peach/rose
        [0.58, 0.56, 0.54], // Concrete stone
        [0.70, 0.66, 0.58], // Off-white stucco
    ];
    let awning_cols: [[f32; 3]; 6] = [
        [0.72, 0.16, 0.14], // Crimson red
        [0.14, 0.34, 0.66], // Royal blue
        [0.84, 0.42, 0.08], // Saffron orange
        [0.10, 0.46, 0.24], // Emerald green
        [0.48, 0.12, 0.18], // Maroon
        [0.14, 0.48, 0.58], // Teal
    ];
    let pi = (cseed as usize) % house_palettes.len();
    let ai = (cseed as usize) % awning_cols.len();

    let (base_col, roof_col, trim_col) = match style {
        1 => (house_palettes[(pi + 2) % 8], [0.30, 0.29, 0.27], awning_cols[ai]),
        2 => ([0.28, 0.36, 0.46], [0.22, 0.25, 0.30], [0.14, 0.48, 0.72]),
        3 => ([0.72, 0.65, 0.48], [0.36, 0.22, 0.16], [0.58, 0.22, 0.16]),
        4 => ([0.78, 0.80, 0.79], [0.24, 0.44, 0.48], [0.14, 0.52, 0.56]),
        5 => ([0.82, 0.62, 0.36], [0.80, 0.34, 0.12], [0.74, 0.18, 0.12]),
        6 => (house_palettes[(pi + 5) % 8], [0.32, 0.30, 0.28], [0.46, 0.40, 0.34]),
        7 => ([0.84, 0.84, 0.82], [0.78, 0.80, 0.78], [0.08, 0.44, 0.22]),
        8 => ([0.80, 0.77, 0.70], [0.50, 0.22, 0.16], [0.44, 0.36, 0.28]),
        9 => ([0.88, 0.87, 0.84], [0.84, 0.82, 0.78], [0.88, 0.54, 0.08]),
        _ => (house_palettes[pi], [0.34, 0.32, 0.30], [0.50, 0.46, 0.40]),
    };

    // Main extruded body seated deeply into terrain (never floats on slopes!)
    let mut oriented: Vec<(f32, f32)> = if signed_area_xz(pts) >= 0.0 {
        pts.to_vec()
    } else {
        pts.iter().copied().rev().collect()
    };
    if oriented.len() > 24 {
        oriented.truncate(24);
    }
    let n = oriented.len();
    let y0 = base_y - 1.4;
    let y1 = base_y + h_m;

    let wall_emit = -3.0;
    for i in 0..n {
        let (ax, az) = oriented[i];
        let (bx, bz) = oriented[(i + 1) % n];
        let dx = bx - ax;
        let dz = bz - az;
        let len = (dx * dx + dz * dz).sqrt();
        if len < 0.22 {
            continue;
        }
        let wn = Vec3::new(dz / len, 0.0, -dx / len);
        let i0 = m.push_vert(Vec3::new(ax, y0, az), wn, base_col, wall_emit);
        let i1 = m.push_vert(Vec3::new(bx, y0, bz), wn, base_col, wall_emit);
        let i2 = m.push_vert(Vec3::new(bx, y1, bz), wn, base_col, wall_emit);
        let i3 = m.push_vert(Vec3::new(ax, y1, az), wn, base_col, wall_emit);
        m.indices.extend_from_slice(&[i0, i2, i1, i0, i3, i2]);
    }

    // Flat top deck / ceiling (unless pitched replaces visual top)
    let cx = oriented.iter().map(|p| p.0).sum::<f32>() / n as f32;
    let cz = oriented.iter().map(|p| p.1).sum::<f32>() / n as f32;
    // Correct yaw matching MeshBuilder::add_box_yaw (local +X -> (cos y, -sin y))
    // In OBB: cos_y = cos(-best_ang), sin_y = sin(-best_ang), so best_ang = atan2(-sin_y, cos_y).
    // add_box_yaw uses R_y(yaw) where local +X goes to (cos(yaw), -sin(yaw)), so yaw = -best_ang = atan2(sin_y, cos_y)!
    let yaw = obb.sin_y.atan2(obb.cos_y);
    let sx = (obb.hx * 2.0).max(2.0);
    let sz = (obb.hz * 2.0).max(2.0);
    let ocx = obb.cx;
    let ocz = obb.cz;

    // Helper: emit a crisp ledge/trim band hugging EVERY actual polygon wall edge outward!
    let add_poly_band = |m: &mut MeshBuilder, y_mid: f32, thick_h: f32, proj_out: f32, col: [f32; 3], emit: f32| {
        let half_h = thick_h * 0.5;
        for i in 0..n {
            let (ax, az) = oriented[i];
            let (bx, bz) = oriented[(i + 1) % n];
            let dx = bx - ax;
            let dz = bz - az;
            let len = (dx * dx + dz * dz).sqrt();
            if len < 0.7 {
                continue;
            }
            let nx = dz / len;
            let nz = -dx / len;
            let oa = (ax + nx * proj_out, az + nz * proj_out);
            let ob = (bx + nx * proj_out, bz + nz * proj_out);
            let wn = Vec3::new(nx, 0.0, nz);
            // Outer vertical fascia face
            let i0 = m.push_vert(Vec3::new(oa.0, y_mid - half_h, oa.1), wn, col, emit);
            let i1 = m.push_vert(Vec3::new(ob.0, y_mid - half_h, ob.1), wn, col, emit);
            let i2 = m.push_vert(Vec3::new(ob.0, y_mid + half_h, ob.1), wn, col, emit);
            let i3 = m.push_vert(Vec3::new(oa.0, y_mid + half_h, oa.1), wn, col, emit);
            m.indices.extend_from_slice(&[i0, i2, i1, i0, i3, i2]);
            // Top horizontal face
            m.push_flat_quad_y(
                (ax, y_mid + half_h, az),
                (oa.0, y_mid + half_h, oa.1),
                (ob.0, y_mid + half_h, ob.1),
                (bx, y_mid + half_h, bz),
                col,
                emit,
            );
            // Underside soffit face
            m.push_flat_quad_y(
                (oa.0, y_mid - half_h, oa.1),
                (ax, y_mid - half_h, az),
                (bx, y_mid - half_h, bz),
                (ob.0, y_mid - half_h, ob.1),
                [col[0] * 0.72, col[1] * 0.72, col[2] * 0.72],
                0.0,
            );
        }
    };

    if roof == 1 {
        // Corrugated steel / terracotta pitched gable or hip roof with eaves overhang
        let rcol = if (cseed & 2) == 0 { [0.56, 0.24, 0.16] } else { [0.28, 0.34, 0.38] };
        let peak = y1 + (sz.min(sx) * 0.28).clamp(1.1, 2.4);
        for i in 0..n {
            let (ax, az) = oriented[i];
            let (bx, bz) = oriented[(i + 1) % n];
            m.push_tri(Vec3::new(ax, y1, az), Vec3::new(cx, peak, cz), Vec3::new(bx, y1, bz), rcol, 0.0);
        }
    } else {
        m.add_flat_poly(&oriented, y1, roof_col, -3.0);
        // Exact polygon-edge parapet coping rim (zero floating corners!)
        if h_m >= 3.2 && n <= 16 {
            let ph = if style == 5 || style == 7 || style == 9 { 0.85 } else { 0.56 };
            add_poly_band(m, y1 + ph * 0.5, ph, 0.20, trim_col, 0.0);
        }
    }

    // Type-specific lifelike architectural details (all hugging exact polygon edges!)
    match style {
        5 => {
            // === HINDU TEMPLE (MANDIR) ===
            let saffron = [0.88, 0.42, 0.08];
            let vermilion = [0.76, 0.18, 0.12];
            let gold = [0.95, 0.76, 0.18];
            let w_base = (sx.min(sz) * 0.58).clamp(2.8, 7.2);
            add_poly_band(m, base_y + 0.55, 1.1, 0.18, vermilion, 0.0);
            add_poly_band(m, base_y + 1.25, 0.28, 0.24, [0.92, 0.90, 0.86], 0.0);
            let tiers = 5usize;
            let mut ty = y1;
            for ti in 0..tiers {
                let frac = ti as f32 / tiers as f32;
                let tw = w_base * (1.0 - frac * 0.72);
                let th = (1.15 - frac * 0.12).max(0.65);
                let tcol = if ti % 2 == 0 { saffron } else { vermilion };
                m.add_box_yaw(Vec3::new(cx, ty + th * 0.5, cz), Vec3::new(tw, th, tw), yaw, tcol, 0.0);
                m.add_box_yaw(Vec3::new(cx, ty + th, cz), Vec3::new(tw * 1.08, 0.18, tw * 1.08), yaw, [0.94, 0.86, 0.68], 0.0);
                ty += th + 0.14;
            }
            m.add_cylinder(Vec3::new(cx, ty, cz), w_base * 0.19, w_base * 0.14, 0.45, 8, gold, 0.22);
            m.add_cylinder(Vec3::new(cx, ty + 0.45, cz), w_base * 0.09, 0.06, 1.15, 6, gold, 0.35);
            m.add_cylinder(Vec3::new(cx, ty + 1.55, cz), 0.06, 0.04, 2.2, 5, [0.85, 0.72, 0.24], 0.0);
            m.add_box_yaw(Vec3::new(cx + 0.75, ty + 3.25, cz), Vec3::new(1.5, 0.85, 0.08), yaw, [0.96, 0.36, 0.04], 0.35);
        }
        7 => {
            // === MOSQUE (MASJID) ===
            let white = [0.92, 0.92, 0.90];
            let green = [0.06, 0.44, 0.22];
            let gold = [0.95, 0.78, 0.20];
            let d_r = (sx.min(sz) * 0.32).clamp(1.8, 4.4);
            m.add_cylinder(Vec3::new(cx, y1, cz), d_r * 0.95, d_r * 0.95, 1.2, 8, green, 0.0);
            m.add_cylinder(Vec3::new(cx, y1 + 1.2, cz), d_r * 0.98, d_r * 1.06, d_r * 0.55, 8, white, 0.0);
            m.add_cylinder(Vec3::new(cx, y1 + 1.2 + d_r * 0.55, cz), d_r * 1.06, d_r * 0.52, d_r * 0.72, 8, white, 0.0);
            m.add_cylinder(Vec3::new(cx, y1 + 1.2 + d_r * 1.27, cz), d_r * 0.52, 0.08, d_r * 0.42, 8, white, 0.0);
            m.add_cylinder(Vec3::new(cx, y1 + 1.2 + d_r * 1.69, cz), 0.14, 0.04, 1.2, 5, gold, 0.30);
            // Place twin minarets on actual opposite polygon corners (never floating!)
            let p_a = oriented[0];
            let p_b = oriented[n / 2];
            for (mx, mz) in [p_a, p_b] {
                let ix = mx + (cx - mx) * 0.16;
                let iz = mz + (cz - mz) * 0.16;
                let mh = 6.2 + d_r * 0.9;
                m.add_cylinder(Vec3::new(ix, y1, iz), 0.72, 0.52, mh, 7, white, 0.0);
                m.add_cylinder(Vec3::new(ix, y1 + mh * 0.58, iz), 0.96, 0.96, 0.32, 7, green, 0.0);
                m.add_cylinder(Vec3::new(ix, y1 + mh, iz), 0.78, 0.12, 1.15, 7, green, 0.0);
                m.add_cylinder(Vec3::new(ix, y1 + mh + 1.15, iz), 0.08, 0.03, 0.8, 5, gold, 0.30);
            }
        }
        8 => {
            // === CHURCH ===
            let white = [0.94, 0.94, 0.92];
            let tw = (sx.min(sz) * 0.32).clamp(2.2, 3.6);
            m.add_box_yaw(Vec3::new(cx, y1 + 2.8, cz), Vec3::new(tw, 5.6, tw), yaw, [0.84, 0.82, 0.76], 0.0);
            m.add_box_yaw(Vec3::new(cx, y1 + 5.7, cz), Vec3::new(tw * 1.14, 0.35, tw * 1.14), yaw, trim_col, 0.0);
            m.add_cylinder(Vec3::new(cx, y1 + 5.85, cz), tw * 0.58, 0.18, 3.4, 4, [0.48, 0.22, 0.16], 0.0);
            m.add_box_yaw(Vec3::new(cx, y1 + 10.2, cz), Vec3::new(0.24, 2.2, 0.24), yaw, white, 0.65);
            m.add_box_yaw(Vec3::new(cx, y1 + 10.6, cz), Vec3::new(1.35, 0.24, 0.24), yaw, white, 0.65);
        }
        9 => {
            // === GURUDWARA ===
            let white = [0.95, 0.95, 0.93];
            let gold = [0.96, 0.74, 0.12];
            let saffron = [0.96, 0.44, 0.04];
            let d_r = (sx.min(sz) * 0.32).clamp(2.0, 4.2);
            m.add_cylinder(Vec3::new(cx, y1, cz), d_r * 1.02, d_r * 1.02, 0.8, 8, white, 0.0);
            m.add_cylinder(Vec3::new(cx, y1 + 0.8, cz), d_r, d_r * 0.78, d_r * 0.9, 8, gold, 0.22);
            m.add_cylinder(Vec3::new(cx, y1 + 0.8 + d_r * 0.9, cz), d_r * 0.78, 0.10, d_r * 0.55, 8, gold, 0.28);
            let p0 = oriented[0];
            let fx = p0.0 + (p0.0 - cx) * 0.12;
            let fz = p0.1 + (p0.1 - cz) * 0.12;
            m.add_cylinder(Vec3::new(fx, base_y - 0.5, fz), 0.18, 0.10, h_m + 6.5, 6, saffron, 0.15);
            m.add_box_yaw(Vec3::new(fx + 0.85, base_y + h_m + 5.2, fz), Vec3::new(1.7, 1.0, 0.09), yaw, saffron, 0.25);
        }
        1 => {
            // === SHOP / MARKET / SHOWROOM / RESTAURANT ===
            // Exact polygon-edge ground-floor rolling shutters + colored corrugated awning + lit fascia signboard!
            let shutter = [0.22, 0.26, 0.30];
            let sign_glow = if (cseed % 3) == 0 {
                [0.98, 0.82, 0.44]
            } else if (cseed % 3) == 1 {
                [0.36, 0.86, 0.98]
            } else {
                [0.96, 0.94, 0.90]
            };
            add_poly_band(m, base_y + 1.35, 2.50, 0.10, shutter, 0.0);
            add_poly_band(m, base_y + 2.86, 0.22, 0.95, trim_col, 0.0);
            add_poly_band(m, base_y + 3.45, 0.68, 0.18, sign_glow, 0.48);
        }
        2 => {
            // === BANK / ATM / OFFICE ===
            add_poly_band(m, base_y + 3.35, 0.72, 0.24, [0.18, 0.62, 0.92], 0.42);
            add_poly_band(m, y1 - 0.55, 0.65, 0.18, [0.12, 0.24, 0.38], 0.0);
        }
        4 => {
            // === HOSPITAL / CLINIC ===
            let teal = [0.12, 0.54, 0.58];
            let cross_red = [0.92, 0.14, 0.14];
            add_poly_band(m, y1 - 0.58, 0.76, 0.22, teal, 0.0);
            // Glowing 3D Red Cross mounted flush on the longest wall midpoint!
            let mut best_len = 0.0_f32;
            let mut best_edge = (oriented[0], oriented[1]);
            for i in 0..n {
                let a = oriented[i];
                let b = oriented[(i + 1) % n];
                let ln = (b.0 - a.0).hypot(b.1 - a.1);
                if ln > best_len { best_len = ln; best_edge = (a, b); }
            }
            let (a, b) = best_edge;
            let ln = best_len.max(0.1);
            let nx = (b.1 - a.1) / ln;
            let nz = -(b.0 - a.0) / ln;
            let rx = (a.0 + b.0) * 0.5 + nx * 0.20;
            let rz = (a.1 + b.1) * 0.5 + nz * 0.20;
            let eyaw = (b.0 - a.0).atan2(b.1 - a.1);
            let cy_cross = (y1 - 1.8).max(base_y + 3.2);
            m.add_box_yaw(Vec3::new(rx, cy_cross, rz), Vec3::new(0.18, 1.55, 0.45), eyaw, cross_red, 0.65);
            m.add_box_yaw(Vec3::new(rx, cy_cross, rz), Vec3::new(0.18, 0.45, 1.55), eyaw, cross_red, 0.65);
        }
        6 => {
            // === APARTMENT / ENCLAVE / HOTEL ===
            // Exact polygon-edge projecting floor balcony slabs every 3.2m (zero overhang!)
            let slab_col = [0.76, 0.75, 0.72];
            let floors = ((h_m / 3.2).floor() as i32).min(6);
            for f in 1..floors {
                add_poly_band(m, base_y + f as f32 * 3.2, 0.22, 0.34, slab_col, 0.0);
            }
        }
        _ => {
            // === INDIAN RESIDENTIAL HOUSE ===
            if h_m >= 5.6 && roof == 0 {
                let chh = [0.76, 0.74, 0.70];
                let floors = ((h_m / 3.1).floor() as i32).min(4);
                for f in 1..floors {
                    add_poly_band(m, base_y + f as f32 * 3.1, 0.16, 0.22, chh, 0.0);
                }
            }
        }
    }

    // Authentic Indian rooftop details seated directly around real centroid `(cx, cz)`!
    if roof == 0 && style != 5 && style != 7 && style != 8 && style != 9 {
        if (flags & 2) != 0 && sx >= 5.4 && sz >= 5.4 {
            let mx = cx + (ocx - cx) * 0.25;
            let mz = cz + (ocz - cz) * 0.25;
            m.add_box_yaw(Vec3::new(mx, y1 + 1.35, mz), Vec3::new(2.4, 2.7, 2.7), yaw, base_col, 0.0);
            m.add_box_yaw(Vec3::new(mx, y1 + 2.75, mz), Vec3::new(2.75, 0.22, 3.05), yaw, [0.42, 0.40, 0.38], 0.0);
        }
        if (flags & 1) != 0 && sx >= 3.8 && sz >= 3.8 {
            let tcol = match cseed % 3 {
                0 => [0.10, 0.34, 0.62],
                1 => [0.12, 0.13, 0.15],
                _ => [0.84, 0.84, 0.82],
            };
            m.add_cylinder(Vec3::new(cx + 1.2, y1 + 0.05, cz + 0.8), 0.56, 0.56, 1.15, 6, tcol, 0.0);
        }
    }
}

/// Real elevated concrete box-girder bridge with linear abutment-to-abutment deck slope,
/// deep piers descending cleanly into Subarnarekha/stream beds, concrete crash parapets,
/// steel top guardrails, bridge streetlamps, and solid OBB guardrails!
#[allow(clippy::too_many_arguments)]
pub fn add_bridge_span<F: Fn(f32, f32) -> f32>(
    m: &mut MeshBuilder,
    col: &mut Colliders,
    pts: &[(f32, f32)],
    hw: f32,
    cls: u8,
    hfn: &F,
) {
    if pts.len() < 2 {
        return;
    }
    let y_start = hfn(pts[0].0, pts[0].1) + crate::focus::ROAD_Y_OFF;
    let y_end = hfn(pts[pts.len() - 1].0, pts[pts.len() - 1].1) + crate::focus::ROAD_Y_OFF;
    let mut total_len = 0.0_f32;
    let mut cum_len = Vec::with_capacity(pts.len());
    cum_len.push(0.0_f32);
    for i in 0..pts.len() - 1 {
        let l = (pts[i + 1].0 - pts[i].0).hypot(pts[i + 1].1 - pts[i].1);
        total_len += l;
        cum_len.push(total_len);
    }
    if total_len < 1.5 {
        return;
    }
    let crown_lift = if total_len > 60.0 { 3.6 } else { 1.4 };
    let deck_h_at = |t: f32| -> f32 { y_start + (y_end - y_start) * t + (t * PI).sin() * crown_lift };

    let conc_deck = [0.54, 0.52, 0.48];
    let conc_pier = [0.42, 0.41, 0.39];
    let parapet_col = [0.70, 0.69, 0.65];
    let rail_col = [0.22, 0.25, 0.28];
    let asph_col = [0.058, 0.062, 0.070];
    let dash_col = [0.95, 0.72, 0.22];
    let edge_col = [0.86, 0.87, 0.88];

    let mut next_pier = 18.0_f32;
    let mut next_lamp = 14.0_f32;
    for i in 0..pts.len() - 1 {
        let (ax, az) = pts[i];
        let (bx, bz) = pts[i + 1];
        let dx = bx - ax;
        let dz = bz - az;
        let len = dx.hypot(dz);
        if len < 0.2 {
            continue;
        }
        let nx = -dz / len;
        let nz = dx / len;
        let t0 = cum_len[i] / total_len;
        let t1 = cum_len[i + 1] / total_len;
        let ya = deck_h_at(t0);
        let yb = deck_h_at(t1);
        let thick = 0.95;

        // Top asphalt roadway
        m.push_flat_quad_y(
            (ax + nx * hw, ya, az + nz * hw),
            (ax - nx * hw, ya, az - nz * hw),
            (bx - nx * hw, yb, bz - nz * hw),
            (bx + nx * hw, yb, bz + nz * hw),
            asph_col,
            -2.0,
        );
        // Box-girder underside & concrete fascia sides
        m.push_flat_quad_y(
            (ax - nx * hw, ya - thick, az - nz * hw),
            (ax + nx * hw, ya - thick, az + nz * hw),
            (bx + nx * hw, yb - thick, bz + nz * hw),
            (bx - nx * hw, yb - thick, bz - nz * hw),
            conc_pier,
            0.0,
        );
        for side in [-1.0_f32, 1.0_f32] {
            let ex = nx * (hw + 0.35) * side;
            let ez = nz * (hw + 0.35) * side;
            // Side girder beam
            m.push_quad(
                Vec3::new(ax + ex, ya - thick, az + ez),
                Vec3::new(bx + ex, yb - thick, bz + ez),
                Vec3::new(bx + ex, yb + 0.12, bz + ez),
                Vec3::new(ax + ex, ya + 0.12, az + ez),
                conc_deck,
                0.0,
            );
            // Concrete crash parapet + steel handrail
            let mx = (ax + bx) * 0.5 + nx * (hw + 0.25) * side;
            let mz = (az + bz) * 0.5 + nz * (hw + 0.25) * side;
            let my = (ya + yb) * 0.5;
            let syaw = dx.atan2(dz);
            m.add_box_yaw(Vec3::new(mx, my + 0.52, mz), Vec3::new(0.42, 0.96, len + 0.15), syaw, parapet_col, 0.0);
            m.add_box_yaw(Vec3::new(mx, my + 1.16, mz), Vec3::new(0.14, 0.10, len + 0.15), syaw, rail_col, 0.0);
            // Solid parapet OBB so vehicles cannot fly off Mango Bridge into Subarnarekha!
            col.obbs.push(Obb::from_yaw(mx, mz, syaw, 0.28, len * 0.52));
        }

        // Crisp road edge lines + centerline
        if cls <= 3 {
            for side in [-1.0_f32, 1.0_f32] {
                let e0 = (hw - 0.32) * side - 0.07;
                let e1 = (hw - 0.32) * side + 0.07;
                m.push_flat_quad_y(
                    (ax + nx * e1, ya + 0.025, az + nz * e1),
                    (ax + nx * e0, ya + 0.025, az + nz * e0),
                    (bx + nx * e0, yb + 0.025, bz + nz * e0),
                    (bx + nx * e1, yb + 0.025, bz + nz * e1),
                    edge_col,
                    0.08,
                );
            }
            if cls <= 2 {
                m.push_flat_quad_y(
                    (ax + nx * 0.10, ya + 0.028, az + nz * 0.10),
                    (ax - nx * 0.10, ya + 0.028, az - nz * 0.10),
                    (bx - nx * 0.10, yb + 0.028, bz - nz * 0.10),
                    (bx + nx * 0.10, yb + 0.028, bz + nz * 0.10),
                    dash_col,
                    0.12,
                );
            }
        }

        // Cylindrical concrete support piers descending deeply into river/nallah bed!
        while total_len > 22.0 && cum_len[i] + len >= next_pier && next_pier < total_len - 10.0 {
            let s = (next_pier - cum_len[i]) / len;
            let px = ax + dx * s;
            let pz = az + dz * s;
            let py_top = ya + (yb - ya) * s - thick * 0.8;
            let py_bot = hfn(px, pz) - 4.0;
            let ph = (py_top - py_bot).max(2.0);
            for side in [-0.62_f32, 0.62_f32] {
                m.add_cylinder(
                    Vec3::new(px + nx * hw * side, py_bot, pz + nz * hw * side),
                    0.95,
                    0.82,
                    ph,
                    7,
                    conc_pier,
                    0.0,
                );
            }
            // Cross pier cap beam
            let syaw = dx.atan2(dz);
            m.add_box_yaw(Vec3::new(px, py_top - 0.55, pz), Vec3::new(hw * 2.0, 1.15, 1.65), syaw, conc_deck, 0.0);
            next_pier += 28.0;
        }

        // Bridge parapet streetlamps
        while cum_len[i] + len >= next_lamp && next_lamp < total_len - 6.0 {
            let s = (next_lamp - cum_len[i]) / len;
            let lx = ax + dx * s + nx * (hw + 0.25);
            let lz = az + dz * s + nz * (hw + 0.25);
            let ly = ya + (yb - ya) * s + 1.0;
            m.add_cylinder(Vec3::new(lx, ly, lz), 0.11, 0.07, 4.8, 5, rail_col, 0.0);
            m.add_box_yaw(Vec3::new(lx - nx * 0.45, ly + 4.7, lz - nz * 0.45), Vec3::new(0.85, 0.12, 0.26), dx.atan2(dz), [1.0, 0.88, 0.58], 1.4);
            next_lamp += 28.0;
        }
    }
}

/// Authentic Indian black-and-yellow striped concrete median divider curb along NH-33 / Dimna Rd.
pub fn add_median_strip(m: &mut MeshBuilder, ax: f32, ya: f32, az: f32, bx: f32, yb: f32, bz: f32, seg_idx: usize) {
    let len = (bx - ax).hypot(bz - az);
    if len < 0.8 {
        return;
    }
    let col = if seg_idx % 2 == 0 { [0.10, 0.10, 0.11] } else { [0.92, 0.72, 0.08] };
    let mx = (ax + bx) * 0.5;
    let mz = (az + bz) * 0.5;
    let my = (ya + yb) * 0.5;
    let yaw = (bx - ax).atan2(bz - az);
    m.add_box_yaw(Vec3::new(mx, my + 0.16, mz), Vec3::new(0.46, 0.34, len + 0.06), yaw, col, 0.0);
}

/// Authentic Indian concrete electric utility pole with steel T-crossbar.
pub fn add_utility_pole(m: &mut MeshBuilder, x: f32, y: f32, z: f32, yaw: f32) {
    let conc = [0.50, 0.49, 0.46];
    let steel = [0.26, 0.28, 0.30];
    m.add_cylinder(Vec3::new(x, y - 0.35, z), 0.13, 0.09, 7.6, 4, conc, 0.0);
    m.add_box_yaw(Vec3::new(x, y + 6.9, z), Vec3::new(1.55, 0.10, 0.10), yaw, steel, 0.0);
    m.add_box_yaw(Vec3::new(x, y + 6.2, z), Vec3::new(1.15, 0.08, 0.08), yaw, steel, 0.0);
}

/// Real infrastructure prop from Overture `infrastructure.parquet` (power tower, water tower, Dimna Dam).
pub fn add_infra_prop(m: &mut MeshBuilder, col: &mut Colliders, kind: u8, x: f32, y: f32, z: f32, yaw: f32, scale: f32) {
    match kind {
        1 => {
            // Elevated civic water tower
            let conc = [0.62, 0.60, 0.56];
            m.add_cylinder(Vec3::new(x, y - 1.0, z), 2.8, 2.0, 15.0, 8, conc, 0.0);
            m.add_cylinder(Vec3::new(x, y + 14.0, z), 2.4, 5.2, 3.0, 10, conc, 0.0);
            m.add_cylinder(Vec3::new(x, y + 17.0, z), 5.2, 5.2, 4.8, 10, [0.16, 0.48, 0.68], 0.0);
            m.add_cylinder(Vec3::new(x, y + 21.8, z), 5.4, 0.6, 2.2, 10, conc, 0.0);
            col.obbs.push(Obb::from_yaw(x, z, 0.0, 2.9, 2.9));
        }
        2 => {
            // Dimna Dam concrete embankment / spillway crest block
            let ln = scale.max(4.0);
            m.add_box_yaw(Vec3::new(x, y + 3.0, z), Vec3::new(12.0, 12.0, ln + 0.8), yaw, [0.66, 0.62, 0.54], 0.0);
            m.add_box_yaw(Vec3::new(x, y + 9.2, z), Vec3::new(12.8, 0.6, ln + 0.8), yaw, [0.34, 0.34, 0.32], 0.0);
        }
        _ => {
            // Tapered steel power transmission pylon
            let steel = [0.36, 0.38, 0.42];
            m.add_cylinder(Vec3::new(x, y - 1.0, z), 1.9, 0.42, 24.0, 4, steel, 0.0);
            m.add_box_yaw(Vec3::new(x, y + 16.0, z), Vec3::new(7.4, 0.48, 0.48), yaw, steel, 0.0);
            m.add_box_yaw(Vec3::new(x, y + 20.8, z), Vec3::new(5.0, 0.42, 0.42), yaw, steel, 0.0);
            col.obbs.push(Obb::from_yaw(x, z, 0.0, 1.8, 1.8));
        }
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
