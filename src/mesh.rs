//! Batched procedural low-poly mesh builder for RITESH.CITY.
//! Vertex layout: `[px, py, pz, nx, ny, nz, r, g, b, emit]` (10 floats / 40 bytes).
//! All static city geometry batches into a single GPU draw call!

use std::f32::consts::PI;

use crate::math::Vec3;

pub struct MeshBuilder {
    pub vertices: Vec<f32>,
    pub indices: Vec<u16>,
}

impl MeshBuilder {
    pub fn new() -> Self {
        Self {
            vertices: Vec::new(),
            indices: Vec::new(),
        }
    }

    pub fn push_vert(&mut self, p: Vec3, n: Vec3, col: [f32; 3], emit: f32) -> u16 {
        let idx = (self.vertices.len() / 10) as u16;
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

    /// Horizontal wheel centered at origin along X axis (rolls around X).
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
            // Tread
            self.push_quad(
                Vec3::new(-hw, py, pz),
                Vec3::new(-hw, ny, nz),
                Vec3::new(hw, ny, nz),
                Vec3::new(hw, py, pz),
                tire,
                0.0,
            );
            // Sidewalls + rim
            let c_rim = if i % 3 == 0 { accent } else { rim };
            let e_rim = if i % 3 == 0 { 0.45 } else { 0.0 };
            self.push_tri(
                Vec3::new(hw, 0.0, 0.0),
                Vec3::new(hw, py, pz),
                Vec3::new(hw, ny, nz),
                tire,
                0.0,
            );
            self.push_tri(
                Vec3::new(-hw, 0.0, 0.0),
                Vec3::new(-hw, ny, nz),
                Vec3::new(-hw, py, pz),
                tire,
                0.0,
            );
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
        let base = (self.vertices.len() / 10) as u16;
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
                let a = base + (i * stride + j) as u16;
                let b = base + ((i + 1) * stride + j) as u16;
                let c = base + ((i + 1) * stride + j + 1) as u16;
                let d = base + (i * stride + j + 1) as u16;
                self.indices.extend_from_slice(&[a, b, d, b, c, d]);
            }
        }
    }

    /// Stylized low-poly pine/palm tree placed around avenues and social plaza.
    pub fn add_tree(&mut self, x: f32, z: f32, scale: f32) {
        self.add_cylinder(
            Vec3::new(x, 0.0, z),
            0.22 * scale,
            0.14 * scale,
            1.7 * scale,
            6,
            [0.14, 0.09, 0.06],
            0.0,
        );
        self.add_cylinder(
            Vec3::new(x, 1.45 * scale, z),
            1.35 * scale,
            0.0,
            2.15 * scale,
            7,
            [0.04, 0.21, 0.16],
            0.0,
        );
        self.add_cylinder(
            Vec3::new(x, 2.55 * scale, z),
            0.98 * scale,
            0.0,
            1.75 * scale,
            7,
            [0.06, 0.28, 0.21],
            0.0,
        );
    }

    /// Boulevard dusk streetlamp with glowing warm sodium/copper fixture.
    pub fn add_lamp(&mut self, x: f32, z: f32, arm_dx: f32, arm_dz: f32) {
        let pole = [0.07, 0.09, 0.12];
        let warm = [1.0, 0.62, 0.28];
        self.add_cylinder(Vec3::new(x, 0.0, z), 0.12, 0.08, 4.6, 6, pole, 0.0);
        self.add_box(
            Vec3::new(x + arm_dx * 0.5, 4.55, z + arm_dz * 0.5),
            Vec3::new(arm_dx.abs().max(0.14), 0.12, arm_dz.abs().max(0.14)),
            pole,
            0.0,
        );
        self.add_box(
            Vec3::new(x + arm_dx, 4.44, z + arm_dz),
            Vec3::new(0.45, 0.16, 0.45),
            warm,
            1.8,
        );
    }

    /// Architectural skyscraper with setback roof & luminous horizontal window bands.
    pub fn add_building(
        &mut self,
        x: f32,
        z: f32,
        w: f32,
        d: f32,
        h: f32,
        base_col: [f32; 3],
        win_col: [f32; 3],
    ) {
        self.add_box(Vec3::new(x, h * 0.5, z), Vec3::new(w, h, d), base_col, 0.0);
        // Setback crown
        self.add_box(
            Vec3::new(x, h + 1.1, z),
            Vec3::new(w * 0.72, 2.2, d * 0.72),
            [base_col[0] * 1.18, base_col[1] * 1.18, base_col[2] * 1.2],
            0.0,
        );
        // Luminous architectural horizontal window strips
        let floors = ((h - 2.5) / 2.9).max(1.0) as i32;
        for f in 0..floors {
            let fy = 2.6 + (f as f32) * 2.9;
            if f % 2 == 0 {
                self.add_box(
                    Vec3::new(x, fy, z),
                    Vec3::new(w + 0.08, 0.42, d + 0.08),
                    win_col,
                    0.95,
                );
            }
        }
        // Subtle glowing roofline rim
        self.add_box(
            Vec3::new(x, h + 0.08, z),
            Vec3::new(w + 0.12, 0.16, d + 0.12),
            win_col,
            1.15,
        );
    }

    /// Drive-in district beacon arch framing each portfolio stop.
    pub fn add_arch(&mut self, x: f32, z: f32, yaw: f32, span: f32, height: f32, accent: [f32; 3]) {
        let dark = [0.045, 0.055, 0.075];
        let (sy, cy) = yaw.sin_cos();
        let half = span * 0.5;
        let p_left = Vec3::new(x - cy * half, height * 0.5, z + sy * half);
        let p_right = Vec3::new(x + cy * half, height * 0.5, z - sy * half);

        self.add_box_yaw(p_left, Vec3::new(0.55, height, 0.55), yaw, dark, 0.0);
        self.add_box_yaw(p_right, Vec3::new(0.55, height, 0.55), yaw, dark, 0.0);
        self.add_box_yaw(
            Vec3::new(x, height + 0.28, z),
            Vec3::new(span + 0.8, 0.56, 0.72),
            yaw,
            dark,
            0.0,
        );
        // Glowing neon strip beneath arch crossbar
        self.add_box_yaw(
            Vec3::new(x, height - 0.02, z),
            Vec3::new(span + 0.15, 0.2, 0.8),
            yaw,
            accent,
            1.8,
        );
        // Side pillar neon stripes
        self.add_box_yaw(
            Vec3::new(x - cy * (half - 0.24), height * 0.5, z + sy * (half - 0.24)),
            Vec3::new(0.14, height * 0.82, 0.62),
            yaw,
            accent,
            1.4,
        );
        self.add_box_yaw(
            Vec3::new(x + cy * (half - 0.24), height * 0.5, z - sy * (half - 0.24)),
            Vec3::new(0.14, height * 0.82, 0.62),
            yaw,
            accent,
            1.4,
        );
    }
}

