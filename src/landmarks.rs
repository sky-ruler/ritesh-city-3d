//! Handcrafted iconic Jamshedpur hero landmarks anchored onto real DEM terrain:
//!   - Dimna Dam concrete wall, spillway gates & watchtowers
//!   - Tata Steel Works (hyperbolic cooling towers, twin striped stacks, blast furnaces)
//!   - Mango Bridge & Adityapur Toll Bridge arches, piers & toll plaza canopy
//!   - Jubilee Park central fountain plaza & rose garden colonnade
//!   - JRD Tata Sports Complex & Keenan Stadium bowls + floodlight pylons
//!   - Tatanagar Railway Station arched canopy & coach silhouettes
//!   - Sakchi Golchakkar RK Monument & 6 glowing portfolio district arches
//!   - Real-life Jamshedpur school campuses: RVS Academy (Dimna Rd, Mango),
//!     DAV Public School (Contractors Area, Bistupur), and DAV Patel Nagar

use crate::math::Vec3;
use crate::mesh::MeshBuilder;
use crate::terrain::Terrain;
use crate::world::DISTRICTS;

/// Oriented bounding box `(cx, cz, yaw, hx, hz)` for handcrafted hero campuses.
/// Generic Overture boxes & street trees inside these exact rotated campus footprints
/// are omitted so zero background cubes clip through school buildings or courtyards,
/// while neighboring houses across the road stay untouched.
pub const CAMPUS_CLEAR_BOXES: [(f32, f32, f32, f32, f32); 3] = [
    // RVS Academy (Dimna Road, Mango) — covers local x=[-28..+63], z=[-62..+45]
    // centered at local (+17.5, -8.5) in frame (3025, -4382, yaw=-0.262)
    (3044.1, -4385.7, -0.262, 46.5, 54.0),
    // DAV Public School (Road No. 4, Contractors Area, Bistupur)
    // covers local x=[-64..+82], z=[-69..+46] centered at local (+9, -11.5)
    (-2673.0, 812.2, 0.165, 74.0, 58.5),
    // DAV Public School (Patel Nagar / Agrico) — covers front gate house at (1474.6, -329.8)
    (1490.0, -306.0, 0.29, 38.0, 48.0),
];

/// Returns true if world `(wx, wz)` falls inside any handcrafted school campus footprint
/// (expanded by `pad` meters for keeping trees/props off walls and courtyards).
#[inline]
pub fn is_inside_campus(wx: f32, wz: f32, pad: f32) -> bool {
    for &(cx, cz, yaw, hx, hz) in &CAMPUS_CLEAR_BOXES {
        let dx = wx - cx;
        let dz = wz - cz;
        let (sy, cy) = yaw.sin_cos();
        let lx = dx * cy - dz * sy;
        let lz = dx * sy + dz * cy;
        if lx.abs() <= hx + pad && lz.abs() <= hz + pad {
            return true;
        }
    }
    false
}

pub fn build_hero_landmarks(terrain: &Terrain) -> MeshBuilder {
    let mut m = MeshBuilder::new();

    // 1. Sakchi Golchakkar RK Monument + 6 portfolio arches (seated cleanly on real terrain)
    let sy = terrain.height_at(0.0, 0.0);
    m.add_cylinder(Vec3::new(0.0, sy, 0.0), 7.2, 6.8, 0.45, 24, [0.28, 0.30, 0.34], 0.0);
    m.add_cylinder(Vec3::new(0.0, sy + 0.45, 0.0), 6.0, 6.0, 0.2, 24, [0.08, 0.28, 0.14], 0.0);
    m.add_box_yaw(Vec3::new(-1.1, sy + 4.1, 0.0), Vec3::new(0.75, 5.6, 1.5), 0.22, [0.08, 0.11, 0.15], 0.0);
    m.add_box_yaw(Vec3::new(-1.1, sy + 4.1, 0.78), Vec3::new(0.24, 5.2, 0.12), 0.22, [0.10, 0.76, 0.90], 1.2);
    m.add_box_yaw(Vec3::new(-1.1, sy + 4.1, -0.78), Vec3::new(0.24, 5.2, 0.12), 0.22, [0.10, 0.76, 0.90], 1.2);
    m.add_box_yaw(Vec3::new(1.1, sy + 4.4, 0.0), Vec3::new(0.75, 6.3, 1.5), -0.22, [0.08, 0.11, 0.15], 0.0);
    m.add_box_yaw(Vec3::new(1.1, sy + 4.4, 0.78), Vec3::new(0.24, 5.9, 0.12), -0.22, [0.90, 0.48, 0.18], 1.15);
    m.add_box_yaw(Vec3::new(1.1, sy + 4.4, -0.78), Vec3::new(0.24, 5.9, 0.12), -0.22, [0.90, 0.48, 0.18], 1.15);
    m.add_box(Vec3::new(0.0, sy + 4.9, 0.0), Vec3::new(2.6, 0.34, 0.34), [0.10, 0.76, 0.90], 1.3);

    for d in &DISTRICTS {
        let dy = terrain.height_at(d.arch_x, d.arch_z);
        m.add_arch(d.arch_x, dy, d.arch_z, d.arch_yaw, 11.4, 8.2, d.accent);
    }

    // 2. Dimna Dam concrete wall, spillway bays & observation towers (real OSM dam coordinates)
    build_dimna_dam(&mut m, terrain);

    // 3. Tata Steel Works — iconic Jamshedpur cooling towers, chimneys & blast furnaces
    build_tata_steel_works(&mut m, terrain);

    // 4. Mango Bridge & Adityapur Toll Bridge — truss arches, river piers & toll plaza
    build_bridges(&mut m, terrain);

    // 5. Jubilee Park fountain plaza & rose garden avenues
    build_jubilee_park(&mut m, terrain);

    // 6. JRD Tata Sports Complex & Keenan Stadium — bowl seating + floodlights
    build_stadium(&mut m, terrain, -3190.0, -2040.0, 48.0, 62.0); // JRD Sports Complex (Sonari)
    build_stadium(&mut m, terrain, -1480.0, 740.0, 44.0, 56.0);   // Keenan Stadium (Bistupur)

    // 7. Tatanagar Railway Station — arched canopy + coaches
    build_tatanagar_station(&mut m, terrain);

    // 8. P&M Hi-Tech City Centre Mall (Bistupur)
    build_pm_mall(&mut m, terrain);

    // 9. Real-life Jamshedpur school campuses (exact GPS & Overture satellite orientations)
    build_rvs_academy(&mut m, terrain);
    build_dav_bistupur(&mut m, terrain);
    build_dav_patel_nagar(&mut m, terrain);

    m
}

