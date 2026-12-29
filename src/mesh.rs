//! Batched procedural mesh builder with 32-bit indices for real Jamshedpur WebGL2 tiles.
//! Vertex layout: `[px, py, pz, nx, ny, nz, r, g, b, emit]` (10 floats / 40 bytes).

use std::f32::consts::PI;

use crate::math::Vec3;

pub struct MeshBuilder {
    pub vertices: Vec<f32>,
    pub indices: Vec<u32>,
}

impl MeshBuilder {
    pub fn new() -> Self {
        Self {
            vertices: Vec::new(),
            indices: Vec::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    #[inline]
    pub fn push_vert(&mut self, p: Vec3, n: Vec3, col: [f32; 3], emit: f32) -> u32 {
        let idx = (self.vertices.len() / 10) as u32;
        self.vertices.extend_from_slice(&[
            p.x, p.y, p.z, n.x, n.y, n.z, col[0], col[1], col[2], emit,
        ]);
        idx
    }

    pub fn push_quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, col: [f32; 3], emit: f32) {
        let n = b.sub(a).cross(c.sub(a)).normalize();
        let i0 = self.push_vert(a, n, col, emit);
        let i1 = self.push_vert(b, n, col, emit);
        let i2 = self.push_vert(c, n, col, emit);
        let i3 = self.push_vert(d, n, col, emit);
        self.indices.extend_from_slice(&[i0, i1, i2, i0, i2, i3]);
    }

    pub fn push_tri(&mut self, a: Vec3, b: Vec3, c: Vec3, col: [f32; 3], emit: f32) {
        let n = b.sub(a).cross(c.sub(a)).normalize();
        let i0 = self.push_vert(a, n, col, emit);
        let i1 = self.push_vert(b, n, col, emit);
        let i2 = self.push_vert(c, n, col, emit);
        self.indices.extend_from_slice(&[i0, i1, i2]);
    }

    /// Push a flat upward-facing quad (`+Y` normal) regardless of winding.
    pub fn push_flat_quad(&mut self, p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32), y: f32, col: [f32; 3], emit: f32) {
        let n = Vec3::new(0.0, 1.0, 0.0);
        let i0 = self.push_vert(Vec3::new(p0.0, y, p0.1), n, col, emit);
        let i1 = self.push_vert(Vec3::new(p1.0, y, p1.1), n, col, emit);
        let i2 = self.push_vert(Vec3::new(p2.0, y, p2.1), n, col, emit);
        let i3 = self.push_vert(Vec3::new(p3.0, y, p3.1), n, col, emit);
        // Check XZ signed area to guarantee CCW +Y normal
        let cross = (p1.0 - p0.0) * (p2.1 - p0.1) - (p1.1 - p0.1) * (p2.0 - p0.0);
        if cross < 0.0 {
            self.indices.extend_from_slice(&[i0, i1, i2, i0, i2, i3]);
        } else {
            self.indices.extend_from_slice(&[i0, i2, i1, i0, i3, i2]);
        }
    }

    pub fn add_box(&mut self, center: Vec3, size: Vec3, col: [f32; 3], emit: f32) {
        self.add_box_yaw(center, size, 0.0, col, emit);
    }

    pub fn add_box_yaw(&mut self, center: Vec3, size: Vec3, yaw: f32, col: [f32; 3], emit: f32) {
        let hx = size.x * 0.5;
        let hy = size.y * 0.5;
        let hz = size.z * 0.5;
        let (sy, cy) = yaw.sin_cos();
        let xf = |x: f32, y: f32, z: f32| -> Vec3 {
            Vec3::new(center.x + x * cy + z * sy, center.y + y, center.z - x * sy + z * cy)
        };
        let p000 = xf(-hx, -hy, -hz);
        let p100 = xf(hx, -hy, -hz);
        let p110 = xf(hx, hy, -hz);
        let p010 = xf(-hx, hy, -hz);
        let p001 = xf(-hx, -hy, hz);
        let p101 = xf(hx, -hy, hz);
        let p111 = xf(hx, hy, hz);
        let p011 = xf(-hx, hy, hz);

        self.push_quad(p001, p101, p111, p011, col, emit); // +Z
        self.push_quad(p100, p000, p010, p110, col, emit); // -Z
        self.push_quad(p101, p100, p110, p111, col, emit); // +X
        self.push_quad(p000, p001, p011, p010, col, emit); // -X
        self.push_quad(p011, p111, p110, p010, col, emit); // +Y
        self.push_quad(p000, p100, p101, p001, col, emit); // -Y
    }