/// Sleek wedge-silhouette stylized sports coupe (local +Z = forward? Wait: we orient nose at -Z!).
pub fn build_car_chassis() -> MeshBuilder {
    let mut m = MeshBuilder::new();
    let body = [0.065, 0.078, 0.105];     // Deep satin obsidian metallic
    let trim = [0.025, 0.032, 0.045];     // Lower splitter / diffuser
    let glass = [0.02, 0.04, 0.06];       // Tinted canopy
    let accent = [0.13, 0.78, 0.92];      // Cyan cyber stripe (#22D3EE)
    let copper = [0.85, 0.42, 0.16];      // Warm copper brake accent
    let head = [1.0, 0.92, 0.78];         // Warm xenon headlights
    let tail = [1.0, 0.16, 0.14];         // Red tail lightbar

    // Main lower chassis hull (forward = -Z)
    m.add_box(Vec3::new(0.0, 0.54, 0.0), Vec3::new(2.04, 0.46, 4.35), body, 0.0);
    // Side skirts & front splitter
    m.add_box(Vec3::new(0.0, 0.30, -0.05), Vec3::new(2.14, 0.14, 4.52), trim, 0.0);
    // Sloped hood deck
    m.add_box(Vec3::new(0.0, 0.79, -1.05), Vec3::new(1.88, 0.16, 1.85), body, 0.0);
    // Twin cyan accent racing stripes along hood (avoids blending with center road dash)
    m.add_box(Vec3::new(-0.34, 0.88, -1.05), Vec3::new(0.11, 0.04, 1.8), accent, 1.35);
    m.add_box(Vec3::new(0.34, 0.88, -1.05), Vec3::new(0.11, 0.04, 1.8), accent, 1.35);
    // Cabin greenhouse
    m.add_box(Vec3::new(0.0, 1.02, 0.25), Vec3::new(1.62, 0.48, 1.92), glass, 0.0);
    // Roof cap & twin copper edge trims
    m.add_box(Vec3::new(0.0, 1.28, 0.32), Vec3::new(1.48, 0.08, 1.55), body, 0.0);
    m.add_box(Vec3::new(-0.58, 1.33, 0.32), Vec3::new(0.09, 0.03, 1.48), copper, 1.15);
    m.add_box(Vec3::new(0.58, 1.33, 0.32), Vec3::new(0.09, 0.03, 1.48), copper, 1.15);
    // Rear deck & GT wing spoiler
    m.add_box(Vec3::new(-0.68, 0.96, 1.88), Vec3::new(0.09, 0.42, 0.26), trim, 0.0);
    m.add_box(Vec3::new(0.68, 0.96, 1.88), Vec3::new(0.09, 0.42, 0.26), trim, 0.0);
    m.add_box(Vec3::new(0.0, 1.18, 1.92), Vec3::new(1.96, 0.08, 0.48), body, 0.0);
    m.add_box(Vec3::new(-0.98, 1.18, 1.92), Vec3::new(0.06, 0.24, 0.56), accent, 0.9);
    m.add_box(Vec3::new(0.98, 1.18, 1.92), Vec3::new(0.06, 0.24, 0.56), accent, 0.9);
    // Twin headlights (front = -Z)
    m.add_box(Vec3::new(-0.68, 0.62, -2.18), Vec3::new(0.52, 0.14, 0.08), head, 2.5);
    m.add_box(Vec3::new(0.68, 0.62, -2.18), Vec3::new(0.52, 0.14, 0.08), head, 2.5);
    // Full-width taillight bar (rear = +Z)
    m.add_box(Vec3::new(0.0, 0.66, 2.18), Vec3::new(1.78, 0.13, 0.08), tail, 2.0);
    // Side mirror pods
    m.add_box(Vec3::new(-1.08, 0.92, -0.45), Vec3::new(0.24, 0.1, 0.16), body, 0.0);
    m.add_box(Vec3::new(1.08, 0.92, -0.45), Vec3::new(0.24, 0.1, 0.16), body, 0.0);
    // Cyan underglow strip trim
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
    m.add_torus_ring(Vec3::new(0.0, 0.0, 0.0), 3.1, 0.11, 32, 8, [0.13, 0.83, 0.94], 1.6);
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