fn build_dimna_dam(m: &mut MeshBuilder, terrain: &Terrain) {
    // Primary East Dam wall near (4776, -6046) & West Spillway near (4267, -6305)
    let concrete = [0.46, 0.45, 0.42];
    let dark_conc = [0.28, 0.28, 0.27];
    let rail = [0.74, 0.72, 0.66];
    let gate = [0.16, 0.22, 0.28];
    let y_e = terrain.height_at(4785.0, -6060.0) - 2.0;

    // Massive concrete embankment + road crest
    m.add_box_yaw(Vec3::new(4785.0, y_e + 7.5, -6060.0), Vec3::new(140.0, 15.0, 22.0), -0.08, concrete, 0.0);
    m.add_box_yaw(Vec3::new(4785.0, y_e + 15.4, -6060.0), Vec3::new(142.0, 1.0, 12.0), -0.08, [0.18, 0.19, 0.21], 0.0);
    m.add_box_yaw(Vec3::new(4785.0, y_e + 16.4, -6054.0), Vec3::new(142.0, 1.4, 0.9), -0.08, rail, 0.0);
    m.add_box_yaw(Vec3::new(4785.0, y_e + 16.4, -6066.0), Vec3::new(142.0, 1.4, 0.9), -0.08, rail, 0.0);

    // 7 spillway steel gates & buttress piers
    for i in -3..=3 {
        let off = i as f32 * 18.0;
        m.add_box_yaw(Vec3::new(4785.0 + off, y_e + 8.0, -6046.0), Vec3::new(3.2, 16.0, 8.0), -0.08, dark_conc, 0.0);
        if i < 3 {
            m.add_box_yaw(Vec3::new(4785.0 + off + 9.0, y_e + 6.5, -6048.5), Vec3::new(14.5, 9.0, 2.0), -0.08, gate, 0.0);
        }
    }
    // Twin observation watchtowers at ends of Dimna Dam
    for sx in [-64.0_f32, 64.0_f32] {
        let tx = 4785.0 + sx;
        let tz = -6060.0;
        m.add_cylinder(Vec3::new(tx, y_e + 14.0, tz), 4.2, 3.6, 12.0, 10, concrete, 0.0);
        m.add_cylinder(Vec3::new(tx, y_e + 26.0, tz), 5.2, 0.6, 3.8, 10, [0.58, 0.24, 0.14], 0.0);
    }

    // West dam section near (4267, -6295)
    let y_w = terrain.height_at(4267.0, -6295.0) - 2.0;
    m.add_box_yaw(Vec3::new(4267.0, y_w + 6.8, -6295.0), Vec3::new(18.0, 14.0, 96.0), 0.12, concrete, 0.0);
    m.add_box_yaw(Vec3::new(4267.0, y_w + 14.4, -6295.0), Vec3::new(10.0, 1.0, 96.0), 0.12, [0.18, 0.19, 0.21], 0.0);
}

fn build_tata_steel_works(m: &mut MeshBuilder, terrain: &Terrain) {
    // Centered in real Tata Steel Works industrial complex south of Sakchi/Bistupur
    let base_x = -195.0_f32;
    let base_z = 1898.0_f32;
    let by = terrain.height_at(base_x, base_z);
    let steel = [0.22, 0.24, 0.27];
    let rust = [0.42, 0.22, 0.16];
    let conc = [0.48, 0.46, 0.44];
    let beacon = [0.95, 0.28, 0.12];

    // 3 iconic hyperbolic cooling towers
    for (dx, dz, sc) in [(-140.0, -40.0, 1.0), (-82.0, -52.0, 0.92), (-112.0, 18.0, 1.08)] {
        let tx = base_x + dx;
        let tz = base_z + dz;
        let y = terrain.height_at(tx, tz);
        m.add_cylinder(Vec3::new(tx, y, tz), 22.0 * sc, 13.5 * sc, 28.0 * sc, 16, conc, 0.0);
        m.add_cylinder(Vec3::new(tx, y + 28.0 * sc, tz), 13.5 * sc, 15.8 * sc, 24.0 * sc, 16, conc, 0.0);
    }

    // 2 tall red-and-white striped smokestacks
    for (dx, dz, h) in [(90.0, -30.0, 96.0), (138.0, 12.0, 82.0)] {
        let sx = base_x + dx;
        let sz = base_z + dz;
        let y = terrain.height_at(sx, sz);
        m.add_cylinder(Vec3::new(sx, y, sz), 5.8, 3.2, h, 12, [0.46, 0.45, 0.43], 0.0);
        m.add_cylinder(Vec3::new(sx, y + h - 18.0, sz), 3.9, 3.5, 8.0, 12, [0.76, 0.18, 0.14], 0.0);
        m.add_cylinder(Vec3::new(sx, y + h - 8.0, sz), 3.5, 3.2, 6.0, 12, [0.85, 0.85, 0.84], 0.0);
        m.add_box(Vec3::new(sx, y + h + 1.4, sz), Vec3::new(2.2, 2.2, 2.2), beacon, 2.0);
    }

    // Twin blast furnace silhouettes & rolling mill hall
    for dx in [-10.0_f32, 36.0_f32] {
        m.add_cylinder(Vec3::new(base_x + dx, by, base_z - 10.0), 11.5, 9.2, 46.0, 12, rust, 0.0);
        m.add_cylinder(Vec3::new(base_x + dx, by + 46.0, base_z - 10.0), 9.2, 3.0, 14.0, 12, steel, 0.0);
    }
    m.add_box(Vec3::new(base_x + 12.0, by + 13.0, base_z + 75.0), Vec3::new(170.0, 26.0, 52.0), steel, 0.0);
    m.add_box(Vec3::new(base_x + 12.0, by + 27.5, base_z + 75.0), Vec3::new(174.0, 3.5, 42.0), rust, 0.0);
}

fn build_bridges(m: &mut MeshBuilder, terrain: &Terrain) {
    let steel = [0.68, 0.72, 0.76];
    let conc = [0.46, 0.46, 0.44];
    let orange = [0.85, 0.38, 0.16];

    // Mango Bridge twin steel-arch portals spanning Subarnarekha River around (677, -1380)
    let my = terrain.height_at(677.3, -1380.4);
    for off in [-65.0_f32, 0.0_f32, 65.0_f32] {
        let pz = -1380.4 + off;
        let px = 677.3 + off * 0.28;
        m.add_cylinder(Vec3::new(px - 10.5, my - 5.0, pz), 2.4, 2.0, 9.0, 8, conc, 0.0);
        m.add_cylinder(Vec3::new(px + 10.5, my - 5.0, pz), 2.4, 2.0, 9.0, 8, conc, 0.0);
        m.add_arch(px, my + 0.5, pz, 0.28, 22.0, 11.5, orange);
    }

    // Adityapur Toll Bridge cable-pylon towers + toll plaza canopy around (-4453, 846)
    let ay = terrain.height_at(-4453.6, 846.0);
    for off in [-80.0_f32, 80.0_f32] {
        let px = -4453.6 + off;
        let pz = 846.0 - off * 0.15;
        m.add_box(Vec3::new(px, ay + 16.0, pz - 12.0), Vec3::new(3.2, 34.0, 3.2), steel, 0.0);
        m.add_box(Vec3::new(px, ay + 16.0, pz + 12.0), Vec3::new(3.2, 34.0, 3.2), steel, 0.0);
        m.add_box(Vec3::new(px, ay + 31.0, pz), Vec3::new(2.8, 3.2, 26.5), steel, 0.0);
        m.add_box(Vec3::new(px, ay + 33.2, pz), Vec3::new(1.4, 1.4, 1.4), [0.16, 0.85, 0.96], 1.8);
    }
    // Toll plaza roof canopy
    m.add_box_yaw(Vec3::new(-4535.0, ay + 7.2, 880.0), Vec3::new(14.0, 1.4, 34.0), -0.15, [0.14, 0.36, 0.56], 0.0);
}

fn build_jubilee_park(m: &mut MeshBuilder, terrain: &Terrain) {
    let jx = -1221.2_f32;
    let jz = -545.5_f32;
    let y = terrain.height_at(jx, jz);
    // Grand circular marble fountain terrace
    m.add_cylinder(Vec3::new(jx, y, jz), 16.0, 15.6, 0.6, 20, [0.68, 0.64, 0.58], 0.0);
    m.add_cylinder(Vec3::new(jx, y + 0.6, jz), 12.0, 12.0, 0.25, 20, [0.10, 0.44, 0.58], 0.6);
    m.add_cylinder(Vec3::new(jx, y + 0.6, jz), 2.8, 1.2, 5.2, 12, [0.76, 0.72, 0.66], 0.0);
    m.add_box(Vec3::new(jx, y + 6.2, jz), Vec3::new(1.8, 1.8, 1.8), [0.18, 0.85, 0.98], 1.6);

    // Symmetrical rose garden beds & avenue trees
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::FRAC_PI_4;
        let rx = jx + a.cos() * 28.0;
        let rz = jz + a.sin() * 28.0;
        m.add_cylinder(Vec3::new(rx, y, rz), 5.2, 5.0, 0.5, 10, [0.58, 0.14, 0.22], 0.0);
        m.add_tree(jx + a.cos() * 44.0, terrain.height_at(jx + a.cos() * 44.0, jz + a.sin() * 44.0), jz + a.sin() * 44.0, 1.6);
    }
}

