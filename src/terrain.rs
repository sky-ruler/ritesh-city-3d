//! Exact single-source-of-truth terrain heightmap (`JTRN` v1).
//! `build_mesh()` emits the EXACT same grid vertices and triangle diagonal split
//! that `height_at(x, z)` evaluates via barycentric interpolation, guaranteeing
//! zero vertical mismatch (0.000 m floating/sinking!) everywhere in the district.

use crate::math::Vec3;
use crate::mesh::MeshBuilder;

pub struct Terrain {
    n: usize,
    min_x: f32,
    max_x: f32,
    min_z: f32,
    max_z: f32,
    heights: Vec<f32>,
    lc: Vec<u8>,
}

impl Terrain {
    pub fn empty() -> Self {
        Self {
            n: 2,
            min_x: -3230.0,
            max_x: -2130.0,
            min_z: 275.0,
            max_z: 1375.0,
            heights: vec![0.8; 4],
            lc: vec![2; 4],
        }
    }

    pub fn from_bytes(raw: &[u8]) -> Result<Self, String> {
        if raw.len() < 24 || &raw[0..4] != b"JTRN" {
            return Err("Invalid JTRN magic".into());
        }
        let ver = u16::from_le_bytes([raw[4], raw[5]]);
        if ver != 1 {
            return Err(format!("Unsupported JTRN version: {ver}"));
        }
        let n = u16::from_le_bytes([raw[6], raw[7]]) as usize;
        let min_x = read_f32(raw, 8);
        let max_x = read_f32(raw, 12);
        let min_z = read_f32(raw, 16);
        let max_z = read_f32(raw, 20);
        let cells = n * n;
        let expected = 24 + cells * 2 + cells;
        if raw.len() < expected {
            return Err("Truncated JTRN terrain payload".into());
        }
        let mut heights = Vec::with_capacity(cells);
        let mut p = 24usize;
        for _ in 0..cells {
            let hq = i16::from_le_bytes([raw[p], raw[p + 1]]);
            heights.push(hq as f32 * 0.05);
            p += 2;
        }
        let lc = raw[p..p + cells].to_vec();
        Ok(Self {
            n,
            min_x,
            max_x,
            min_z,
            max_z,
            heights,
            lc,
        })
    }

    #[inline]
    pub fn bounds(&self) -> (f32, f32, f32, f32) {
        (self.min_x, self.max_x, self.min_z, self.max_z)
    }

    /// Exact barycentric height matching the rendered triangle split `(a, d, b)` & `(b, d, c)`.
    /// `a=(ix,iz)`, `b=(ix+1,iz)`, `c=(ix+1,iz+1)`, `d=(ix,iz+1)`.
    #[inline]
    pub fn height_at(&self, wx: f32, wz: f32) -> f32 {
        if self.n < 2 {
            return 0.0;
        }
        let nf = (self.n - 1) as f32;
        let fx = ((wx - self.min_x) / (self.max_x - self.min_x) * nf).clamp(0.0, nf - 1e-4);
        let fz = ((wz - self.min_z) / (self.max_z - self.min_z) * nf).clamp(0.0, nf - 1e-4);
        let ix = fx as usize;
        let iz = fz as usize;
        let tx = fx - ix as f32;
        let tz = fz - iz as f32;
        let row0 = iz * self.n;
        let row1 = (iz + 1) * self.n;
        let ha = self.heights[row0 + ix];
        let hb = self.heights[row0 + ix + 1];
        let hd = self.heights[row1 + ix];
        let hc = self.heights[row1 + ix + 1];
        if tx + tz <= 1.0 {
            // Triangle (a, d, b)
            ha + tx * (hb - ha) + tz * (hd - ha)
        } else {
            // Triangle (b, d, c)
            hc + (1.0 - tx) * (hd - hc) + (1.0 - tz) * (hb - hc)
        }
    }

    #[inline]
    pub fn normal_at(&self, wx: f32, wz: f32) -> Vec3 {
        let e = ((self.max_x - self.min_x) / (self.n.max(2) - 1) as f32).max(2.0);
        let hl = self.height_at(wx - e, wz);
        let hr = self.height_at(wx + e, wz);
        let hd = self.height_at(wx, wz - e);
        let hu = self.height_at(wx, wz + e);
        Vec3::new(hl - hr, 2.0 * e, hd - hu).normalize()
    }

    /// Emits exact `n × n` terrain mesh with ZERO vertical offset + lush green horizon skirt.
    pub fn build_mesh(&self) -> MeshBuilder {
        let mut m = MeshBuilder::new();
        let g = (self.n - 1).max(1);
        let dx = (self.max_x - self.min_x) / g as f32;
        let dz = (self.max_z - self.min_z) / g as f32;

        for iz in 0..=g {
            let wz = self.min_z + iz as f32 * dz;
            for ix in 0..=g {
                let wx = self.min_x + ix as f32 * dx;
                let wy = self.heights[iz * self.n + ix];
                let nrm = self.normal_at(wx, wz);
                let col = self.land_color(wx, wz, ix, iz);
                // Shader mode -6.0 renders rich organic grass/turf micro-texture across the entire district!
                m.push_vert(Vec3::new(wx, wy, wz), nrm, col, -6.0);
            }
        }
        let stride = (g + 1) as u32;
        for iz in 0..g {
            for ix in 0..g {
                let a = iz as u32 * stride + ix as u32;
                let b = a + 1;
                let c = a + stride + 1;
                let d = a + stride;
                // CCW upward (+Y normal) — exact same diagonal (b -> d) as `height_at`!
                m.indices.extend_from_slice(&[a, d, b, b, d, c]);
            }
        }

        // Seamless distant green Chotanagpur horizon apron so edges never drop into a void
        let skirt_col = [0.068, 0.145, 0.048];
        let ext = 3800.0_f32;
        let sy = -0.35_f32;
        let x0 = self.min_x;
        let x1 = self.max_x;
        let z0 = self.min_z;
        let z1 = self.max_z;
        let strips: [((f32, f32), (f32, f32), (f32, f32), (f32, f32)); 4] = [
            ((x0 - ext, z0 - ext), (x1 + ext, z0 - ext), (x1 + ext, z0), (x0 - ext, z0)), // North
            ((x0 - ext, z1), (x1 + ext, z1), (x1 + ext, z1 + ext), (x0 - ext, z1 + ext)), // South
            ((x0 - ext, z0), (x0, z0), (x0, z1), (x0 - ext, z1)),                         // West
            ((x1, z0), (x1 + ext, z0), (x1 + ext, z1), (x1, z1)),                         // East
        ];
        for (p0, p1, p2, p3) in strips {
            m.push_flat_quad_y(
                (p0.0, sy, p0.1),
                (p1.0, sy, p1.1),
                (p2.0, sy, p2.1),
                (p3.0, sy, p3.1),
                skirt_col,
                -6.0,
            );
        }

        m
    }

    fn land_color(&self, wx: f32, wz: f32, ix: usize, iz: usize) -> [f32; 3] {
        let code = self.lc[iz * self.n + ix];
        let jit = ((wx * 0.029).sin() * (wz * 0.031).cos()) * 0.016;
        match code {
            1 => [0.048 + jit * 0.6, 0.145 + jit, 0.042],      // Deep leafy forest turf
            5 => [0.115 + jit, 0.215 + jit * 1.1, 0.068],      // Open sports field / sunny meadow
            _ => [0.075 + jit * 0.8, 0.195 + jit * 1.2, 0.056], // Lush Contractors Area green lawn!
        }
    }
}

#[inline]
fn read_f32(b: &[u8], off: usize) -> f32 {
    f32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}
