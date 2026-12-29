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
    #[allow(dead_code)]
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
            self.push_quad(nb, prev_b, prev_t, nt, col, emit);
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

    /// Push a flat upward-facing quad following arbitrary vertex heights (for terrain-conforming roads & rivers).
    pub fn push_flat_quad_y(
        &mut self,
        p0: (f32, f32, f32),
        p1: (f32, f32, f32),
        p2: (f32, f32, f32),
        p3: (f32, f32, f32),
        col: [f32; 3],
        emit: f32,
    ) {
        let a = Vec3::new(p0.0, p0.1, p0.2);
        let b = Vec3::new(p1.0, p1.1, p1.2);
        let c = Vec3::new(p2.0, p2.1, p2.2);
        let d = Vec3::new(p3.0, p3.1, p3.2);
        let mut n = b.sub(a).cross(c.sub(a)).normalize();
        if n.y < 0.0 {
            n = n.scale(-1.0);
        }
        let i0 = self.push_vert(a, n, col, emit);
        let i1 = self.push_vert(b, n, col, emit);
        let i2 = self.push_vert(c, n, col, emit);
        let i3 = self.push_vert(d, n, col, emit);
        let cross = (p1.0 - p0.0) * (p2.2 - p0.2) - (p1.2 - p0.2) * (p2.0 - p0.0);
        if cross < 0.0 {
            self.indices.extend_from_slice(&[i0, i1, i2, i0, i2, i3]);
        } else {
            self.indices.extend_from_slice(&[i0, i2, i1, i0, i3, i2]);
        }
    }

    /// Extrudes a real OpenStreetMap road polyline on real terrain with curbs, grained asphalt (-2.0), dashes & bridges.
    pub fn add_road_ribbon<F>(
        &mut self,
        pts: &[(f32, f32)],
        half_w: f32,
        y_off: f32,
        road_col: [f32; 3],
        dash_col: Option<[f32; 3]>,
        is_bridge: bool,
        height_fn: &F,
    ) where
        F: Fn(f32, f32) -> f32,
    {
        if pts.len() < 2 {
            return;
        }
        let curb_col = [0.34, 0.33, 0.30];
        let rail_col = [0.46, 0.46, 0.48];
        let extra = if is_bridge { y_off + 1.35 } else { y_off };
        let mut acc_dist = 0.0f32;

        for i in 0..(pts.len() - 1) {
            let (ax, az) = pts[i];
            let (bx, bz) = pts[i + 1];
            let dx = bx - ax;
            let dz = bz - az;
            let len = (dx * dx + dz * dz).sqrt();
            if len < 0.25 {
                continue;
            }
            let nx = -dz / len;
            let nz = dx / len;
            let ya = height_fn(ax, az) + extra;
            let yb = height_fn(bx, bz) + extra;

            let l0 = (ax + nx * half_w, ya, az + nz * half_w);
            let r0 = (ax - nx * half_w, ya, az - nz * half_w);
            let r1 = (bx - nx * half_w, yb, bz - nz * half_w);
            let l1 = (bx + nx * half_w, yb, bz + nz * half_w);
            self.push_flat_quad_y(l0, r0, r1, l1, road_col, -2.0);

            // Concrete footpaths / shoulders on wider avenues
            if half_w >= 3.6 {
                let cw = half_w + 1.25;
                let cy_off = -0.02;
                let cl0 = (ax + nx * cw, ya + cy_off, az + nz * cw);
                let cr0 = (ax - nx * cw, ya + cy_off, az - nz * cw);
                let cr1 = (bx - nx * cw, yb + cy_off, bz - nz * cw);
                let cl1 = (bx + nx * cw, yb + cy_off, bz + nz * cw);
                self.push_flat_quad_y(cl0, l0, l1, cl1, curb_col, 0.0);
                self.push_flat_quad_y(r0, cr0, cr1, r1, curb_col, 0.0);
            }

            // Elevated bridge side guardrails + glowing amber marker strip
            if is_bridge {
                let yaw = dx.atan2(dz);
                let mx = (ax + bx) * 0.5;
                let mz = (az + bz) * 0.5;
                let my = (ya + yb) * 0.5;
                for side in [-1.0_f32, 1.0_f32] {
                    let px = mx + nx * (half_w + 0.35) * side;
                    let pz = mz + nz * (half_w + 0.35) * side;
                    self.add_box_yaw(Vec3::new(px, my + 0.45, pz), Vec3::new(0.45, 0.9, len + 0.3), yaw, rail_col, 0.0);
                    self.add_box_yaw(Vec3::new(px, my + 0.96, pz), Vec3::new(0.24, 0.14, len + 0.2), yaw, [0.95, 0.58, 0.24], 0.85);
                }
            }

            // Dashed centerline paint on major Jamshedpur avenues (float-safe increment!)
            if let Some(dc) = dash_col {
                let dash_w = 0.20;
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
                        if (s1 - s0) * len > 0.25 {
                            let p0x = ax + dx * s0;
                            let p0z = az + dz * s0;
                            let p1x = ax + dx * s1;
                            let p1z = az + dz * s1;
                            let y0 = ya + (yb - ya) * s0 + 0.03;
                            let y1 = ya + (yb - ya) * s1 + 0.03;
                            self.push_flat_quad_y(
                                (p0x + nx * dash_w, y0, p0z + nz * dash_w),
                                (p0x - nx * dash_w, y0, p0z - nz * dash_w),
                                (p1x - nx * dash_w, y1, p1z - nz * dash_w),
                                (p1x + nx * dash_w, y1, p1z + nz * dash_w),
                                dc,
                                0.25,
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

    /// Flat water ribbon for rivers/streams (emits -1.0 for shimmering water shader).
    pub fn add_water_ribbon<F: Fn(f32, f32) -> f32>(
        &mut self,
        pts: &[(f32, f32)],
        half_w: f32,
        y_off: f32,
        col: [f32; 3],
        height_fn: &F,
    ) {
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
            let p0 = (ax + nx * half_w, az + nz * half_w);
            let p1 = (ax - nx * half_w, az - nz * half_w);
            let p2 = (bx - nx * half_w, bz - nz * half_w);
            let p3 = (bx + nx * half_w, bz + nz * half_w);
            self.push_flat_quad_y(
                (p0.0, height_fn(p0.0, p0.1) + y_off, p0.1),
                (p1.0, height_fn(p1.0, p1.1) + y_off, p1.1),
                (p2.0, height_fn(p2.0, p2.1) + y_off, p2.1),
                (p3.0, height_fn(p3.0, p3.1) + y_off, p3.1),
                col,
                -1.0,
            );
        }
    }

    /// Ear-clipped flat upward polygon (handles concave riverbanks, lakes, parks, and roofs cleanly).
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
            for i in 1..(pts.len() - 1) {
                self.indices.extend_from_slice(&[base, base + (i + 1) as u32, base + i as u32]);
            }
        }
    }

    /// Extrudes a real Overture/OSM building footprint seated on real DEM terrain with procedural facade windows (-3.0).
    pub fn add_extruded_building(&mut self, pts: &[(f32, f32)], base_y: f32, height: f32, style: u8, roof: u8) {
        if pts.len() < 3 {
            return;
        }
        let hash = ((pts[0].0 * 13.7 + pts[0].1 * 9.3).sin() * 0.5 + 0.5) as f32;
        let (base_col, roof_col) = match style {
            1 => ([0.34 + hash * 0.08, 0.36 + hash * 0.06, 0.40], [0.22, 0.24, 0.28]), // Commercial glass/steel
            2 => ([0.26 + hash * 0.06, 0.27, 0.29], [0.24, 0.30, 0.34]),               // Industrial Tata shed
            3 => ([0.52, 0.24 + hash * 0.04, 0.19], [0.38, 0.18, 0.14]),               // School / College red brick
            4 => ([0.62, 0.65, 0.66], [0.22, 0.44, 0.48]),                             // Hospital crisp white/teal
            5 => ([0.68, 0.44, 0.22], [0.76, 0.36, 0.14]),                             // Temple / Religious saffron/terracotta
            6 => ([0.44 + hash * 0.12, 0.42 + hash * 0.08, 0.38], [0.30, 0.28, 0.26]), // Apartments
            7 => ([0.38, 0.39, 0.42], [0.16, 0.34, 0.46]),                             // Stadium
            _ => (
                // Authentic Jamshedpur colony palette: warm cream, terracotta, pale peach, sage, light blue
                if hash < 0.25 {
                    [0.54, 0.48, 0.40]
                } else if hash < 0.5 {
                    [0.50, 0.38, 0.32]
                } else if hash < 0.75 {
                    [0.44, 0.46, 0.44]
                } else {
                    [0.46, 0.48, 0.54]
                },
                [0.28, 0.27, 0.26],
            ),
        };

        let area = signed_area_xz(pts);
        let oriented: Vec<(f32, f32)> = if area >= 0.0 {
            pts.to_vec()
        } else {
            pts.iter().copied().rev().collect()
        };

        let y0 = base_y - 1.2; // sink skirt slightly so buildings never float on slopes
        let y1 = base_y + height;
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
            let wn = Vec3::new(dz / len, 0.0, -dx / len);
            let i0 = self.push_vert(Vec3::new(ax, y0, az), wn, base_col, -3.0);
            let i1 = self.push_vert(Vec3::new(bx, y0, bz), wn, base_col, -3.0);
            let i2 = self.push_vert(Vec3::new(bx, y1, bz), wn, base_col, -3.0);
            let i3 = self.push_vert(Vec3::new(ax, y1, az), wn, base_col, -3.0);
            self.indices.extend_from_slice(&[i0, i2, i1, i0, i3, i2]);
        }

        if roof == 1 || roof == 2 {
            // Subtle pitched/pyramid roof or dome silhouette
            let cx = oriented.iter().map(|p| p.0).sum::<f32>() / n as f32;
            let cz = oriented.iter().map(|p| p.1).sum::<f32>() / n as f32;
            let peak = y1 + if roof == 2 { 2.8 } else { 1.8 };
            let rcol = if style == 5 { [0.80, 0.36, 0.14] } else if style == 2 { [0.22, 0.32, 0.38] } else { roof_col };
            for i in 0..n {
                let (ax, az) = oriented[i];
                let (bx, bz) = oriented[(i + 1) % n];
                self.push_tri(
                    Vec3::new(ax, y1, az),
                    Vec3::new(cx, peak, cz),
                    Vec3::new(bx, y1, bz),
                    rcol,
                    0.0,
                );
            }
        } else {
            self.add_flat_poly(&oriented, y1, roof_col, -3.0);
        }
    }

    pub fn add_water_tower(&mut self, x: f32, y: f32, z: f32) {
        let conc = [0.58, 0.56, 0.52];
        self.add_cylinder(Vec3::new(x, y - 0.5, z), 2.4, 1.8, 16.0, 8, conc, 0.0);
        self.add_cylinder(Vec3::new(x, y + 15.5, z), 2.2, 5.2, 3.0, 10, conc, 0.0);
        self.add_cylinder(Vec3::new(x, y + 18.5, z), 5.2, 5.2, 4.8, 10, [0.24, 0.50, 0.68], 0.0);
        self.add_cylinder(Vec3::new(x, y + 23.3, z), 5.4, 0.6, 2.2, 10, conc, 0.0);
    }

    pub fn add_power_tower(&mut self, x: f32, y: f32, z: f32) {
        let steel = [0.34, 0.36, 0.38];
        self.add_cylinder(Vec3::new(x, y - 0.5, z), 1.8, 0.35, 24.0, 4, steel, 0.0);
        self.add_box(Vec3::new(x, y + 16.0, z), Vec3::new(7.5, 0.5, 0.5), steel, 0.0);
        self.add_box(Vec3::new(x, y + 21.0, z), Vec3::new(5.2, 0.5, 0.5), steel, 0.0);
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

    pub fn add_tree(&mut self, x: f32, y: f32, z: f32, scale: f32) {
        let base_y = y - 0.35;
        self.add_cylinder(Vec3::new(x, base_y, z), 0.28 * scale, 0.16 * scale, 2.2 * scale, 5, [0.28, 0.18, 0.11], 0.0);
        self.add_cylinder(Vec3::new(x, base_y + 1.8 * scale, z), 1.85 * scale, 0.0, 2.8 * scale, 6, [0.09, 0.28, 0.11], 0.0);
        self.add_cylinder(Vec3::new(x, base_y + 3.2 * scale, z), 1.32 * scale, 0.0, 2.2 * scale, 6, [0.13, 0.36, 0.13], 0.0);
    }

    pub fn add_lamp(&mut self, x: f32, y: f32, z: f32) {
        self.add_cylinder(Vec3::new(x, y - 0.2, z), 0.12, 0.08, 5.2, 5, [0.24, 0.26, 0.30], 0.0);
        self.add_box(Vec3::new(x, y + 5.1, z), Vec3::new(0.62, 0.20, 0.62), [1.0, 0.78, 0.42], 1.5);
    }

    pub fn add_arch(&mut self, x: f32, y: f32, z: f32, yaw: f32, span: f32, height: f32, accent: [f32; 3]) {
        let dark = [0.10, 0.12, 0.16];
        let (sy, cy) = yaw.sin_cos();
        let half = span * 0.5;
        let p_left = Vec3::new(x - cy * half, y + height * 0.5, z + sy * half);
        let p_right = Vec3::new(x + cy * half, y + height * 0.5, z - sy * half);

        self.add_box_yaw(p_left, Vec3::new(0.7, height + 0.5, 0.7), yaw, dark, 0.0);
        self.add_box_yaw(p_right, Vec3::new(0.7, height + 0.5, 0.7), yaw, dark, 0.0);
        self.add_box_yaw(Vec3::new(x, y + height + 0.34, z), Vec3::new(span + 0.9, 0.68, 0.84), yaw, dark, 0.0);
        self.add_box_yaw(Vec3::new(x, y + height - 0.02, z), Vec3::new(span + 0.15, 0.26, 0.90), yaw, accent, 1.45);
        self.add_box_yaw(
            Vec3::new(x - cy * (half - 0.28), y + height * 0.5, z + sy * (half - 0.28)),
            Vec3::new(0.18, height * 0.85, 0.76),
            yaw,
            accent,
            1.25,
        );
        self.add_box_yaw(
            Vec3::new(x + cy * (half - 0.28), y + height * 0.5, z - sy * (half - 0.28)),
            Vec3::new(0.18, height * 0.85, 0.76),
            yaw,
            accent,
            1.25,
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