fn build_stadium(m: &mut MeshBuilder, terrain: &Terrain, cx: f32, cz: f32, rx: f32, rz: f32) {
    let y = terrain.height_at(cx, cz);
    // Lush green pitch
    m.add_box(Vec3::new(cx, y + 0.22, cz), Vec3::new(rx * 1.4, 0.35, rz * 1.4), [0.09, 0.34, 0.12], 0.0);
    // Stepped concrete bowl stands (4 sides)
    let stand = [0.48, 0.48, 0.50];
    let roof = [0.16, 0.32, 0.48];
    for (ox, oz, sx, sz) in [
        (0.0, -rz, rx * 2.0, 16.0),
        (0.0, rz, rx * 2.0, 16.0),
        (-rx, 0.0, 16.0, rz * 1.9),
        (rx, 0.0, 16.0, rz * 1.9),
    ] {
        m.add_box(Vec3::new(cx + ox, y + 7.5, cz + oz), Vec3::new(sx, 15.0, sz), stand, 0.0);
        m.add_box(Vec3::new(cx + ox, y + 16.0, cz + oz), Vec3::new(sx * 1.02, 1.4, sz * 1.05), roof, 0.0);
    }
    // 4 iconic tall floodlight pylons
    for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let px = cx + sx * (rx + 12.0);
        let pz = cz + sz * (rz + 12.0);
        m.add_cylinder(Vec3::new(px, y, pz), 1.4, 0.9, 38.0, 8, [0.58, 0.60, 0.64], 0.0);
        m.add_box(Vec3::new(px, y + 38.5, pz), Vec3::new(6.8, 3.2, 2.2), [1.0, 0.95, 0.82], 1.75);
    }
}

fn build_tatanagar_station(m: &mut MeshBuilder, terrain: &Terrain) {
    let tx = -205.0_f32;
    let tz = 4035.0_f32;
    let y = terrain.height_at(tx, tz);
    // Main heritage station façade + clock tower
    m.add_box(Vec3::new(tx, y + 6.5, tz - 22.0), Vec3::new(92.0, 13.0, 18.0), [0.68, 0.56, 0.42], 0.0);
    m.add_box(Vec3::new(tx, y + 15.5, tz - 22.0), Vec3::new(14.0, 18.0, 14.0), [0.64, 0.48, 0.34], 0.0);
    m.add_box(Vec3::new(tx, y + 25.0, tz - 22.0), Vec3::new(16.0, 2.0, 16.0), [0.58, 0.22, 0.14], 0.0);
    // 3 long platform canopies + parked train coaches
    for p_i in 0..3 {
        let pz = tz + p_i as f32 * 22.0;
        m.add_box(Vec3::new(tx, y + 5.8, pz), Vec3::new(145.0, 0.9, 8.2), [0.16, 0.34, 0.52], 0.0);
        m.add_box(Vec3::new(tx, y + 2.2, pz + 9.0), Vec3::new(112.0, 3.4, 3.2), [0.14, 0.32, 0.58], 0.0);
        m.add_box(Vec3::new(tx, y + 2.8, pz + 9.0), Vec3::new(110.0, 0.7, 3.35), [0.92, 0.78, 0.42], 0.4);
    }
}

fn build_pm_mall(m: &mut MeshBuilder, terrain: &Terrain) {
    let mx = -2740.0_f32;
    let mz = 1260.0_f32;
    let y = terrain.height_at(mx, mz);
    // Multi-tier contemporary glass & warm terracotta shopping mall
    m.add_box(Vec3::new(mx, y + 11.0, mz), Vec3::new(68.0, 22.0, 48.0), [0.18, 0.24, 0.32], 0.0);
    m.add_box(Vec3::new(mx, y + 11.0, mz + 24.4), Vec3::new(58.0, 17.0, 0.8), [0.22, 0.62, 0.78], 0.65);
    m.add_box(Vec3::new(mx, y + 23.0, mz), Vec3::new(72.0, 2.4, 52.0), [0.76, 0.36, 0.16], 0.0);
}

// ============================================================================
// REAL-LIFE SCHOOL CAMPUS ARCHITECTURE HELPERS (RVS ACADEMY & DAV SCHOOLS)
// ============================================================================

struct CampusFrame<'a> {
    ox: f32,
    oz: f32,
    base_y: f32,
    yaw: f32,
    sy: f32,
    cy: f32,
    terrain: &'a Terrain,
}

impl<'a> CampusFrame<'a> {
    fn new(ox: f32, oz: f32, yaw: f32, terrain: &'a Terrain) -> Self {
        let (sy, cy) = yaw.sin_cos();
        Self {
            ox,
            oz,
            base_y: terrain.height_at(ox, oz),
            yaw,
            sy,
            cy,
            terrain,
        }
    }

    #[inline]
    fn world_xz(&self, lx: f32, lz: f32) -> (f32, f32) {
        (self.ox + lx * self.cy + lz * self.sy, self.oz - lx * self.sy + lz * self.cy)
    }

    #[inline]
    fn pt(&self, lx: f32, ly: f32, lz: f32) -> Vec3 {
        let (wx, wz) = self.world_xz(lx, lz);
        Vec3::new(wx, self.base_y + ly, wz)
    }

    #[inline]
    fn b(&self, m: &mut MeshBuilder, lx: f32, ly: f32, lz: f32, sx: f32, sy: f32, sz: f32, col: [f32; 3], emit: f32) {
        m.add_box_yaw(self.pt(lx, ly, lz), Vec3::new(sx, sy, sz), self.yaw, col, emit);
    }

    #[inline]
    fn cyl(&self, m: &mut MeshBuilder, lx: f32, ly: f32, lz: f32, rb: f32, rt: f32, h: f32, segs: u32, col: [f32; 3]) {
        m.add_cylinder(self.pt(lx, ly, lz), rb, rt, h, segs, col, 0.0);
    }

    #[inline]
    fn tree(&self, m: &mut MeshBuilder, lx: f32, lz: f32, scale: f32) {
        let (wx, wz) = self.world_xz(lx, lz);
        let ty = self.base_y.max(self.terrain.height_at(wx, wz) - 0.15);
        m.add_tree(wx, ty, wz, scale);
    }

