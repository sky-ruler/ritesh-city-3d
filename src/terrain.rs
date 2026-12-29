//! Real Jamshedpur + Dalma Hills terrain heightmap (`JTRN` v1) & far-field skyline (`JSKY` v1).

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
            min_x: -10000.0,
            max_x: 10000.0,
            min_z: -13500.0,
            max_z: 10000.0,
            heights: vec![0.0; 4],
            lc: vec![0; 4],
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
    pub fn height_at(&self, wx: f32, wz: f32) -> f32 {
        if self.n < 2 {
            return 0.0;
        }
        let nf = (self.n - 1) as f32;
        let fx = ((wx - self.min_x) / (self.max_x - self.min_x) * nf).clamp(0.0, nf - 0.001);
        let fz = ((wz - self.min_z) / (self.max_z - self.min_z) * nf).clamp(0.0, nf - 0.001);
        let ix = fx as usize;
        let iz = fz as usize;
        let tx = fx - ix as f32;
        let tz = fz - iz as f32;
        let row0 = iz * self.n;
        let row1 = (iz + 1) * self.n;
        let h00 = self.heights[row0 + ix];
        let h10 = self.heights[row0 + ix + 1];
        let h01 = self.heights[row1 + ix];
        let h11 = self.heights[row1 + ix + 1];
        (h00 * (1.0 - tx) + h10 * tx) * (1.0 - tz) + (h01 * (1.0 - tx) + h11 * tx) * tz
    }

    #[inline]
    pub fn normal_at(&self, wx: f32, wz: f32) -> Vec3 {
        let e = 28.0;
        let hl = self.height_at(wx - e, wz);
        let hr = self.height_at(wx + e, wz);
        let hd = self.height_at(wx, wz - e);
        let hu = self.height_at(wx, wz + e);
        Vec3::new(hl - hr, 2.0 * e, hd - hu).normalize()
    }

    /// Builds a clean 129x129 terrain mesh covering Jamshedpur + Dalma Hills (real normals & landcover colors).
    pub fn build_mesh(&self) -> MeshBuilder {
        let mut m = MeshBuilder::new();
        let g = 144usize;
        let dx = (self.max_x - self.min_x) / g as f32;
        let dz = (self.max_z - self.min_z) / g as f32;

        // Pre-emit vertices
        for iz in 0..=g {
            let wz = self.min_z + iz as f32 * dz;
            for ix in 0..=g {
                let wx = self.min_x + ix as f32 * dx;
                let wy = self.height_at(wx, wz) - 0.14; // sit slightly below roads
                let nrm = self.normal_at(wx, wz);
                let col = self.land_color(wx, wz, wy, nrm.y);
                m.push_vert(Vec3::new(wx, wy, wz), nrm, col, 0.0);
            }
        }
        let stride = (g + 1) as u32;
        for iz in 0..g {
            for ix in 0..g {
                let a = iz as u32 * stride + ix as u32;
                let b = a + 1;
                let c = a + stride + 1;
                let d = a + stride;
                // CCW upward (+Y normal)
                m.indices.extend_from_slice(&[a, d, b, b, d, c]);
            }
        }
        m
    }

    fn land_color(&self, wx: f32, wz: f32, wy: f32, ny: f32) -> [f32; 3] {
        let nf = (self.n - 1) as f32;
        let ix = (((wx - self.min_x) / (self.max_x - self.min_x) * nf).round() as isize).clamp(0, (self.n - 1) as isize) as usize;
        let iz = (((wz - self.min_z) / (self.max_z - self.min_z) * nf).round() as isize).clamp(0, (self.n - 1) as isize) as usize;
        let code = self.lc[iz * self.n + ix];

        // Deterministic micro-variation for rich natural Jamshedpur & Dalma palette
        let jit = ((wx * 0.017).sin() * (wz * 0.021).cos()) * 0.014;
        let mut col = match code {
            1 => [0.032 + jit, 0.105 + jit * 1.2, 0.030], // Lush Dalma / Jubilee forest green
            2 => [0.048 + jit, 0.135 + jit, 0.038],       // Park / campus grass
            3 => [0.115 + jit, 0.112 + jit, 0.106],       // Urban residential earth/concrete
            4 => [0.095 + jit, 0.088, 0.084],             // Industrial Tata Steel slag/earth
            5 => [0.088 + jit, 0.125 + jit, 0.042],       // Open fields
            _ => [0.072 + jit, 0.105 + jit, 0.048],       // Warm green Chotanagpur plain
        };

        // Steep Dalma rocky outcrops stay subtle dark slate-olive rather than pale sand
        if wy > 28.0 {
            let rock = (1.0 - ny).clamp(0.0, 1.0) * 1.6;
            col[0] = col[0] + (0.065 - col[0]) * rock.clamp(0.0, 0.55);
            col[1] = col[1] + (0.082 - col[1]) * rock.clamp(0.0, 0.55);
            col[2] = col[2] + (0.055 - col[2]) * rock.clamp(0.0, 0.55);
        }
        col
    }
}

/// Builds far-field Jamshedpur city skyline silhouettes from `www/skyline.bin` (`JSKY` v1).
pub fn build_skyline_mesh(raw: &[u8]) -> Result<MeshBuilder, String> {
    if raw.len() < 10 || &raw[0..4] != b"JSKY" {
        return Err("Invalid JSKY magic".into());
    }
    let count = u32::from_le_bytes([raw[6], raw[7], raw[8], raw[9]]) as usize;
    let mut m = MeshBuilder::new();
    let mut p = 10usize;
    for _ in 0..count {
        if p + 12 > raw.len() {
            break;
        }
        let cx = i16::from_le_bytes([raw[p], raw[p + 1]]) as f32;
        let sy = i16::from_le_bytes([raw[p + 2], raw[p + 3]]) as f32 * 0.25;
        let cz = i16::from_le_bytes([raw[p + 4], raw[p + 5]]) as f32;
        let sx = u16::from_le_bytes([raw[p + 6], raw[p + 7]]) as f32 * 0.5;
        let sz = u16::from_le_bytes([raw[p + 8], raw[p + 9]]) as f32 * 0.5;
        let h = raw[p + 10] as f32 * 0.5;
        let style = raw[p + 11];
        p += 12;

        // Avoid overlapping full-detail Sakchi/Jubilee/Dimna/Tata Steel & handcrafted campuses
        if cx.hypot(cz) < 1100.0
            || (cx + 1221.2).hypot(cz + 545.5) < 420.0
            || (cx - 4785.0).hypot(cz + 6060.0) < 350.0
            || (cx + 195.0).hypot(cz - 1898.0) < 450.0
            || crate::landmarks::is_inside_campus(cx, cz, 24.0)
        {
            continue;
        }

        let col = match style {
            1 => [0.22, 0.24, 0.28],
            2 => [0.16, 0.18, 0.22],
            3 => [0.36, 0.18, 0.14],
            4 => [0.40, 0.44, 0.46],
            5 => [0.48, 0.26, 0.12],
            6 => [0.30, 0.28, 0.26],
            _ => [0.28, 0.25, 0.22],
        };
        m.add_box(Vec3::new(cx, sy + h * 0.5 - 0.5, cz), Vec3::new(sx, h, sz), col, -3.0);
    }
    Ok(m)
}

#[inline]
fn read_f32(b: &[u8], off: usize) -> f32 {
    f32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}