    pub fn add_cylinder(
        &mut self,
        base: Vec3,
        r_bottom: f32,
        r_top: f32,
        height: f32,
        segs: u32,
        col: [f32; 3],
        emit: f32,
    ) {
        let mut prev_b = Vec3::new(base.x + r_bottom, base.y, base.z);
        let mut prev_t = Vec3::new(base.x + r_top, base.y + height, base.z);
        let top_c = Vec3::new(base.x, base.y + height, base.z);
        let bot_c = base;

        for i in 1..=segs {
            let a = (i as f32 / segs as f32) * 2.0 * PI;
            let (sa, ca) = a.sin_cos();
            let nb = Vec3::new(base.x + ca * r_bottom, base.y, base.z + sa * r_bottom);
            let nt = Vec3::new(base.x + ca * r_top, base.y + height, base.z + sa * r_top);
            self.push_quad(prev_b, nb, nt, prev_t, col, emit);
            if r_top > 0.01 {
                self.push_tri(top_c, nt, prev_t, col, emit);
            }
            if r_bottom > 0.01 {
                self.push_tri(bot_c, prev_b, nb, col, emit);
            }
            prev_b = nb;
            prev_t = nt;
        }
    }

    /// Extrudes a real OpenStreetMap road polyline into flat asphalt ribbon + optional center dashes & bridge parapets.
    pub fn add_road_ribbon(
        &mut self,
        pts: &[(f32, f32)],
        half_w: f32,
        y: f32,
        road_col: [f32; 3],
        dash_col: Option<[f32; 3]>,
        is_bridge: bool,
    ) {
        if pts.len() < 2 {
            return;
        }
        let curb_col = [0.068, 0.076, 0.095];
        let rail_col = [0.11, 0.125, 0.15];
        let deck_y = if is_bridge { y + 0.55 } else { y };
        let mut acc_dist = 0.0f32;

        for i in 0..(pts.len() - 1) {
            let (ax, az) = pts[i];
            let (bx, bz) = pts[i + 1];
            let dx = bx - ax;
            let dz = bz - az;
            let len = (dx * dx + dz * dz).sqrt();
            if len < 0.2 {
                continue;
            }
            let nx = -dz / len;
            let nz = dx / len;

            // Main asphalt segment
            let l0 = (ax + nx * half_w, az + nz * half_w);
            let r0 = (ax - nx * half_w, az - nz * half_w);
            let r1 = (bx - nx * half_w, bz - nz * half_w);
            let l1 = (bx + nx * half_w, bz + nz * half_w);
            self.push_flat_quad(l0, r0, r1, l1, deck_y, road_col, 0.0);

            // Subtle curb/sidewalk edge on wider roads
            if half_w >= 4.2 {
                let cw = half_w + 1.1;
                let cl0 = (ax + nx * cw, az + nz * cw);
                let cr0 = (ax - nx * cw, az - nz * cw);
                let cr1 = (bx - nx * cw, bz - nz * cw);
                let cl1 = (bx + nx * cw, bz + nz * cw);
                self.push_flat_quad(cl0, l0, l1, cl1, deck_y - 0.025, curb_col, 0.0);
                self.push_flat_quad(r0, cr0, cr1, r1, deck_y - 0.025, curb_col, 0.0);
            }

            // Elevated bridge side guardrails + glowing amber marker strip
            if is_bridge {
                let yaw = dx.atan2(dz);
                let mx = (ax + bx) * 0.5;
                let mz = (az + bz) * 0.5;
                for side in [-1.0_f32, 1.0_f32] {
                    let px = mx + nx * (half_w + 0.35) * side;
                    let pz = mz + nz * (half_w + 0.35) * side;
                    self.add_box_yaw(Vec3::new(px, deck_y + 0.45, pz), Vec3::new(0.45, 0.9, len + 0.3), yaw, rail_col, 0.0);
                    self.add_box_yaw(Vec3::new(px, deck_y + 0.96, pz), Vec3::new(0.24, 0.14, len + 0.2), yaw, [0.95, 0.58, 0.24], 0.85);
                }
            }

            // Crisp dashed centerline paint on major Jamshedpur avenues
            if let Some(dc) = dash_col {
                let dash_w = 0.18;
                let period = 8.0_f32;
                let dash_len = 3.4_f32;
                let mut t = 0.0_f32;
                let mut dash_guard = 0u32;
                while t < len && dash_guard < 256 {
                    dash_guard += 1;
                    let phase = (acc_dist + t).rem_euclid(period);
                    if phase < dash_len {
                        let rem = dash_len - phase;
                        let s0 = t / len;
                        let s1 = (t + rem).min(len) / len;
                        let p0x = ax + dx * s0;
                        let p0z = az + dz * s0;
                        let p1x = ax + dx * s1;
                        let p1z = az + dz * s1;
                        if (s1 - s0) * len > 0.25 {
                            self.push_flat_quad(
                                (p0x + nx * dash_w, p0z + nz * dash_w),
                                (p0x - nx * dash_w, p0z - nz * dash_w),
                                (p1x - nx * dash_w, p1z - nz * dash_w),
                                (p1x + nx * dash_w, p1z + nz * dash_w),
                                deck_y + 0.025,
                                dc,
                                0.55,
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
    }

    /// Flat water ribbon for rivers/streams without closed bank polygons.
    pub fn add_water_ribbon(&mut self, pts: &[(f32, f32)], half_w: f32, y: f32, col: [f32; 3]) {
        if pts.len() < 2 {
            return;
        }
        for i in 0..(pts.len() - 1) {
            let (ax, az) = pts[i];
            let (bx, bz) = pts[i + 1];
            let dx = bx - ax;
            let dz = bz - az;
            let len = (dx * dx + dz * dz).sqrt();
            if len < 0.5 {
                continue;
            }
            let nx = -dz / len;
            let nz = dx / len;
            self.push_flat_quad(
                (ax + nx * half_w, az + nz * half_w),
                (ax - nx * half_w, az - nz * half_w),
                (bx - nx * half_w, bz - nz * half_w),
                (bx + nx * half_w, bz + nz * half_w),
                y,
                col,
                0.0,
            );
        }
    }

    /// Ear-clipped flat upward polygon (handles concave riverbanks, lakes, and parks cleanly).
    pub fn add_flat_poly(&mut self, pts: &[(f32, f32)], y: f32, col: [f32; 3], emit: f32) {
        if pts.len() < 3 {
            return;
        }
        let n = Vec3::new(0.0, 1.0, 0.0);
        let base = (self.vertices.len() / 10) as u32;
        for &(x, z) in pts {
            self.push_vert(Vec3::new(x, y, z), n, col, emit);
        }

        let area = signed_area_xz(pts);
        if area.abs() < 0.1 {
            return;
        }
        let mut idx: Vec<usize> = if area > 0.0 {
            (0..pts.len()).collect()
        } else {
            (0..pts.len()).rev().collect()
        };

        // Ear clipping with safety guard
        let mut guard = pts.len() * pts.len() + 16;
        let mut clipped_any = false;
        while idx.len() > 3 && guard > 0 {
            guard -= 1;
            let mut found = false;
            let m = idx.len();
            for i in 0..m {
                let a = idx[(i + m - 1) % m];
                let b = idx[i];
                let c = idx[(i + 1) % m];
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
                    // Emit CCW upward (+Y normal)
                    self.indices.extend_from_slice(&[base + a as u32, base + c as u32, base + b as u32]);
                    idx.remove(i);
                    found = true;
                    clipped_any = true;
                    break;
                }
            }
            if !found {
                break;
            }
        }
        if idx.len() == 3 {
            self.indices.extend_from_slice(&[base + idx[0] as u32, base + idx[2] as u32, base + idx[1] as u32]);
        } else if !clipped_any && pts.len() >= 3 {
            // Simple fan fallback for self-intersecting OSM outlines
            for i in 1..(pts.len() - 1) {
                self.indices.extend_from_slice(&[base, base + (i + 1) as u32, base + i as u32]);
            }
        }
    }

    /// Extrudes a real OSM building footprint into a dusk-lit 3D structure with window bands & roof.
    pub fn add_extruded_building(&mut self, pts: &[(f32, f32)], height: f32, style: u8) {
        if pts.len() < 3 {
            return;
        }
        let (base_col, win_col, win_emit) = match style {
            1 => ([0.068, 0.058, 0.072], [0.95, 0.56, 0.24], 1.15), // Commercial (warm copper)
            2 => ([0.052, 0.060, 0.072], [0.46, 0.64, 0.78], 0.65), // Industrial (steel/Telco)
            3 => ([0.072, 0.078, 0.095], [0.16, 0.80, 0.92], 1.05), // Civic/Temple/University (cyan)
            4 => ([0.060, 0.064, 0.080], [0.92, 0.72, 0.44], 0.95), // Apartments
            _ => ([0.054, 0.058, 0.074], [0.85, 0.58, 0.30], 0.75), // Residential
        };
        let roof_col = [base_col[0] * 0.72, base_col[1] * 0.72, base_col[2] * 0.8];

        let area = signed_area_xz(pts);
        let oriented: Vec<(f32, f32)> = if area >= 0.0 {
            pts.to_vec()
        } else {
            pts.iter().copied().rev().collect()
        };

        let n = oriented.len();
        for i in 0..n {
            let (ax, az) = oriented[i];
            let (bx, bz) = oriented[(i + 1) % n];
            let dx = bx - ax;
            let dz = bz - az;
            let len = (dx * dx + dz * dz).sqrt();
            if len < 0.25 {
                continue;
            }
            // Outward normal for CCW XZ ring
            let wn = Vec3::new(dz / len, 0.0, -dx / len);
            let p0 = Vec3::new(ax, 0.0, az);
            let p1 = Vec3::new(bx, 0.0, bz);
            let p2 = Vec3::new(bx, height, bz);
            let p3 = Vec3::new(ax, height, az);
            let i0 = self.push_vert(p0, wn, base_col, 0.0);
            let i1 = self.push_vert(p1, wn, base_col, 0.0);
            let i2 = self.push_vert(p2, wn, base_col, 0.0);
            let i3 = self.push_vert(p3, wn, base_col, 0.0);
            self.indices.extend_from_slice(&[i0, i2, i1, i0, i3, i2]);

            // Subtle glowing horizontal window band on taller buildings
            if height >= 7.0 && len >= 4.0 {
                let bands = ((height - 3.0) / 3.8).min(5.0) as i32;
                let off = 0.08;
                for f in 0..bands {
                    let y0 = 2.5 + f as f32 * 3.8;
                    let y1 = y0 + 0.52;
                    let wx0 = ax + wn.x * off;
                    let wz0 = az + wn.z * off;
                    let wx1 = bx + wn.x * off;
                    let wz1 = bz + wn.z * off;
                    let j0 = self.push_vert(Vec3::new(wx0, y0, wz0), wn, win_col, win_emit);
                    let j1 = self.push_vert(Vec3::new(wx1, y0, wz1), wn, win_col, win_emit);
                    let j2 = self.push_vert(Vec3::new(wx1, y1, wz1), wn, win_col, win_emit);
                    let j3 = self.push_vert(Vec3::new(wx0, y1, wz0), wn, win_col, win_emit);
                    self.indices.extend_from_slice(&[j0, j2, j1, j0, j3, j2]);
                }
            }
        }
        // Flat rooftop
        self.add_flat_poly(&oriented, height, roof_col, 0.0);
    }

    pub fn add_wheel_mesh(&mut self, radius: f32, width: f32, segs: u32) {
        let hw = width * 0.5;
        let tire = [0.025, 0.028, 0.036];
        let rim = [0.58, 0.64, 0.72];
        let accent = [0.12, 0.72, 0.85];

        let mut py = radius;
        let mut pz = 0.0f32;
        for i in 1..=segs {
            let a = (i as f32 / segs as f32) * 2.0 * PI;
            let (sa, ca) = a.sin_cos();
            let ny = ca * radius;
            let nz = sa * radius;
            self.push_quad(
                Vec3::new(-hw, py, pz),
                Vec3::new(-hw, ny, nz),
                Vec3::new(hw, ny, nz),
                Vec3::new(hw, py, pz),
                tire,
                0.0,
            );
            let c_rim = if i % 3 == 0 { accent } else { rim };
            let e_rim = if i % 3 == 0 { 0.45 } else { 0.0 };
            self.push_tri(Vec3::new(hw, 0.0, 0.0), Vec3::new(hw, py, pz), Vec3::new(hw, ny, nz), tire, 0.0);
            self.push_tri(Vec3::new(-hw, 0.0, 0.0), Vec3::new(-hw, ny, nz), Vec3::new(-hw, py, pz), tire, 0.0);
            let r2 = radius * 0.56;
            self.push_tri(
                Vec3::new(hw + 0.015, 0.0, 0.0),
                Vec3::new(hw + 0.015, py * (r2 / radius), pz * (r2 / radius)),
                Vec3::new(hw + 0.015, ny * (r2 / radius), nz * (r2 / radius)),
                c_rim,
                e_rim,
            );
            self.push_tri(
                Vec3::new(-hw - 0.015, 0.0, 0.0),
                Vec3::new(-hw - 0.015, ny * (r2 / radius), nz * (r2 / radius)),
                Vec3::new(-hw - 0.015, py * (r2 / radius), pz * (r2 / radius)),
                c_rim,
                e_rim,
            );
            py = ny;
            pz = nz;
        }
    }

    pub fn add_torus_ring(&mut self, center: Vec3, major_r: f32, minor_r: f32, maj_seg: u32, min_seg: u32, col: [f32; 3], emit: f32) {
        let base = (self.vertices.len() / 10) as u32;
        for i in 0..=maj_seg {
            let theta = (i as f32 / maj_seg as f32) * 2.0 * PI;
            let (st, ct) = theta.sin_cos();
            for j in 0..=min_seg {
                let phi = (j as f32 / min_seg as f32) * 2.0 * PI;
                let (sp, cp) = phi.sin_cos();
                let r = major_r + minor_r * cp;
                let p = Vec3::new(center.x + r * ct, center.y + minor_r * sp, center.z + r * st);
                let n = Vec3::new(cp * ct, sp, cp * st).normalize();
                self.push_vert(p, n, col, emit);
            }
        }
        let stride = min_seg + 1;
        for i in 0..maj_seg {
            for j in 0..min_seg {
                let a = base + i * stride + j;
                let b = base + (i + 1) * stride + j;
                let c = base + (i + 1) * stride + j + 1;
                let d = base + i * stride + j + 1;
                self.indices.extend_from_slice(&[a, b, d, b, c, d]);
            }
        }
    }

    pub fn add_tree(&mut self, x: f32, z: f32, scale: f32) {
        self.add_cylinder(Vec3::new(x, 0.0, z), 0.24 * scale, 0.14 * scale, 2.0 * scale, 5, [0.14, 0.09, 0.06], 0.0);
        self.add_cylinder(Vec3::new(x, 1.7 * scale, z), 1.55 * scale, 0.0, 2.4 * scale, 6, [0.036, 0.19, 0.14], 0.0);
        self.add_cylinder(Vec3::new(x, 2.9 * scale, z), 1.12 * scale, 0.0, 1.9 * scale, 6, [0.052, 0.26, 0.19], 0.0);
    }

    pub fn add_lamp(&mut self, x: f32, z: f32) {
        self.add_cylinder(Vec3::new(x, 0.0, z), 0.11, 0.07, 4.8, 5, [0.07, 0.085, 0.11], 0.0);
        self.add_box(Vec3::new(x, 4.88, z), Vec3::new(0.55, 0.18, 0.55), [1.0, 0.65, 0.30], 1.9);
    }

    pub fn add_arch(&mut self, x: f32, z: f32, yaw: f32, span: f32, height: f32, accent: [f32; 3]) {
        let dark = [0.045, 0.055, 0.075];
        let (sy, cy) = yaw.sin_cos();
        let half = span * 0.5;
        let p_left = Vec3::new(x - cy * half, height * 0.5, z + sy * half);
        let p_right = Vec3::new(x + cy * half, height * 0.5, z - sy * half);

        self.add_box_yaw(p_left, Vec3::new(0.65, height, 0.65), yaw, dark, 0.0);
        self.add_box_yaw(p_right, Vec3::new(0.65, height, 0.65), yaw, dark, 0.0);
        self.add_box_yaw(Vec3::new(x, height + 0.32, z), Vec3::new(span + 0.9, 0.64, 0.8), yaw, dark, 0.0);
        self.add_box_yaw(Vec3::new(x, height - 0.02, z), Vec3::new(span + 0.15, 0.24, 0.86), yaw, accent, 1.85);
        self.add_box_yaw(
            Vec3::new(x - cy * (half - 0.28), height * 0.5, z + sy * (half - 0.28)),
            Vec3::new(0.16, height * 0.85, 0.72),
            yaw,
            accent,
            1.45,
        );
        self.add_box_yaw(
            Vec3::new(x + cy * (half - 0.28), height * 0.5, z - sy * (half - 0.28)),
            Vec3::new(0.16, height * 0.85, 0.72),
            yaw,
            accent,
            1.45,
        );
    }
}

#[inline]
fn signed_area_xz(pts: &[(f32, f32)]) -> f32 {
    let mut s = 0.0f32;
    let n = pts.len();
    for i in 0..n {
        let (x1, z1) = pts[i];
        let (x2, z2) = pts[(i + 1) % n];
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
    let c1 = cross_2d(a, b, p);
    let c2 = cross_2d(b, c, p);
    let c3 = cross_2d(c, a, p);
    c1 >= -1e-5 && c2 >= -1e-5 && c3 >= -1e-5
}

/// Sleek satin-obsidian GT sports coupe with twin cyan hood stripes & copper roof trims (nose = -Z).
pub fn build_car_chassis() -> MeshBuilder {
    let mut m = MeshBuilder::new();
    let body = [0.065, 0.078, 0.105];
    let trim = [0.025, 0.032, 0.045];
    let glass = [0.02, 0.04, 0.06];
    let accent = [0.13, 0.78, 0.92];
    let copper = [0.85, 0.42, 0.16];
    let head = [1.0, 0.92, 0.78];
    let tail = [1.0, 0.16, 0.14];

    m.add_box(Vec3::new(0.0, 0.54, 0.0), Vec3::new(2.04, 0.46, 4.35), body, 0.0);
    m.add_box(Vec3::new(0.0, 0.30, -0.05), Vec3::new(2.14, 0.14, 4.52), trim, 0.0);
    m.add_box(Vec3::new(0.0, 0.79, -1.05), Vec3::new(1.88, 0.16, 1.85), body, 0.0);
    m.add_box(Vec3::new(-0.34, 0.88, -1.05), Vec3::new(0.11, 0.04, 1.8), accent, 1.35);
    m.add_box(Vec3::new(0.34, 0.88, -1.05), Vec3::new(0.11, 0.04, 1.8), accent, 1.35);
    m.add_box(Vec3::new(0.0, 1.02, 0.25), Vec3::new(1.62, 0.48, 1.92), glass, 0.0);
    m.add_box(Vec3::new(0.0, 1.28, 0.32), Vec3::new(1.48, 0.08, 1.55), body, 0.0);
    m.add_box(Vec3::new(-0.58, 1.33, 0.32), Vec3::new(0.09, 0.03, 1.48), copper, 1.15);
    m.add_box(Vec3::new(0.58, 1.33, 0.32), Vec3::new(0.09, 0.03, 1.48), copper, 1.15);
    m.add_box(Vec3::new(-0.68, 0.96, 1.88), Vec3::new(0.09, 0.42, 0.26), trim, 0.0);
    m.add_box(Vec3::new(0.68, 0.96, 1.88), Vec3::new(0.09, 0.42, 0.26), trim, 0.0);
    m.add_box(Vec3::new(0.0, 1.18, 1.92), Vec3::new(1.96, 0.08, 0.48), body, 0.0);
    m.add_box(Vec3::new(-0.98, 1.18, 1.92), Vec3::new(0.06, 0.24, 0.56), accent, 0.9);
    m.add_box(Vec3::new(0.98, 1.18, 1.92), Vec3::new(0.06, 0.24, 0.56), accent, 0.9);
    m.add_box(Vec3::new(-0.68, 0.62, -2.18), Vec3::new(0.52, 0.14, 0.08), head, 2.5);
    m.add_box(Vec3::new(0.68, 0.62, -2.18), Vec3::new(0.52, 0.14, 0.08), head, 2.5);
    m.add_box(Vec3::new(0.0, 0.66, 2.18), Vec3::new(1.78, 0.13, 0.08), tail, 2.0);
    m.add_box(Vec3::new(-1.08, 0.92, -0.45), Vec3::new(0.24, 0.1, 0.16), body, 0.0);
    m.add_box(Vec3::new(1.08, 0.92, -0.45), Vec3::new(0.24, 0.1, 0.16), body, 0.0);
    m.add_box(Vec3::new(-0.98, 0.23, 0.0), Vec3::new(0.08, 0.05, 3.2), accent, 1.45);
    m.add_box(Vec3::new(0.98, 0.23, 0.0), Vec3::new(0.08, 0.05, 3.2), accent, 1.45);
    m
}

pub fn build_wheel() -> MeshBuilder {
    let mut m = MeshBuilder::new();
    m.add_wheel_mesh(0.38, 0.30, 12);
    m
}

pub fn build_cone() -> MeshBuilder {
    let mut m = MeshBuilder::new();
    m.add_box(Vec3::new(0.0, 0.04, 0.0), Vec3::new(0.62, 0.08, 0.62), [0.05, 0.06, 0.08], 0.0);
    m.add_cylinder(Vec3::new(0.0, 0.08, 0.0), 0.23, 0.06, 0.72, 8, [0.92, 0.34, 0.08], 0.35);
    m.add_cylinder(Vec3::new(0.0, 0.38, 0.0), 0.16, 0.125, 0.16, 8, [0.96, 0.96, 0.98], 0.6);
    m
}

pub fn build_token() -> MeshBuilder {
    let mut m = MeshBuilder::new();
    let c = [0.13, 0.85, 0.96];
    let top = Vec3::new(0.0, 0.72, 0.0);
    let bot = Vec3::new(0.0, -0.72, 0.0);
    let r = 0.48;
    let pts = [
        Vec3::new(r, 0.0, 0.0),
        Vec3::new(0.0, 0.0, r),
        Vec3::new(-r, 0.0, 0.0),
        Vec3::new(0.0, 0.0, -r),
    ];
    for i in 0..4 {
        let a = pts[i];
        let b = pts[(i + 1) % 4];
        m.push_tri(top, b, a, c, 1.8);
        m.push_tri(bot, a, b, [0.85, 0.50, 0.20], 1.5);
    }
    m
}

pub fn build_beacon_ring() -> MeshBuilder {
    let mut m = MeshBuilder::new();
    m.add_torus_ring(Vec3::new(0.0, 0.0, 0.0), 3.6, 0.14, 32, 8, [0.13, 0.83, 0.94], 1.65);
    m
}

/// Simple flat quad in XZ plane (`-1..1`) for additive ground light pools, shadows & drive-in pads.
pub fn build_glow_quad() -> Vec<f32> {
    vec![
        -1.0, 0.0,  1.0,  0.0, 1.0,
         1.0, 0.0,  1.0,  1.0, 1.0,
         1.0, 0.0, -1.0,  1.0, 0.0,
        -1.0, 0.0,  1.0,  0.0, 1.0,
         1.0, 0.0, -1.0,  1.0, 0.0,
        -1.0, 0.0, -1.0,  0.0, 0.0,
    ]
}

/// Vertical GPS sky beacon column (radius 1.6m, height 95m) guiding players across Jamshedpur.
pub fn build_gps_beam() -> MeshBuilder {
    let mut m = MeshBuilder::new();
    m.add_cylinder(Vec3::new(0.0, 0.0, 0.0), 1.8, 0.65, 92.0, 10, [0.13, 0.85, 0.96], 1.9);
    m
}

/// Compact AI traffic sedan mesh (`nose = -Z`).
pub fn build_traffic_car(col: [f32; 3]) -> MeshBuilder {
    let mut m = MeshBuilder::new();
    m.add_box(Vec3::new(0.0, 0.56, 0.0), Vec3::new(1.88, 0.52, 4.1), col, 0.0);
    m.add_box(Vec3::new(0.0, 1.02, 0.15), Vec3::new(1.56, 0.44, 2.0), [0.025, 0.04, 0.06], 0.0);
    m.add_box(Vec3::new(0.0, 1.26, 0.18), Vec3::new(1.42, 0.08, 1.7), col, 0.0);
    m.add_box(Vec3::new(-0.6, 0.60, -2.06), Vec3::new(0.4, 0.12, 0.08), [1.0, 0.92, 0.72], 2.2);
    m.add_box(Vec3::new(0.6, 0.60, -2.06), Vec3::new(0.4, 0.12, 0.08), [1.0, 0.92, 0.72], 2.2);
    m.add_box(Vec3::new(0.0, 0.62, 2.06), Vec3::new(1.58, 0.12, 0.08), [1.0, 0.16, 0.14], 1.9);
    m
}