    /// Detailed multi-storey Indian school wing with plinth, recessed glazing bays,
    /// horizontal floor-slab bands, projecting chajja sunshades, vertical pilasters,
    /// and rooftop parapet trim. `along_x = true` puts main facades on +/-Z.
    #[allow(clippy::too_many_arguments)]
    fn school_wing(
        &self,
        m: &mut MeshBuilder,
        cx: f32,
        cz: f32,
        len: f32,
        depth: f32,
        floors: u32,
        floor_h: f32,
        along_x: bool,
        wall: [f32; 3],
        accent: [f32; 3],
        trim: [f32; 3],
        parapet_cap: [f32; 3],
        glass: [f32; 3],
    ) {
        let h_body = floors as f32 * floor_h;
        let plinth_h = 0.85;
        let skirt = 1.4; // bury skirt slightly so sloped terrain never leaves gaps
        let sx = if along_x { len } else { depth };
        let sz = if along_x { depth } else { len };

        // Foundation plinth (concrete-stone base)
        self.b(m, cx, (plinth_h - skirt) * 0.5, cz, sx + 0.55, plinth_h + skirt, sz + 0.55, [0.46, 0.44, 0.41], 0.0);
        // Main stucco volume
        self.b(m, cx, plinth_h + h_body * 0.5, cz, sx, h_body, sz, wall, 0.0);

        // Floor slab cornices, accent frieze bands, recessed classroom windows & chajja sunshades
        let bays = ((len / 6.2).round() as i32).max(2);
        let bay_step = (len - 2.4) / bays as f32;
        for f in 0..floors {
            let fy = plinth_h + f as f32 * floor_h;
            let band_y = fy + floor_h - 0.16;
            // Accent horizontal band per storey
            self.b(m, cx, band_y, cz, sx + 0.28, 0.42, sz + 0.28, accent, 0.0);
            // Crisp white floor slab edge
            self.b(m, cx, band_y + 0.28, cz, sx + 0.56, 0.18, sz + 0.56, trim, 0.0);

            // Continuous slender chajja / balcony ledge running along both long sides
            let wy = fy + floor_h * 0.54;
            for side in [-1.0_f32, 1.0_f32] {
                if along_x {
                    let fz = cz + side * (depth * 0.5);
                    self.b(m, cx, wy + 0.92, fz + side * 0.42, len - 0.4, 0.18, 0.85, trim, 0.0);
                } else {
                    let fx = cx + side * (depth * 0.5);
                    self.b(m, fx + side * 0.42, wy + 0.92, cz, 0.85, 0.18, len - 0.4, trim, 0.0);
                }
            }

            // Classroom window bays + subtle warm evening sheen
            for bi in 0..bays {
                let off = -len * 0.5 + 1.2 + (bi as f32 + 0.5) * bay_step;
                let win_w = (bay_step * 0.62).clamp(2.2, 4.1);
                let win_h = floor_h * 0.42;
                let lit = if (f + bi as u32) % 3 == 0 { -3.0 } else { 0.0 };
                for side in [-1.0_f32, 1.0_f32] {
                    if along_x {
                        let fz = cz + side * (depth * 0.5 + 0.08);
                        self.b(m, cx + off, wy, fz, win_w + 0.3, win_h + 0.26, 0.12, trim, 0.0);
                        self.b(m, cx + off, wy, fz + side * 0.08, win_w, win_h, 0.12, glass, lit);
                    } else {
                        let fx = cx + side * (depth * 0.5 + 0.08);
                        self.b(m, fx, wy, cz + off, 0.12, win_h + 0.26, win_w + 0.3, trim, 0.0);
                        self.b(m, fx + side * 0.08, wy, cz + off, 0.12, win_h, win_w, glass, lit);
                    }
                }
            }
        }

        // Rhythmic vertical structural pilasters between classroom bays
        for bi in 0..=bays {
            let off = -len * 0.5 + 1.2 + bi as f32 * bay_step;
            for side in [-1.0_f32, 1.0_f32] {
                if along_x {
                    let fz = cz + side * (depth * 0.5 + 0.12);
                    self.b(m, cx + off, plinth_h + h_body * 0.5, fz, 0.52, h_body, 0.36, if bi == 0 || bi == bays { accent } else { trim }, 0.0);
                } else {
                    let fx = cx + side * (depth * 0.5 + 0.12);
                    self.b(m, fx, plinth_h + h_body * 0.5, cz + off, 0.36, h_body, 0.52, if bi == 0 || bi == bays { accent } else { trim }, 0.0);
                }
            }
        }

        // Roof deck slab + parapet walls + accent coping
        let roof_y = plinth_h + h_body;
        let roof_col = [0.54, 0.52, 0.49];
        self.b(m, cx, roof_y + 0.12, cz, sx + 0.1, 0.24, sz + 0.1, roof_col, 0.0);
        let ph = 1.15;
        let pt = 0.48;
        self.b(m, cx, roof_y + ph * 0.5, cz - sz * 0.5 + pt * 0.5, sx, ph, pt, wall, 0.0);
        self.b(m, cx, roof_y + ph * 0.5, cz + sz * 0.5 - pt * 0.5, sx, ph, pt, wall, 0.0);
        self.b(m, cx - sx * 0.5 + pt * 0.5, roof_y + ph * 0.5, cz, pt, ph, sz, wall, 0.0);
        self.b(m, cx + sx * 0.5 - pt * 0.5, roof_y + ph * 0.5, cz, pt, ph, sz, wall, 0.0);
        // Parapet coping cap in school accent color
        self.b(m, cx, roof_y + ph + 0.12, cz - sz * 0.5 + pt * 0.5, sx + 0.22, 0.24, pt + 0.2, parapet_cap, 0.0);
        self.b(m, cx, roof_y + ph + 0.12, cz + sz * 0.5 - pt * 0.5, sx + 0.22, 0.24, pt + 0.2, parapet_cap, 0.0);
        self.b(m, cx - sx * 0.5 + pt * 0.5, roof_y + ph + 0.12, cz, pt + 0.2, 0.24, sz + 0.22, parapet_cap, 0.0);
        self.b(m, cx + sx * 0.5 - pt * 0.5, roof_y + ph + 0.12, cz, pt + 0.2, 0.24, sz + 0.22, parapet_cap, 0.0);
    }

    /// Elevated Indian rooftop water tank on 4 slim pillars.
    fn rooftop_tank(&self, m: &mut MeshBuilder, lx: f32, roof_y: f32, lz: f32, tank_col: [f32; 3]) {
        for dx in [-1.1_f32, 1.1_f32] {
            for dz in [-1.1_f32, 1.1_f32] {
                self.b(m, lx + dx, roof_y + 1.15, lz + dz, 0.28, 2.3, 0.28, [0.58, 0.56, 0.54], 0.0);
            }
        }
        self.b(m, lx, roof_y + 2.35, lz, 2.9, 0.26, 2.9, [0.46, 0.45, 0.43], 0.0);
        self.cyl(m, lx, roof_y + 2.48, lz, 1.25, 1.25, 2.1, 10, tank_col);
        self.cyl(m, lx, roof_y + 4.58, lz, 1.30, 0.2, 0.4, 10, tank_col);
    }

    /// Compound boundary wall segment with rhythmic masonry pillars and accent coping.
    fn boundary_wall(
        &self,
        m: &mut MeshBuilder,
        x0: f32,
        z0: f32,
        x1: f32,
        z1: f32,
        wall: [f32; 3],
        pillar: [f32; 3],
        iron: [f32; 3],
    ) {
        let len = (x1 - x0).hypot(z1 - z0);
        if len < 1.0 {
            return;
        }
        let along_x = (x1 - x0).abs() >= (z1 - z0).abs();
        let mx = (x0 + x1) * 0.5;
        let mz = (z0 + z1) * 0.5;
        let sx = if along_x { len } else { 0.42 };
        let sz = if along_x { 0.42 } else { len };
        // Lower masonry wall + iron grille top band + cap
        self.b(m, mx, 0.6, mz, sx, 2.2, sz, wall, 0.0);
        self.b(m, mx, 1.78, mz, sx + 0.14, 0.18, sz + 0.14, pillar, 0.0);
        self.b(m, mx, 2.25, mz, if along_x { len } else { 0.12 }, 0.72, if along_x { 0.12 } else { len }, iron, 0.0);
        let posts = (len / 7.5).ceil() as i32;
        for i in 0..=posts {
            let t = i as f32 / posts.max(1) as f32;
            let px = x0 + (x1 - x0) * t;
            let pz = z0 + (z1 - z0) * t;
            self.b(m, px, 1.1, pz, 0.72, 3.2, 0.72, pillar, 0.0);
            self.b(m, px, 2.78, pz, 0.90, 0.22, 0.90, [0.88, 0.86, 0.82], 0.0);
        }
    }

    /// Grand school entrance gate facing +/-Z with twin masonry pillars, header signboard,
    /// raised 3D block lettering (reads left-to-right from outside!), open gates & guard cabin.
    #[allow(clippy::too_many_arguments)]
    fn entrance_gate(
        &self,
        m: &mut MeshBuilder,
        gx: f32,
        gz: f32,
        opening: f32,
        wall_col: [f32; 3],
        accent: [f32; 3],
        gold: [f32; 3],
        outward_z: f32,
        label: &str,
    ) {
        let half = opening * 0.5;
        let iron = [0.09, 0.10, 0.12];
        // Dark charcoal asphalt approach apron seated flush onto real sloping terrain
        let hw = (opening + 5.6) * 0.5;
        let z0 = gz - outward_z * 1.0;
        let z1 = gz + outward_z * 14.5;
        let (ax, az) = self.world_xz(gx - hw, z0);
        let (bx, bz) = self.world_xz(gx + hw, z0);
        let (cx, cz) = self.world_xz(gx + hw, z1);
        let (dx, dz) = self.world_xz(gx - hw, z1);
        let apron_col = [0.09, 0.10, 0.12];
        let ay = self.terrain.height_at(ax, az) + 0.08;
        let by = self.terrain.height_at(bx, bz) + 0.08;
        let cy = self.terrain.height_at(cx, cz) + 0.08;
        let dy = self.terrain.height_at(dx, dz) + 0.08;
        if outward_z > 0.0 {
            m.push_flat_quad_y((dx, dy, dz), (cx, cy, cz), (bx, by, bz), (ax, ay, az), apron_col, 0.0);
        } else {
            m.push_flat_quad_y((ax, ay, az), (bx, by, bz), (cx, cy, cz), (dx, dy, dz), apron_col, 0.0);
        }

        // Twin monumental gateway pillars
        for side in [-1.0_f32, 1.0_f32] {
            let px = gx + side * (half + 1.15);
            self.b(m, px, 2.4, gz, 2.2, 6.2, 2.2, wall_col, 0.0);
            self.b(m, px, 2.2, gz, 2.40, 1.15, 2.40, accent, 0.0);
            self.b(m, px, 5.65, gz, 2.68, 0.45, 2.68, accent, 0.0);
            self.b(m, px, 6.0, gz, 1.9, 0.35, 1.9, gold, 0.25);
            // Warm gatepost globe lamp
            self.b(m, px, 6.45, gz, 0.58, 0.58, 0.58, [1.0, 0.88, 0.58], 1.15);
            // Open wrought-iron gate leaf tucked slightly inward
            let gx_leaf = gx + side * (half - 1.5);
            self.b(m, gx_leaf, 1.35, gz - outward_z * 1.4, 0.16, 2.5, 2.8, iron, 0.0);
        }
        // Overhead grand signboard beam & deep dark contrast nameplate panel
        self.b(m, gx, 6.18, gz, opening + 4.8, 1.75, 1.38, accent, 0.0);
        let board_col = [0.12, 0.10, 0.10];
        let sign_z = gz + outward_z * 0.72;
        self.b(m, gx, 6.18, sign_z, opening + 2.8, 1.28, 0.14, board_col, 0.0);
        self.draw_gate_text(m, gx, 6.18, sign_z + outward_z * 0.11, outward_z, label, [0.96, 0.84, 0.42]);

        self.b(m, gx, 7.22, gz, opening + 5.2, 0.34, 1.68, gold, 0.2);
        self.b(m, gx, 7.82, gz, 5.4, 0.92, 1.26, accent, 0.0);
        self.b(m, gx, 8.44, gz, 2.8, 0.34, 1.36, gold, 0.3);

        // Security guard booth tucked next to right pillar
        let bx = gx + half + 4.3;
        let bz = gz - outward_z * 2.2;
        self.b(m, bx, 1.45, bz, 3.2, 3.0, 2.8, wall_col, 0.0);
        self.b(m, bx, 1.85, bz + outward_z * 1.45, 1.8, 1.0, 0.14, [0.12, 0.22, 0.32], -3.0);
        self.b(m, bx, 3.15, bz, 3.8, 0.36, 3.4, accent, 0.0);
    }

    /// Crisp 5x3 raised 3D stroke-block lettering on gate signboards (zero texture overhead).
    #[allow(clippy::too_many_arguments)]
    fn draw_gate_text(&self, m: &mut MeshBuilder, cx: f32, cy: f32, cz: f32, dir_z: f32, text: &str, col: [f32; 3]) {
        let chars: Vec<char> = text.chars().collect();
        let px = 0.21_f32;
        let py = 0.18_f32;
        let char_w = 3.0 * px + 0.38;
        let total_w = chars.len() as f32 * char_w - 0.38;
        let start = -total_w * 0.5 + 1.5 * px;
        for (i, ch) in chars.iter().enumerate() {
            let rows: [&str; 5] = match ch {
                'R' => ["111", "101", "110", "101", "101"],
                'V' => ["101", "101", "101", "101", "010"],
                'S' => ["111", "100", "111", "001", "111"],
                'D' => ["110", "101", "101", "101", "110"],
                'A' => ["010", "101", "111", "101", "101"],
                _ => ["000", "000", "000", "000", "000"],
            };
            let gx = start + i as f32 * char_w;
            for (r, line) in rows.iter().enumerate() {
                for (c, b) in line.bytes().enumerate() {
                    if b == b'1' {
                        let lx = cx + (gx + (c as f32 - 1.0) * px) * dir_z;
                        let ly = cy + (2.0 - r as f32) * py;
                        self.b(m, lx, ly, cz, px * 1.06, py * 1.06, 0.12, col, 0.55);
                    }
                }
            }
        }
    }

    /// Stepped marble plinth + tall tapered white flagpole + Indian National Tricolor.
    fn tricolor_flagpole(&self, m: &mut MeshBuilder, fx: f32, fz: f32) {
        self.b(m, fx, 0.28, fz, 4.2, 0.65, 4.2, [0.70, 0.68, 0.64], 0.0);
        self.b(m, fx, 0.68, fz, 2.8, 0.45, 2.8, [0.84, 0.82, 0.78], 0.0);
        self.cyl(m, fx, 0.85, fz, 0.22, 0.11, 15.2, 8, [0.90, 0.90, 0.88]);
        self.cyl(m, fx, 16.05, fz, 0.28, 0.28, 0.34, 8, [0.92, 0.68, 0.16]);
        // Fluttering Indian Tricolor waving prominently against the sky
        self.b(m, fx + 1.95, 15.20, fz, 3.6, 0.66, 0.12, [0.96, 0.42, 0.06], 0.22);
        self.b(m, fx + 1.95, 14.54, fz, 3.6, 0.66, 0.12, [0.94, 0.94, 0.94], 0.16);
        self.b(m, fx + 1.95, 14.54, fz + 0.07, 0.44, 0.44, 0.08, [0.05, 0.14, 0.54], 0.12);
        self.b(m, fx + 1.95, 13.88, fz, 3.6, 0.66, 0.12, [0.06, 0.44, 0.14], 0.22);
    }

    /// Basketball court with painted white lines, center circle, keys & twin hoops.
    fn basketball_court(&self, m: &mut MeshBuilder, cx: f32, cz: f32, w: f32, d: f32) {
        let court_y = 0.20;
        let line_y = 0.29;
        let white = [0.90, 0.90, 0.88];
        self.b(m, cx, court_y, cz, w, 0.28, d, [0.16, 0.34, 0.38], 0.0);
        // Border + center lines
        self.b(m, cx, line_y, cz - d * 0.48, w * 0.96, 0.14, 0.26, white, 0.0);
        self.b(m, cx, line_y, cz + d * 0.48, w * 0.96, 0.14, 0.26, white, 0.0);
        self.b(m, cx - w * 0.48, line_y, cz, 0.26, 0.14, d * 0.96, white, 0.0);
        self.b(m, cx + w * 0.48, line_y, cz, 0.26, 0.14, d * 0.96, white, 0.0);
        self.b(m, cx, line_y, cz, 0.24, 0.14, d * 0.96, white, 0.0);
        self.cyl(m, cx, line_y - 0.04, cz, 1.9, 1.9, 0.12, 14, [0.76, 0.32, 0.16]);
        // Twin painted keys & hoop stanchions
        for side in [-1.0_f32, 1.0_f32] {
            self.b(m, cx + side * (w * 0.37), line_y - 0.02, cz, w * 0.22, 0.14, 4.4, [0.76, 0.32, 0.16], 0.0);
            let hx = cx + side * (w * 0.49);
            self.cyl(m, hx + side * 0.5, 0.15, cz, 0.14, 0.12, 3.6, 6, [0.22, 0.24, 0.28]);
            self.b(m, hx, 3.45, cz, 0.16, 1.25, 1.9, white, 0.0);
            self.b(m, hx - side * 0.35, 3.12, cz, 0.55, 0.10, 0.55, [0.92, 0.34, 0.10], 0.0);
        }
    }

    /// Iconic yellow Indian school bus parked cleanly on campus grounds.
    fn school_bus(&self, m: &mut MeshBuilder, bx: f32, bz: f32, along_x: bool) {
        let bus_yellow = [0.94, 0.72, 0.08];
        let dark_stripe = [0.16, 0.18, 0.22];
        let glass = [0.12, 0.18, 0.26];
        let sx = if along_x { 9.2 } else { 2.55 };
        let sz = if along_x { 2.55 } else { 9.2 };
        // Body + black school stripe + window band + white roof
        self.b(m, bx, 1.75, bz, sx, 2.35, sz, bus_yellow, 0.0);
        self.b(m, bx, 1.32, bz, sx + 0.08, 0.24, sz + 0.08, dark_stripe, 0.0);
        self.b(m, bx, 2.15, bz, sx + 0.06, 0.78, sz + 0.06, glass, 0.0);
        self.b(m, bx, 2.98, bz, sx * 0.96, 0.24, sz * 0.96, [0.92, 0.92, 0.88], 0.0);
        // 4 wheels
        for lx in [-3.1_f32, 3.1_f32] {
            for lz in [-1.25_f32, 1.25_f32] {
                let wx = bx + if along_x { lx } else { lz };
                let wz = bz + if along_x { lz } else { lx };
                self.b(m, wx, 0.52, wz, if along_x { 1.05 } else { 0.42 }, 0.92, if along_x { 0.42 } else { 1.05 }, [0.08, 0.09, 0.10], 0.0);
            }
        }
    }
}

/// 1. R.V.S. Academy — Dimna Road, Siroman Nagar, Mango (22.84379, 86.23213)
/// Oriented to exact Overture satellite footprint (`yaw = -0.262 rad`, origin `3025, -4382`).
fn build_rvs_academy(m: &mut MeshBuilder, terrain: &Terrain) {
    let cf = CampusFrame::new(3025.0, -4382.0, -0.262, terrain);
    let cream = [0.76, 0.70, 0.60];
    let maroon = [0.42, 0.06, 0.09];
    let maroon_dark = [0.26, 0.04, 0.06];
    let white = [0.86, 0.84, 0.80];
    let gold = [0.86, 0.62, 0.14];
    let glass = [0.08, 0.16, 0.26];
    let lawn = [0.042, 0.19, 0.045];
    let plaza = [0.52, 0.48, 0.44];

    // Campus ground apron (front lawn + inner assembly plaza + big green rear sports ground)
    cf.b(m, 17.5, -0.32, -8.5, 88.0, 0.82, 104.0, plaza, 0.0);
    // Front emerald lawn framing the driveway to the central portico
    cf.b(m, -8.0, -0.20, 34.0, 29.0, 0.74, 15.0, lawn, 0.0);
    cf.b(m, 36.0, -0.20, 34.0, 32.0, 0.74, 15.0, lawn, 0.0);
    // Rear big green playground inside the L/U wings
    cf.b(m, 20.5, -0.18, -28.0, 38.0, 0.76, 52.0, lawn, 0.0);
    // Approach driveway strip leading cleanly from Dimna Road gate to portico
    cf.b(m, 12.0, -0.22, 34.0, 11.5, 0.72, 18.0, [0.16, 0.17, 0.19], 0.0);

    // Main Front Academic Wing (3 storeys, 78m wide × 16m deep, facing Dimna Approach Road +Z)
    cf.school_wing(m, 17.0, 17.5, 78.0, 16.0, 3, 4.15, true, cream, maroon, white, maroon_dark, glass);

    // Grand Central Portico & Clock/Emblem Crest Tower at x=+12, z=+26.8
    let roof_y = 0.85 + 3.0 * 4.15;
    cf.b(m, 12.0, 0.50, 28.5, 16.5, 1.3, 6.2, [0.60, 0.56, 0.52], 0.0);
    for px in [-6.8_f32, -2.6_f32, 2.6_f32, 6.8_f32] {
        cf.b(m, 12.0 + px, 5.2, 29.8, 0.92, 8.6, 0.92, white, 0.0);
        cf.b(m, 12.0 + px, 1.35, 29.8, 1.25, 0.75, 1.25, maroon, 0.0);
    }
    cf.b(m, 12.0, 9.55, 28.0, 17.2, 1.35, 7.6, maroon, 0.0);
    cf.b(m, 12.0, 9.55, 31.86, 14.8, 0.78, 0.18, gold, 0.35);
    cf.b(m, 12.0, 10.45, 28.0, 17.8, 0.42, 8.2, white, 0.0);
    // Double entrance doors
    cf.b(m, 12.0, 2.85, 25.62, 5.2, 4.0, 0.25, [0.22, 0.11, 0.08], 0.0);
    // Rooftop stepped clock/emblem tower above the central portico
    cf.b(m, 12.0, roof_y + 2.8, 22.8, 10.5, 5.6, 7.2, cream, 0.0);
    cf.b(m, 12.0, roof_y + 5.75, 22.8, 11.4, 0.65, 8.0, maroon, 0.0);
    cf.b(m, 12.0, roof_y + 7.25, 22.8, 6.6, 2.8, 5.2, maroon, 0.0);
    cf.cyl(m, 12.0, roof_y + 8.65, 22.8, 3.8, 0.4, 2.2, 8, maroon_dark);
    cf.b(m, 12.0, roof_y + 3.4, 26.48, 3.2, 3.2, 0.25, white, 0.3);
    cf.b(m, 12.0, roof_y + 3.4, 26.64, 2.2, 2.2, 0.14, gold, 0.55);

    // East Senior Wing (3 storeys, 68m long × 14m deep, forms exact L-shape along east edge)
    cf.school_wing(m, 49.0, -24.0, 68.0, 14.0, 3, 4.15, false, cream, maroon, white, maroon_dark, glass);
    // Corner stair-core tower joining front & east wings
    cf.b(m, 50.0, roof_y * 0.5 + 1.6, 15.5, 11.0, roof_y + 3.8, 11.0, maroon, 0.0);
    cf.b(m, 50.0, roof_y + 3.65, 15.5, 11.8, 0.45, 11.8, white, 0.0);
    cf.rooftop_tank(m, 49.0, roof_y + 0.2, -38.0, [0.16, 0.34, 0.58]);
    cf.rooftop_tank(m, 49.0, roof_y + 0.2, -14.0, [0.90, 0.90, 0.88]);

    // North-Center Library & Computer Lab Wing (2.5 storeys, 44m long × 14.5m deep)
    cf.school_wing(m, -10.5, -24.5, 46.0, 14.5, 2, 4.35, false, cream, maroon, white, maroon_dark, [0.12, 0.32, 0.46]);
    cf.rooftop_tank(m, -10.5, 0.85 + 8.7 + 0.2, -40.0, [0.16, 0.18, 0.20]);

    // Courtyard Assembly Stage (white canopy facing the green sports ground)
    cf.b(m, 19.5, 0.65, 5.2, 16.0, 1.35, 6.2, maroon, 0.0);
    cf.b(m, 19.5, 1.4, 5.2, 16.4, 0.24, 6.6, white, 0.0);
    for sx in [-7.2_f32, 7.2_f32] {
        for sz in [-2.5_f32, 2.5_f32] {
            cf.b(m, 19.5 + sx, 3.6, 5.2 + sz, 0.36, 4.4, 0.36, white, 0.0);
        }
    }
    cf.b(m, 19.5, 5.95, 5.2, 16.8, 0.48, 7.2, maroon, 0.0);

    // Basketball court inside RVS Academy's big playground
    cf.basketball_court(m, 19.5, -24.0, 25.0, 14.5);

    // Front Tricolor Flagpole directly on the grand axis in front of the portico
    cf.tricolor_flagpole(m, 23.5, 35.8);

    // 2 iconic yellow Indian school buses parked along the west front bay
    cf.b(m, -13.0, 3.6, 36.5, 17.5, 0.35, 6.5, maroon_dark, 0.0);
    cf.school_bus(m, -16.5, 36.5, false);
    cf.school_bus(m, -9.8, 36.5, false);

    // Perimeter compound wall (keeping east of Road W and north of Road SW clear!)
    cf.boundary_wall(m, -25.5, 42.6, 4.5, 42.6, cream, maroon, [0.12, 0.13, 0.15]);
    cf.boundary_wall(m, 19.5, 42.6, 60.5, 42.6, cream, maroon, [0.12, 0.13, 0.15]);
    cf.boundary_wall(m, -25.5, -59.5, -25.5, 42.6, cream, maroon, [0.12, 0.13, 0.15]);
    cf.boundary_wall(m, 60.5, -59.5, 60.5, 42.6, cream, maroon, [0.12, 0.13, 0.15]);
    cf.boundary_wall(m, -25.5, -59.5, 60.5, -59.5, cream, maroon, [0.12, 0.13, 0.15]);

    // Grand Dimna Road Entrance Gate Arch (centered on x=+12, z=+42.6 facing +Z)
    cf.entrance_gate(m, 12.0, 42.6, 11.2, cream, maroon, gold, 1.0, "RVS");

    // Flanking avenue trees framing the facade & playground without blocking the central vista
    for (tx, tz, sc) in [
        (-22.0, 38.0, 1.45),
        (-1.0, 38.5, 1.25),
        (25.0, 38.5, 1.28),
        (46.0, 37.5, 1.55),
        (55.0, 36.0, 1.40),
        (36.0, -49.0, 1.55),
        (4.0, -52.0, 1.48),
        (19.0, -54.0, 1.38),
        (34.0, -6.0, 1.22),
    ] {
        cf.tree(m, tx, tz, sc);
    }
}

/// 2. D.A.V. Public School — Road No. 4, Contractors Area, Bistupur (22.79721, 86.17662)
/// Oriented to exact Overture satellite quadrangle (`yaw = +0.165 rad`, origin `-2680, 825`).
/// Features the real OSM-tagged `Admin block` (Old Heritage Bldg) with terracotta tiled roof,
/// West Heritage L-Wing, South Senior Wing with solar array, East Auditorium Wing,
/// central quadrangle with Vedic prayer canopy, Tricolor flagpole, basketball court, and Road No. 4 gate.
fn build_dav_bistupur(m: &mut MeshBuilder, terrain: &Terrain) {
    let cf = CampusFrame::new(-2680.0, 825.0, 0.165, terrain);
    let sandstone = [0.76, 0.67, 0.52];
    let saffron = [0.78, 0.23, 0.04];
    let rust_roof = [0.48, 0.14, 0.07];
    let white = [0.85, 0.83, 0.79];
    let navy = [0.10, 0.18, 0.30];
    let gold = [0.88, 0.64, 0.14];
    let glass = [0.08, 0.16, 0.26];
    let lawn = [0.044, 0.195, 0.046];
    let paving = [0.55, 0.50, 0.44];

    // Full campus courtyard apron matching real quadrangle bounds
    cf.b(m, 9.0, -0.32, -11.5, 142.0, 0.82, 112.0, paving, 0.0);
    // Sunlit green lawns framing the central assembly court & heritage admin building
    cf.b(m, 16.0, -0.20, -10.0, 56.0, 0.74, 62.0, lawn, 0.0);
    cf.b(m, -20.0, -0.20, -39.0, 32.0, 0.74, 34.0, lawn, 0.0);
    // North entry driveway leading straight from Road No. 4 Gate to the quadrangle & Admin Block
    cf.b(m, -1.0, -0.22, -45.0, 12.5, 0.72, 46.0, [0.16, 0.17, 0.19], 0.0);

    // A. Old Heritage / Admin Block (exact OSM `Admin block` coords: local -19, +1)
    cf.school_wing(m, -19.0, 1.0, 30.0, 16.0, 2, 4.15, false, sandstone, saffron, white, rust_roof, glass);
    // Heritage sloped terracotta-tiled roof over Admin Block
    let ah = 0.85 + 2.0 * 4.15;
    cf.b(m, -19.0, ah + 1.05, 1.0, 16.8, 1.5, 30.8, rust_roof, 0.0);
    cf.b(m, -19.0, ah + 2.15, 1.0, 10.6, 1.4, 29.0, rust_roof, 0.0);
    cf.b(m, -19.0, ah + 3.10, 1.0, 4.6, 1.1, 26.5, rust_roof, 0.0);
    // Colonnaded white heritage veranda facing east into the central quadrangle (+X)
    cf.b(m, -9.2, 0.50, 1.0, 4.8, 1.3, 22.0, [0.62, 0.56, 0.48], 0.0);
    for pz in [-8.8_f32, -4.4_f32, 0.0_f32, 4.4_f32, 8.8_f32] {
        cf.b(m, -7.2, 3.3, 1.0 + pz, 0.65, 4.6, 0.65, white, 0.0);
    }
    cf.b(m, -9.2, 5.75, 1.0, 5.0, 0.62, 22.8, saffron, 0.0);
    cf.b(m, -9.2, 6.22, 1.0, 5.2, 0.24, 23.0, white, 0.0);
    // Ornate Heritage Emblem Cupola
    cf.b(m, -19.0, ah + 4.35, 1.0, 5.6, 2.2, 5.6, sandstone, 0.0);
    cf.cyl(m, -19.0, ah + 5.45, 1.0, 3.2, 0.35, 2.4, 8, rust_roof);

    // B. West Heritage L-Wing (exact real west edge of quadrangle)
    cf.school_wing(m, -50.5, 2.0, 74.0, 14.0, 2, 4.3, false, sandstone, saffron, white, navy, glass);
    cf.school_wing(m, -33.0, 36.5, 36.0, 13.0, 2, 4.3, true, sandstone, saffron, white, navy, glass);
    cf.rooftop_tank(m, -50.5, 0.85 + 8.6 + 0.2, -24.0, [0.90, 0.90, 0.88]);

    // C. South Senior Wing (3 storeys, 64m wide closing south side of quadrangle)
    cf.school_wing(m, 16.5, 37.0, 64.0, 13.5, 3, 4.15, true, sandstone, saffron, white, rust_roof, glass);
    let sh = 0.85 + 3.0 * 4.15;
    // Central gabled pediment & flagpole crest on South Wing
    cf.b(m, 16.5, sh + 1.85, 32.0, 13.5, 3.2, 4.8, sandstone, 0.0);
    cf.b(m, 16.5, sh + 3.55, 32.0, 14.4, 0.52, 5.2, saffron, 0.0);
    cf.b(m, 16.5, sh + 2.0, 29.52, 9.6, 1.0, 0.16, gold, 0.45);
    // Rooftop solar panel array on South Senior Wing
    for sx in [-12.0_f32, -5.0_f32, 34.0_f32, 41.0_f32] {
        cf.b(m, sx, sh + 1.25, 37.0, 5.2, 0.18, 4.2, [0.08, 0.16, 0.34], 0.0);
        cf.b(m, sx, sh + 0.65, 37.0, 4.6, 1.05, 0.35, [0.38, 0.40, 0.44], 0.0);
    }
    cf.rooftop_tank(m, 34.0, sh + 0.2, 40.5, [0.14, 0.34, 0.56]);

    // D. East Auditorium & Academic Block (3 storeys, 70m long closing east side)
    cf.school_wing(m, 62.5, 1.5, 70.0, 16.0, 3, 4.15, false, sandstone, saffron, white, navy, glass);
    // Double-height auditorium canopy facing the central quadrangle (-X)
    cf.b(m, 52.8, 6.2, -1.0, 4.6, 0.72, 16.5, saffron, 0.0);
    for pz in [-7.2_f32, 0.0_f32, 7.2_f32] {
        cf.b(m, 51.0, 3.0, -1.0 + pz, 0.62, 6.2, 0.62, white, 0.0);
    }
    cf.rooftop_tank(m, 62.5, sh + 0.2, 24.0, [0.90, 0.90, 0.88]);

    // E. North-East Annex (shifted east of entrance gate so Road No. 4 sightline stays wide open!)
    cf.school_wing(m, 36.0, -49.0, 26.0, 13.5, 2, 4.1, true, sandstone, saffron, white, rust_roof, glass);

    // Central Assembly Quadrangle: Prayer/Havan Stage, Tricolor Flagpole & Basketball Court
    cf.b(m, 16.5, 0.68, 17.5, 17.0, 1.35, 6.8, saffron, 0.0);
    cf.b(m, 16.5, 1.44, 17.5, 17.6, 0.24, 7.2, white, 0.0);
    for sx in [-7.5_f32, 7.5_f32] {
        for sz in [-2.8_f32, 2.8_f32] {
            cf.b(m, 16.5 + sx, 3.65, 17.5 + sz, 0.36, 4.4, 0.36, white, 0.0);
        }
    }
    cf.b(m, 16.5, 6.0, 17.5, 18.0, 0.45, 7.8, saffron, 0.0);
    cf.b(m, 16.5, 6.32, 17.5, 18.3, 0.20, 8.1, white, 0.0);

    cf.tricolor_flagpole(m, 16.5, 1.0);
    cf.basketball_court(m, 19.5, -21.0, 25.5, 14.5);

    // 2 yellow DAV school buses parked cleanly inside the north-west service bay
    cf.school_bus(m, -31.5, -48.0, true);
    cf.school_bus(m, -31.5, -53.2, true);

    // Perimeter boundary wall around entire DAV Bistupur compound
    cf.boundary_wall(m, -61.5, -66.5, -9.0, -66.5, sandstone, saffron, [0.12, 0.13, 0.15]);
    cf.boundary_wall(m, 7.0, -66.5, 79.0, -66.5, sandstone, saffron, [0.12, 0.13, 0.15]);
    cf.boundary_wall(m, -61.5, -66.5, -61.5, 44.0, sandstone, saffron, [0.12, 0.13, 0.15]);
    cf.boundary_wall(m, 79.0, -66.5, 79.0, 44.0, sandstone, saffron, [0.12, 0.13, 0.15]);
    cf.boundary_wall(m, -61.5, 44.0, 79.0, 44.0, sandstone, saffron, [0.12, 0.13, 0.15]);

    // Grand Road No. 4 Entrance Gate Arch (centered on x=-1.0, z=-66.5 facing -Z)
    cf.entrance_gate(m, -1.0, -66.5, 12.8, sandstone, saffron, gold, -1.0, "DAV");

    // Lush neem & Ashoka trees framing the quadrangle without blocking the gate vista
    for (tx, tz, sc) in [
        (-42.0, -61.0, 1.48),
        (-22.0, -61.0, 1.32),
        (16.0, -61.0, 1.42),
        (56.0, -60.0, 1.55),
        (72.0, -56.0, 1.38),
        (-36.0, 20.0, 1.35),
        (-24.0, 25.0, 1.25),
        (43.0, 20.0, 1.30),
        (44.0, -24.0, 1.28),
        (-2.0, -28.0, 1.20),
    ] {
        cf.tree(m, tx, tz, sc);
    }
}

/// 3. D.A.V. Public School — Patel Nagar / Agrico (22.80722, 86.21726)
fn build_dav_patel_nagar(m: &mut MeshBuilder, terrain: &Terrain) {
    let cf = CampusFrame::new(1492.0, -295.0, 0.29, terrain);
    let sandstone = [0.76, 0.67, 0.52];
    let saffron = [0.78, 0.23, 0.04];
    let white = [0.85, 0.83, 0.79];
    let rust = [0.48, 0.14, 0.07];
    let gold = [0.88, 0.64, 0.14];
    let glass = [0.08, 0.16, 0.26];
    let lawn = [0.044, 0.195, 0.046];

    cf.b(m, 0.0, -0.32, 0.0, 68.0, 0.82, 62.0, [0.54, 0.50, 0.44], 0.0);
    cf.b(m, 0.0, -0.20, -4.0, 42.0, 0.74, 34.0, lawn, 0.0);

    // L-shaped 3-storey DAV academic wings
    cf.school_wing(m, 0.0, 14.0, 52.0, 13.0, 3, 4.0, true, sandstone, saffron, white, rust, glass);
    cf.school_wing(m, -20.0, -8.0, 32.0, 12.0, 2, 4.1, false, sandstone, saffron, white, rust, glass);
    cf.rooftop_tank(m, 16.0, 0.85 + 12.2, 14.0, [0.16, 0.34, 0.58]);

    cf.tricolor_flagpole(m, 6.0, -2.0);
    cf.basketball_court(m, 10.0, -16.0, 20.0, 12.0);
    cf.school_bus(m, -10.0, -21.0, true);

    cf.boundary_wall(m, -33.0, -30.0, -6.5, -30.0, sandstone, saffron, [0.12, 0.13, 0.15]);
    cf.boundary_wall(m, 6.5, -30.0, 33.0, -30.0, sandstone, saffron, [0.12, 0.13, 0.15]);
    cf.boundary_wall(m, -33.0, -30.0, -33.0, 30.0, sandstone, saffron, [0.12, 0.13, 0.15]);
    cf.boundary_wall(m, 33.0, -30.0, 33.0, 30.0, sandstone, saffron, [0.12, 0.13, 0.15]);
    cf.boundary_wall(m, -33.0, 30.0, 33.0, 30.0, sandstone, saffron, [0.12, 0.13, 0.15]);
    cf.entrance_gate(m, 0.0, -30.0, 10.0, sandstone, saffron, gold, -1.0, "DAV");

    for (tx, tz, sc) in [(-28.0, -24.0, 1.35), (27.0, -23.0, 1.40), (26.0, 2.0, 1.28)] {
        cf.tree(m, tx, tz, sc);
    }
}
