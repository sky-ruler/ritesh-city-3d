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

use crate::collision::{Circle, Colliders, Obb};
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

/// Focus-mode landmark builder: builds the photo-matched D.A.V. Public School, Bistupur
/// campus AND returns solid OBB + Circle colliders for every wing, heritage rotunda,
/// compound wall segment, gate pillar, guard cabin, yellow school bus, flagpole, and tree trunk
/// (leaving the 13.0m Road No. 4 gate wide open and physically drivable!).
pub fn build_focus_landmarks(terrain: &Terrain) -> (MeshBuilder, Colliders) {
    build_focus_landmarks_for_zone(0, terrain)
}

pub fn build_focus_landmarks_for_zone(zone_id: i32, terrain: &Terrain) -> (MeshBuilder, Colliders) {
    let mut m = MeshBuilder::new();
    let mut col = Colliders::new();
    if zone_id == 1 {
        build_rvs_academy_solid(&mut m, &mut col, terrain);
    } else {
        build_dav_bistupur_solid(&mut m, &mut col, terrain);
    }
    (m, col)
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
// REAL-LIFE PHOTO-ACCURATE SCHOOL CAMPUS MODELS (RVS ACADEMY & DAV BISTUPUR)
// Reference ground-truth photos inspected from rvsacademy.com, davbistupur.org
// & Justdial, anchored onto exact Overture Maps satellite footprints & DEM.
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
    fn b_rot(
        &self,
        m: &mut MeshBuilder,
        lx: f32,
        ly: f32,
        lz: f32,
        sx: f32,
        sy: f32,
        sz: f32,
        local_yaw: f32,
        col: [f32; 3],
        emit: f32,
    ) {
        m.add_box_yaw(self.pt(lx, ly, lz), Vec3::new(sx, sy, sz), self.yaw + local_yaw, col, emit);
    }

    #[inline]
    fn cyl(&self, m: &mut MeshBuilder, lx: f32, ly: f32, lz: f32, rb: f32, rt: f32, h: f32, segs: u32, col: [f32; 3]) {
        m.add_cylinder(self.pt(lx, ly, lz), rb, rt, h, segs, col, 0.0);
    }

    #[inline]
    fn obb(&self, col: &mut Colliders, lx: f32, lz: f32, sx: f32, sz: f32) {
        let (wx, wz) = self.world_xz(lx, lz);
        col.obbs.push(Obb::from_yaw(wx, wz, self.yaw, sx * 0.5, sz * 0.5));
    }

    #[inline]
    fn obb_rot(&self, col: &mut Colliders, lx: f32, lz: f32, sx: f32, sz: f32, local_yaw: f32) {
        let (wx, wz) = self.world_xz(lx, lz);
        col.obbs.push(Obb::from_yaw(wx, wz, self.yaw + local_yaw, sx * 0.5, sz * 0.5));
    }

    #[inline]
    fn circle(&self, col: &mut Colliders, lx: f32, lz: f32, r: f32) {
        let (wx, wz) = self.world_xz(lx, lz);
        col.circles.push(Circle { cx: wx, cz: wz, r });
    }

    /// Organic branching tropical campus tree (Neem, Banyan, Rain Tree — zero flat cones!).
    fn organic_tree(&self, m: &mut MeshBuilder, lx: f32, lz: f32, scale: f32, seed: u32) {
        let (wx, wz) = self.world_xz(lx, lz);
        let ty = self.base_y.max(self.terrain.height_at(wx, wz) - 0.15);
        let bark = [0.22, 0.14, 0.09];
        // Slightly flared dark trunk + 2 fork branches
        m.add_cylinder(Vec3::new(wx, ty - 0.3, wz), 0.42 * scale, 0.24 * scale, 3.6 * scale, 7, bark, 0.0);
        m.add_box_yaw(
            Vec3::new(wx + 0.35 * scale, ty + 3.2 * scale, wz + 0.18 * scale),
            Vec3::new(0.22 * scale, 1.8 * scale, 0.22 * scale),
            0.35,
            bark,
            0.0,
        );
        // Clustered irregular overlapping rounded foliage domes in varied monsoon greens
        let greens: [[f32; 3]; 4] = [
            [0.055, 0.19, 0.050],
            [0.078, 0.24, 0.062],
            [0.042, 0.15, 0.045],
            [0.095, 0.28, 0.068],
        ];
        let offsets: [(f32, f32, f32, f32); 6] = [
            (0.0, 4.9, 0.0, 2.35),
            (1.4, 4.4, 0.7, 1.85),
            (-1.3, 4.5, 0.8, 1.80),
            (0.9, 4.3, -1.2, 1.75),
            (-1.1, 4.6, -1.0, 1.70),
            (0.2, 5.9, -0.1, 1.60),
        ];
        for (i, &(ox, oy, oz, r)) in offsets.iter().enumerate() {
            let a = (seed as f32 * 1.1) + i as f32 * 0.4;
            let (sa, ca) = a.sin_cos();
            let px = wx + (ox * ca - oz * sa) * scale;
            let pz = wz + (ox * sa + oz * ca) * scale;
            let col = greens[(i + seed as usize) % greens.len()];
            // Flattened faceted sphere approximation (lower cone + wide body + dome cap)
            m.add_cylinder(Vec3::new(px, ty + (oy - r * 0.55) * scale, pz), r * 0.55 * scale, r * 0.96 * scale, r * 0.52 * scale, 7, col, 0.0);
            m.add_cylinder(Vec3::new(px, ty + (oy - r * 0.03) * scale, pz), r * 0.96 * scale, r * 0.58 * scale, r * 0.56 * scale, 7, col, 0.0);
            m.add_cylinder(Vec3::new(px, ty + (oy + r * 0.53) * scale, pz), r * 0.58 * scale, r * 0.14 * scale, r * 0.30 * scale, 7, col, 0.0);
        }
    }

    /// Trimmed rounded ornamental shrub / planter box.
    fn potted_shrub(&self, m: &mut MeshBuilder, lx: f32, ly: f32, lz: f32, r: f32) {
        self.cyl(m, lx, ly, lz, r * 0.55, r * 0.72, 0.55, 7, [0.48, 0.21, 0.12]);
        self.cyl(m, lx, ly + 0.50, lz, r * 0.60, r * 0.95, r * 0.65, 7, [0.06, 0.23, 0.05]);
        self.cyl(m, lx, ly + 0.50 + r * 0.65, lz, r * 0.95, r * 0.22, r * 0.55, 7, [0.09, 0.29, 0.07]);
    }

    /// Full 3D corridor-veranda school wing (R.V.S. Academy signature architecture!):
    ///   - Recessed warm butter-cream inner classroom wall + dark doors/windows
    ///   - Solid projecting horizontal sky-blue parapet slab per storey (true 3D shaded walkway!)
    ///   - Continuous vertical steel safety grille bars (`emit = -4.0`) enclosing each open corridor
    ///   - Square vertical structural columns dividing every classroom bay
    ///   - Tall top roofline parapet ready for giant 3D `RAN VIJAY SINGH ACADEMY` lettering!
    #[allow(clippy::too_many_arguments)]
    fn rvs_corridor_wing(
        &self,
        m: &mut MeshBuilder,
        cx: f32,
        cz: f32,
        len: f32,
        depth: f32,
        floors: u32,
        floor_h: f32,
        along_x: bool,
        slab_col: [f32; 3],
        slab_dark: [f32; 3],
        inner_wall: [f32; 3],
        grille_col: [f32; 3],
        rail_gold: [f32; 3],
        open_neg: bool,
        open_pos: bool,
        top_fascia_h: f32,
    ) {
        let h_body = floors as f32 * floor_h;
        let plinth_h = 0.72;
        let skirt = 1.6;
        let sx = if along_x { len } else { depth };
        let sz = if along_x { depth } else { len };
        let inset = 1.95; // deep real 3D shaded open corridor walkway!

        // Buried stone plinth foundation
        self.b(m, cx, (plinth_h - skirt) * 0.5, cz, sx + 0.5, plinth_h + skirt, sz + 0.5, [0.36, 0.35, 0.33], 0.0);
        // Solid inner classroom core recessed behind corridor walkways on open sides
        let core_w = (depth - (if open_neg { inset } else { 0.0 }) - (if open_pos { inset } else { 0.0 })).max(4.0);
        let core_shift = (if open_neg { inset * 0.5 } else { 0.0 }) - (if open_pos { inset * 0.5 } else { 0.0 });
        let (ccx, ccz, csx, csz) = if along_x {
            (cx, cz + core_shift, len - 0.6, core_w)
        } else {
            (cx + core_shift, cz, core_w, len - 0.6)
        };
        self.b(m, ccx, plinth_h + h_body * 0.5, ccz, csx, h_body, csz, inner_wall, 0.0);

        // Dark classroom doors & warm dusk windows on recessed core wall
        let bays = ((len / 5.4).round() as i32).max(3);
        let bay_step = (len - 2.0) / bays as f32;
        let door_col = [0.22, 0.13, 0.08];
        let win_glass = [0.07, 0.14, 0.22];

        for f in 0..floors {
            let fy = plinth_h + f as f32 * floor_h;
            // Full-depth overhanging concrete/blue floor slab (forms real shaded corridor ceiling!)
            self.b(m, cx, fy + floor_h - 0.20, cz, sx + 0.35, 0.42, sz + 0.35, slab_col, 0.0);
            // Dark recessed soffit shadow lip under corridor slab
            self.b(m, cx, fy + floor_h - 0.46, cz, sx + 0.05, 0.12, sz + 0.05, slab_dark, 0.0);

            for (side, is_open) in [(-1.0_f32, open_neg), (1.0_f32, open_pos)] {
                if !is_open {
                    // Solid rear elevation with crisp mullioned glass windows
                    if along_x {
                        let fz = cz + side * (depth * 0.5 + 0.06);
                        for bi in 0..bays {
                            let off = -len * 0.5 + 1.0 + (bi as f32 + 0.5) * bay_step;
                            let lit = if (f + bi as u32) % 3 == 0 { -3.0 } else { 0.0 };
                            self.b(m, cx + off, fy + floor_h * 0.52, fz, bay_step * 0.58, floor_h * 0.44, 0.14, win_glass, lit);
                            self.b(m, cx + off, fy + floor_h * 0.78, fz + side * 0.22, bay_step * 0.68, 0.16, 0.52, slab_col, 0.0);
                        }
                    } else {
                        let fx = cx + side * (depth * 0.5 + 0.06);
                        for bi in 0..bays {
                            let off = -len * 0.5 + 1.0 + (bi as f32 + 0.5) * bay_step;
                            let lit = if (f + bi as u32) % 3 == 0 { -3.0 } else { 0.0 };
                            self.b(m, fx, fy + floor_h * 0.52, cz + off, 0.14, floor_h * 0.44, bay_step * 0.58, win_glass, lit);
                            self.b(m, fx + side * 0.22, fy + floor_h * 0.78, cz + off, 0.52, 0.16, bay_step * 0.68, slab_col, 0.0);
                        }
                    }
                    continue;
                }

                // Open shaded corridor side: solid sky-blue parapet (lower 1.15m) + full-height vertical steel grille (`emit = -4.0`) + gold handrail!
                let para_h = 1.18;
                let gr_h = (floor_h - para_h - 0.42).max(1.2);
                let gr_y = fy + para_h + gr_h * 0.5;
                if along_x {
                    let edge_z = cz + side * (depth * 0.5 - 0.14);
                    let wall_z = cz + side * (depth * 0.5 - inset - 0.06);
                    // Lower sky-blue corridor parapet wall
                    if f > 0 {
                        self.b(m, cx, fy + para_h * 0.5, edge_z, len, para_h, 0.30, slab_col, 0.0);
                        self.b(m, cx, fy + para_h + 0.07, edge_z, len + 0.08, 0.14, 0.38, rail_gold, 0.0);
                        // Continuous vertical steel safety grille enclosing open walkway!
                        self.b(m, cx, gr_y, edge_z - side * 0.05, len - 0.4, gr_h, 0.08, grille_col, -4.0);
                        // Mid gold horizontal safety rail across grille
                        self.b(m, cx, fy + para_h + gr_h * 0.48, edge_z + side * 0.02, len - 0.2, 0.09, 0.12, rail_gold, 0.0);
                    } else {
                        // Ground-floor open shaded veranda with low protective railing bar
                        self.b(m, cx, fy + 0.55, edge_z, len, 0.95, 0.26, slab_col, 0.0);
                    }
                    // Recessed classroom doors & windows inside corridor
                    for bi in 0..bays {
                        let off = -len * 0.5 + 1.0 + (bi as f32 + 0.5) * bay_step;
                        let lit = if (f + bi as u32) % 3 == 0 { -3.0 } else { 0.0 };
                        self.b(m, cx + off - 1.2, fy + 1.2, wall_z, 1.15, 2.35, 0.14, door_col, 0.0);
                        self.b(m, cx + off + 0.9, fy + 1.75, wall_z, 1.85, 1.35, 0.14, win_glass, lit);
                    }
                } else {
                    let edge_x = cx + side * (depth * 0.5 - 0.14);
                    let wall_x = cx + side * (depth * 0.5 - inset - 0.06);
                    if f > 0 {
                        self.b(m, edge_x, fy + para_h * 0.5, cz, 0.30, para_h, len, slab_col, 0.0);
                        self.b(m, edge_x, fy + para_h + 0.07, cz, 0.38, 0.14, len + 0.08, rail_gold, 0.0);
                        self.b(m, edge_x - side * 0.05, gr_y, cz, 0.08, gr_h, len - 0.4, grille_col, -4.0);
                        self.b(m, edge_x + side * 0.02, fy + para_h + gr_h * 0.48, cz, 0.12, 0.09, len - 0.2, rail_gold, 0.0);
                    } else {
                        self.b(m, edge_x, fy + 0.55, cz, 0.26, 0.95, len, slab_col, 0.0);
                    }
                    for bi in 0..bays {
                        let off = -len * 0.5 + 1.0 + (bi as f32 + 0.5) * bay_step;
                        let lit = if (f + bi as u32) % 3 == 0 { -3.0 } else { 0.0 };
                        self.b(m, wall_x, fy + 1.2, cz + off - 1.2, 0.14, 2.35, 1.15, door_col, 0.0);
                        self.b(m, wall_x, fy + 1.75, cz + off + 0.9, 0.14, 1.35, 1.85, win_glass, lit);
                    }
                }
            }
        }

        // Full-height vertical structural columns dividing every corridor bay
        for bi in 0..=bays {
            let off = -len * 0.5 + 1.0 + bi as f32 * bay_step;
            for (side, is_open) in [(-1.0_f32, open_neg), (1.0_f32, open_pos)] {
                let col_c = if bi == 0 || bi == bays { slab_dark } else { slab_col };
                if along_x {
                    let edge_z = cz + side * (depth * 0.5 - (if is_open { 0.14 } else { -0.06 }));
                    self.b(m, cx + off, plinth_h + h_body * 0.5, edge_z, 0.46, h_body, 0.48, col_c, 0.0);
                } else {
                    let edge_x = cx + side * (depth * 0.5 - (if is_open { 0.14 } else { -0.06 }));
                    self.b(m, edge_x, plinth_h + h_body * 0.5, cz + off, 0.48, h_body, 0.46, col_c, 0.0);
                }
            }
        }

        // Rooftop deck + tall signature parapet fascia (hosts giant 3D lettering!)
        let roof_y = plinth_h + h_body;
        self.b(m, cx, roof_y + 0.12, cz, sx + 0.1, 0.24, sz + 0.1, [0.46, 0.45, 0.43], 0.0);
        let ph = top_fascia_h;
        let pt = 0.52;
        self.b(m, cx, roof_y + ph * 0.5, cz - sz * 0.5 + pt * 0.5, sx + 0.22, ph, pt, slab_col, 0.0);
        self.b(m, cx, roof_y + ph * 0.5, cz + sz * 0.5 - pt * 0.5, sx + 0.22, ph, pt, slab_col, 0.0);
        self.b(m, cx - sx * 0.5 + pt * 0.5, roof_y + ph * 0.5, cz, pt, ph, sz + 0.22, slab_col, 0.0);
        self.b(m, cx + sx * 0.5 - pt * 0.5, roof_y + ph * 0.5, cz, pt, ph, sz + 0.22, slab_col, 0.0);
        // Subtle crisp coping cap
        self.b(m, cx, roof_y + ph + 0.12, cz - sz * 0.5 + pt * 0.5, sx + 0.36, 0.24, pt + 0.24, slab_dark, 0.0);
        self.b(m, cx, roof_y + ph + 0.12, cz + sz * 0.5 - pt * 0.5, sx + 0.36, 0.24, pt + 0.24, slab_dark, 0.0);
    }

    /// Elevated Indian rooftop Sintex water tank on 4 concrete columns.
    fn rooftop_tank(&self, m: &mut MeshBuilder, lx: f32, roof_y: f32, lz: f32, tank_col: [f32; 3]) {
        for dx in [-1.1_f32, 1.1_f32] {
            for dz in [-1.1_f32, 1.1_f32] {
                self.b(m, lx + dx, roof_y + 1.1, lz + dz, 0.26, 2.2, 0.26, [0.54, 0.53, 0.51], 0.0);
            }
        }
        self.b(m, lx, roof_y + 2.25, lz, 2.85, 0.24, 2.85, [0.42, 0.41, 0.39], 0.0);
        self.cyl(m, lx, roof_y + 2.37, lz, 1.25, 1.25, 2.1, 12, tank_col);
        self.cyl(m, lx, roof_y + 4.47, lz, 1.30, 0.22, 0.42, 12, tank_col);
    }

    /// Compound boundary wall with rhythmic pilasters and real individual vertical wrought-iron bars!
    /// Supports arbitrary wall angles (e.g. DAV Bistupur's angled East wall along real OSM street).
    #[allow(clippy::too_many_arguments)]
    fn iron_boundary_wall(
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
        self.iron_boundary_wall_solid(m, None, x0, z0, x1, z1, wall, pillar, iron);
    }

    #[allow(clippy::too_many_arguments)]
    fn iron_boundary_wall_solid(
        &self,
        m: &mut MeshBuilder,
        mut col: Option<&mut Colliders>,
        x0: f32,
        z0: f32,
        x1: f32,
        z1: f32,
        wall: [f32; 3],
        pillar: [f32; 3],
        iron: [f32; 3],
    ) {
        let dx = x1 - x0;
        let dz = z1 - z0;
        let len = dx.hypot(dz);
        if len < 1.0 {
            return;
        }
        // In add_box_yaw, local +X rotates by (cy, -sy), so local_yaw = atan2(-dz, dx) aligns +X with (dx, dz)!
        let local_yaw = (-dz).atan2(dx);
        let mx = (x0 + x1) * 0.5;
        let mz = (z0 + z1) * 0.5;
        // Solid lower masonry wall + coping ledge (sunk into ground for zero floating!)
        self.b_rot(m, mx, 0.35, mz, len, 2.1, 0.44, local_yaw, wall, 0.0);
        self.b_rot(m, mx, 1.46, mz, len + 0.16, 0.16, 0.58, local_yaw, pillar, 0.0);
        // Horizontal iron top & bottom fence rails
        self.b_rot(m, mx, 2.38, mz, len, 0.09, 0.10, local_yaw, iron, 0.0);
        self.b_rot(m, mx, 1.66, mz, len, 0.08, 0.10, local_yaw, iron, 0.0);
        // Procedural fine vertical iron picket grille between wall coping and top rail
        self.b_rot(m, mx, 2.00, mz, len, 0.85, 0.06, local_yaw, [0.22, 0.24, 0.27], -4.0);

        if let Some(c) = col.as_deref_mut() {
            self.obb_rot(c, mx, mz, len + 0.3, 0.65, local_yaw);
        }

        let posts = (len / 7.2).ceil() as i32;
        for i in 0..=posts {
            let t = i as f32 / posts.max(1) as f32;
            let px = x0 + dx * t;
            let pz = z0 + dz * t;
            self.b_rot(m, px, 0.92, pz, 0.72, 3.1, 0.72, local_yaw, pillar, 0.0);
            self.b_rot(m, px, 2.55, pz, 0.92, 0.22, 0.92, local_yaw, [0.84, 0.82, 0.79], 0.0);
        }
    }

    /// Grand school entrance gate facing +/-Z with flush terrain-conforming asphalt apron,
    /// monumental masonry pillars, dark recessed nameplate, crisp raised 3D lettering,
    /// wrought-iron open double gates, security guard cabin & red-white boom barrier.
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
        // Dark charcoal asphalt approach apron seated flush onto real flat/sloping terrain
        let hw = (opening + 4.4) * 0.5;
        let z0 = gz - outward_z * 1.6;
        let z1 = gz + outward_z * 8.6;
        let (ax, az) = self.world_xz(gx - hw, z0);
        let (bx, bz) = self.world_xz(gx + hw, z0);
        let (cx, cz) = self.world_xz(gx + hw, z1);
        let (dx, dz) = self.world_xz(gx - hw, z1);
        let apron_col = [0.088, 0.092, 0.100];
        let ay = self.terrain.height_at(ax, az) + 0.068;
        let by = self.terrain.height_at(bx, bz) + 0.068;
        let cy = self.terrain.height_at(cx, cz) + 0.068;
        let dy = self.terrain.height_at(dx, dz) + 0.068;
        if outward_z > 0.0 {
            m.push_flat_quad_y((dx, dy, dz), (cx, cy, cz), (bx, by, bz), (ax, ay, az), apron_col, -2.0);
        } else {
            m.push_flat_quad_y((ax, ay, az), (bx, by, bz), (cx, cy, cz), (dx, dy, dz), apron_col, -2.0);
        }

        // Twin monumental gateway pillars
        for side in [-1.0_f32, 1.0_f32] {
            let px = gx + side * (half + 1.15);
            self.b(m, px, 2.3, gz, 2.25, 6.2, 2.25, wall_col, 0.0);
            self.b(m, px, 2.1, gz, 2.42, 1.10, 2.42, accent, 0.0);
            self.b(m, px, 5.55, gz, 2.70, 0.44, 2.70, accent, 0.0);
            self.b(m, px, 5.90, gz, 1.92, 0.34, 1.92, gold, 0.15);
            self.b(m, px, 6.38, gz, 0.56, 0.56, 0.56, [1.0, 0.90, 0.62], 1.1);
            // Open wrought-iron gate leaf tucked slightly inward
            let gx_leaf = gx + side * (half - 1.5);
            self.b(m, gx_leaf, 1.35, gz - outward_z * 1.4, 0.14, 2.5, 2.9, iron, 0.0);
        }
        // Overhead grand signboard beam & dark contrast fascia
        self.b(m, gx, 6.18, gz, opening + 4.8, 1.75, 1.38, accent, 0.0);
        let sign_z = gz + outward_z * 0.72;
        self.b(m, gx, 6.18, sign_z, opening + 3.0, 1.26, 0.14, [0.09, 0.11, 0.14], 0.0);
        self.draw_text_3d(m, gx, 6.18, sign_z + outward_z * 0.11, outward_z, label, 0.18, 0.17, 0.28, gold, 0.45);

        self.b(m, gx, 7.22, gz, opening + 5.2, 0.34, 1.68, gold, 0.18);
        self.b(m, gx, 7.78, gz, 4.8, 0.85, 1.24, accent, 0.0);
        self.b(m, gx, 8.34, gz, 2.6, 0.30, 1.32, gold, 0.25);

        // Security guard booth + red/white boom barrier
        let bx = gx + half + 4.3;
        let bz = gz - outward_z * 2.2;
        self.b(m, bx, 1.40, bz, 3.2, 2.9, 2.8, wall_col, 0.0);
        self.b(m, bx, 1.80, bz + outward_z * 1.45, 1.85, 1.0, 0.14, [0.10, 0.20, 0.30], -3.0);
        self.b(m, bx, 3.05, bz, 3.8, 0.36, 3.4, accent, 0.0);
        // Raised boom barrier post
        self.b(m, gx + half - 0.5, 0.85, gz + outward_z * 0.9, 0.26, 1.7, 0.26, [0.76, 0.14, 0.12], 0.0);
        self.b_rot(m, gx + half - 2.3, 2.45, gz + outward_z * 0.9, 4.2, 0.14, 0.14, 0.58 * outward_z, [0.92, 0.92, 0.90], 0.0);
    }

    /// Full 5x3 raised 3D bitmap alphabet for crisp real-world school signage
    /// (`RAN VIJAY SINGH ACADEMY`, `RVS ACADEMY`, `DAV BISTUPUR`, etc.).
    #[allow(clippy::too_many_arguments)]
    fn draw_text_3d(
        &self,
        m: &mut MeshBuilder,
        cx: f32,
        cy: f32,
        cz: f32,
        dir_z: f32,
        text: &str,
        px: f32,
        py: f32,
        gap: f32,
        col: [f32; 3],
        emit: f32,
    ) {
        let chars: Vec<char> = text.chars().collect();
        let char_w = 3.0 * px + gap;
        let total_w = chars.len() as f32 * char_w - gap;
        let start = -total_w * 0.5 + 1.5 * px;
        for (i, ch) in chars.iter().enumerate() {
            let rows: [&str; 5] = match ch {
                'A' => ["010", "101", "111", "101", "101"],
                'B' => ["110", "101", "110", "101", "110"],
                'C' => ["111", "100", "100", "100", "111"],
                'D' => ["110", "101", "101", "101", "110"],
                'E' => ["111", "100", "110", "100", "111"],
                'G' => ["111", "100", "101", "101", "111"],
                'H' => ["101", "101", "111", "101", "101"],
                'I' => ["111", "010", "010", "010", "111"],
                'J' => ["001", "001", "001", "101", "111"],
                'L' => ["100", "100", "100", "100", "111"],
                'M' => ["101", "111", "111", "101", "101"],
                'N' => ["111", "101", "101", "101", "101"],
                'O' => ["111", "101", "101", "101", "111"],
                'P' => ["111", "101", "111", "100", "100"],
                'R' => ["111", "101", "110", "101", "101"],
                'S' => ["111", "100", "111", "001", "111"],
                'T' => ["111", "010", "010", "010", "010"],
                'U' => ["101", "101", "101", "101", "111"],
                'V' => ["101", "101", "101", "101", "010"],
                'W' => ["101", "101", "111", "111", "101"],
                'Y' => ["101", "101", "010", "010", "010"],
                '.' => ["000", "000", "000", "000", "010"],
                _ => ["000", "000", "000", "000", "000"],
            };
            let gx = start + i as f32 * char_w;
            for (r, line) in rows.iter().enumerate() {
                for (c, b) in line.bytes().enumerate() {
                    if b == b'1' {
                        let lx = cx + (gx + (c as f32 - 1.0) * px) * dir_z;
                        let ly = cy + (2.0 - r as f32) * py;
                        self.b(m, lx, ly, cz, px * 1.06, py * 1.06, 0.14, col, emit);
                    }
                }
            }
        }
    }

    /// Stepped marble plinth + tall tapered white flagpole + Indian National Tricolor.
    fn tricolor_flagpole(&self, m: &mut MeshBuilder, fx: f32, fz: f32, mast_h: f32) {
        self.b(m, fx, 0.28, fz, 4.0, 0.65, 4.0, [0.68, 0.66, 0.62], 0.0);
        self.b(m, fx, 0.68, fz, 2.6, 0.44, 2.6, [0.84, 0.82, 0.78], 0.0);
        self.cyl(m, fx, 0.85, fz, 0.20, 0.09, mast_h, 8, [0.90, 0.90, 0.88]);
        self.cyl(m, fx, 0.85 + mast_h, fz, 0.24, 0.24, 0.30, 8, [0.92, 0.68, 0.16]);
        let top = 0.85 + mast_h;
        // Waving Tricolor segments (subtle 2-segment wave for realistic cloth feel!)
        for (seg, dx, dz) in [(0, 1.0, 0.0), (1, 2.75, 0.20)] {
            let w = if seg == 0 { 1.85 } else { 1.75 };
            self.b(m, fx + dx, top - 0.82, fz + dz, w, 0.64, 0.09, [0.96, 0.42, 0.06], 0.18);
            self.b(m, fx + dx, top - 1.46, fz + dz, w, 0.64, 0.09, [0.94, 0.94, 0.94], 0.12);
            self.b(m, fx + dx, top - 2.10, fz + dz, w, 0.64, 0.09, [0.06, 0.44, 0.14], 0.18);
        }
        // Navy Ashoka Chakra centered on inner white panel
        self.b(m, fx + 1.85, top - 1.46, fz + 0.07, 0.46, 0.46, 0.08, [0.05, 0.14, 0.54], 0.12);
    }

    /// Detailed acrylic basketball court with boundary lines, center circle, painted keys & glass backboards.
    fn basketball_court(&self, m: &mut MeshBuilder, cx: f32, cz: f32, w: f32, d: f32) {
        let court_y = 0.20;
        let line_y = 0.29;
        let white = [0.88, 0.88, 0.86];
        self.b(m, cx, court_y, cz, w, 0.28, d, [0.10, 0.28, 0.44], 0.0);
        self.b(m, cx, line_y, cz - d * 0.48, w * 0.96, 0.12, 0.24, white, 0.0);
        self.b(m, cx, line_y, cz + d * 0.48, w * 0.96, 0.12, 0.24, white, 0.0);
        self.b(m, cx - w * 0.48, line_y, cz, 0.24, 0.12, d * 0.96, white, 0.0);
        self.b(m, cx + w * 0.48, line_y, cz, 0.24, 0.12, d * 0.96, white, 0.0);
        self.b(m, cx, line_y, cz, 0.22, 0.12, d * 0.96, white, 0.0);
        self.cyl(m, cx, line_y - 0.04, cz, 1.9, 1.9, 0.12, 14, [0.70, 0.26, 0.12]);
        for side in [-1.0_f32, 1.0_f32] {
            self.b(m, cx + side * (w * 0.37), line_y - 0.02, cz, w * 0.22, 0.12, 4.4, [0.70, 0.26, 0.12], 0.0);
            let hx = cx + side * (w * 0.49);
            self.cyl(m, hx + side * 0.65, 0.15, cz, 0.14, 0.12, 3.6, 6, [0.18, 0.20, 0.24]);
            self.b(m, hx + side * 0.32, 3.55, cz, 0.72, 0.12, 0.14, [0.18, 0.20, 0.24], 0.0);
            // Backboard with red target box & orange rim
            self.b(m, hx, 3.48, cz, 0.12, 1.22, 1.85, [0.72, 0.84, 0.92], 0.0);
            self.b(m, hx - side * 0.08, 3.30, cz, 0.05, 0.42, 0.56, [0.80, 0.18, 0.12], 0.0);
            self.b(m, hx - side * 0.34, 3.10, cz, 0.52, 0.08, 0.52, [0.92, 0.32, 0.08], 0.0);
        }
    }

    /// Authentic Indian yellow Tata/Swaraj Mazda school bus (exact match to rvs_jd.jpg!):
    ///   - Vivid school-bus yellow body + dark maroon horizontal beltline stripe
    ///   - Wraparound tinted windshield + white brow banner + dual headlights + grille
    ///   - Roof ventilation hatches + side mirrors + rubber tires with steel rims!
    fn detailed_school_bus(&self, m: &mut MeshBuilder, bx: f32, bz: f32, along_x: bool, stripe_col: [f32; 3]) {
        let bus_yellow = [0.90, 0.62, 0.05];
        let glass = [0.08, 0.12, 0.16];
        let tire = [0.07, 0.08, 0.09];
        let rim = [0.58, 0.60, 0.62];
        let len = 9.4_f32;
        let wid = 2.52_f32;
        let (sx, sz) = if along_x { (len, wid) } else { (wid, len) };

        // Lower body + maroon beltline stripe + upper window band + rounded white-cream roof
        self.b(m, bx, 1.18, bz, sx, 1.16, sz, bus_yellow, 0.0);
        self.b(m, bx, 1.72, bz, sx + 0.06, 0.28, sz + 0.06, stripe_col, 0.0);
        self.b(m, bx, 2.30, bz, sx + 0.03, 0.96, sz + 0.03, glass, 0.0);
        self.b(m, bx, 2.86, bz, sx * 0.98, 0.28, sz * 0.98, bus_yellow, 0.0);
        self.b(m, bx, 3.06, bz, sx * 0.92, 0.16, sz * 0.90, [0.90, 0.89, 0.86], 0.0);
        // Side vertical window mullions for unmistakable Indian bus look
        for off in [-3.4_f32, -2.0, -0.6, 0.8, 2.2, 3.5] {
            if along_x {
                self.b(m, bx + off, 2.30, bz, 0.10, 0.98, sz + 0.08, bus_yellow, 0.0);
            } else {
                self.b(m, bx, 2.30, bz + off, sx + 0.08, 0.98, 0.10, bus_yellow, 0.0);
            }
        }
        // Front grille, bumper, headlights & brow banner
        let nose = len * 0.5 + 0.04;
        if along_x {
            self.b(m, bx + nose, 0.92, bz, 0.12, 0.44, 1.35, [0.16, 0.16, 0.18], 0.0);
            self.b(m, bx + nose, 0.92, bz - 0.85, 0.12, 0.28, 0.44, [0.98, 0.96, 0.84], 0.45);
            self.b(m, bx + nose, 0.92, bz + 0.85, 0.12, 0.28, 0.44, [0.98, 0.96, 0.84], 0.45);
            self.b(m, bx + nose, 2.86, bz, 0.10, 0.24, wid * 0.86, [0.94, 0.93, 0.90], 0.0);
        } else {
            self.b(m, bx, 0.92, bz + nose, 1.35, 0.44, 0.12, [0.16, 0.16, 0.18], 0.0);
            self.b(m, bx - 0.85, 0.92, bz + nose, 0.44, 0.28, 0.12, [0.98, 0.96, 0.84], 0.45);
            self.b(m, bx + 0.85, 0.92, bz + nose, 0.44, 0.28, 0.12, [0.98, 0.96, 0.84], 0.45);
            self.b(m, bx, 2.86, bz + nose, wid * 0.86, 0.24, 0.10, [0.94, 0.93, 0.90], 0.0);
        }
        // 4 rubber tires + steel hubs
        for lo in [-3.0_f32, 3.0_f32] {
            for side in [-1.24_f32, 1.24_f32] {
                let (wx, wz) = if along_x { (bx + lo, bz + side) } else { (bx + side, bz + lo) };
                self.b(m, wx, 0.50, wz, if along_x { 1.05 } else { 0.36 }, 0.96, if along_x { 0.36 } else { 1.05 }, tire, 0.0);
                self.b(m, wx, 0.50, wz, if along_x { 0.56 } else { 0.40 }, 0.52, if along_x { 0.40 } else { 0.56 }, rim, 0.0);
            }
        }
    }
}

/// 1. R.V.S. ACADEMY — Siroman Nagar, Dimna Road, Mango (22.84379, 86.23213)
/// Photo-matched to `rvs_campus.jpg` & `rvs_jd.jpg`:
///   - Iconic 4-storey (`G + 3`) SKY-BLUE & WHITE L-shaped corridor building
///   - Full-height vertical white steel safety grilles enclosing shaded open walkways
///   - Warm butter-cream inner classroom walls with recessed doors & windows
///   - Giant 3D white roofline sign: `RAN VIJAY SINGH ACADEMY`
///   - Projecting central entrance portico / assembly stage (`RVS ACADEMY`) with green railings
///   - Concrete expansion-joint courtyard, black/yellow safety curbs & potted shrubs
///   - Authentic yellow Tata school buses with dark maroon `R.V.S. ACADEMY` beltline stripe!
fn build_rvs_academy(m: &mut MeshBuilder, terrain: &Terrain) {
    let mut dummy = Colliders::new();
    build_rvs_academy_solid(m, &mut dummy, terrain);
}

fn build_rvs_academy_solid(m: &mut MeshBuilder, col: &mut Colliders, terrain: &Terrain) {
    let cf = CampusFrame::new(3025.0, -4382.0, -0.262, terrain);
    // ACES-calibrated exact RVS Academy real-life colors from rvs_campus.jpg & rvs_jd.jpg
    let sky_blue = [0.11, 0.42, 0.66];
    let sky_dark = [0.06, 0.27, 0.46];
    let cream_inner = [0.76, 0.69, 0.46];
    let white_wing = [0.80, 0.80, 0.78];
    let white_txt = [0.94, 0.95, 0.96];
    let grille_steel = [0.78, 0.78, 0.76];
    let yellow_grille = [0.86, 0.68, 0.14];
    let rail_gold = [0.76, 0.68, 0.34];
    let gate_maroon = [0.38, 0.07, 0.09];
    let courtyard_conc = [0.54, 0.51, 0.47];
    let maidaan = [0.16, 0.25, 0.09];
    let dark_green = [0.05, 0.22, 0.10];

    // Large concrete-slab assembly courtyard (flush at +0.035m!) + lush sports maidaan (+0.052m)
    cf.b(m, 17.5, -0.365, -8.5, 86.0, 0.80, 102.0, courtyard_conc, -5.0);
    cf.b(m, -8.0, -0.348, 34.0, 29.0, 0.80, 15.0, [0.06, 0.21, 0.06], -6.0);
    cf.b(m, 36.0, -0.348, 34.0, 32.0, 0.80, 15.0, [0.06, 0.21, 0.06], -6.0);
    cf.b(m, 20.5, -0.348, -44.0, 38.0, 0.80, 26.0, maidaan, -6.0);
    // Dark asphalt driveway straight from Dimna Road gate into portico (+0.068m)
    cf.b(m, 12.0, -0.332, 34.0, 11.5, 0.80, 18.0, [0.088, 0.092, 0.100], -2.0);

    // Main Front Bar (4 storeys G+3, 78m × 16m, + SOLID OBB collider)
    let floor_h = 3.85;
    let roof_y = 0.72 + 4.0 * floor_h;
    cf.rvs_corridor_wing(m, 17.0, 17.5, 78.0, 16.0, 4, floor_h, true, sky_blue, sky_dark, cream_inner, grille_steel, rail_gold, true, true, 2.55);
    cf.obb(col, 17.0, 17.5, 78.4, 16.4);

    // GIANT 3D WHITE ROOFLINE LETTERING: `RAN VIJAY SINGH ACADEMY`
    cf.draw_text_3d(m, 17.0, roof_y + 1.28, 9.22, -1.0, "RAN VIJAY SINGH ACADEMY", 0.56, 0.36, 0.62, white_txt, 0.18);
    cf.draw_text_3d(m, 17.0, roof_y + 1.28, 25.78, 1.0, "RAN VIJAY SINGH ACADEMY", 0.56, 0.36, 0.62, white_txt, 0.18);

    // East Senior Return Wing (4 storeys G+3, 68m × 14m, + SOLID OBB collider)
    cf.rvs_corridor_wing(m, 49.0, -24.0, 68.0, 14.0, 4, floor_h, false, sky_blue, sky_dark, cream_inner, grille_steel, rail_gold, true, false, 2.55);
    cf.obb(col, 49.0, -24.0, 14.4, 68.4);
    cf.b(m, 49.0, roof_y * 0.5 + 1.6, 17.0, 11.2, roof_y + 3.2, 11.2, sky_blue, 0.0);
    cf.b(m, 49.0, roof_y + 3.32, 17.0, 11.8, 0.34, 11.8, sky_dark, 0.0);
    cf.obb(col, 49.0, 17.0, 11.6, 11.6);
    cf.rooftop_tank(m, 49.0, roof_y + 0.2, -38.0, [0.10, 0.32, 0.58]);
    cf.rooftop_tank(m, 49.0, roof_y + 0.2, -14.0, [0.88, 0.88, 0.86]);

    // Left White/Cream Side Wing (3 storeys, yellow safety grille, + SOLID OBB collider)
    cf.rvs_corridor_wing(m, -10.5, -24.5, 46.0, 14.5, 3, floor_h, false, white_wing, sky_blue, cream_inner, yellow_grille, rail_gold, false, true, 1.8);
    cf.obb(col, -10.5, -24.5, 14.9, 46.4);
    cf.rooftop_tank(m, -10.5, 0.72 + 3.0 * floor_h + 0.2, -40.0, [0.16, 0.18, 0.20]);

    // Courtyard Projecting Entrance Portico / Assembly Balcony
    cf.b(m, 17.0, 0.48, 6.2, 14.5, 1.0, 6.8, [0.58, 0.56, 0.53], 0.0);
    cf.obb(col, 17.0, 6.2, 14.6, 7.0);
    for px in [-6.2_f32, -2.0, 2.0, 6.2] {
        cf.b(m, 17.0 + px, 2.65, 3.6, 0.54, 3.7, 0.54, white_txt, 0.0);
    }
    cf.b(m, 17.0, 4.65, 6.0, 15.0, 0.52, 7.2, sky_blue, 0.0);
    cf.b(m, 17.0, 4.35, 6.0, 14.6, 0.14, 6.8, white_txt, 0.0);
    cf.b(m, 17.0, 5.45, 2.6, 14.6, 1.05, 0.10, dark_green, -4.0);
    cf.b(m, 17.0, 7.65, 9.48, 12.2, 1.25, 0.34, sky_blue, 0.0);
    cf.draw_text_3d(m, 17.0, 7.65, 9.26, -1.0, "RVS ACADEMY", 0.16, 0.15, 0.24, white_txt, 0.22);

    // Street-facing Dimna Road Portico (+Z)
    cf.b(m, 12.0, 0.48, 28.2, 14.5, 1.0, 6.2, [0.58, 0.56, 0.53], 0.0);
    cf.obb(col, 12.0, 28.2, 14.6, 6.4);
    for px in [-6.2_f32, -2.0, 2.0, 6.2] {
        cf.b(m, 12.0 + px, 2.65, 30.6, 0.62, 3.8, 0.62, white_txt, 0.0);
        cf.b(m, 12.0 + px, 1.15, 30.6, 0.88, 0.55, 0.88, sky_blue, 0.0);
    }
    cf.b(m, 12.0, 4.75, 28.4, 15.2, 0.92, 6.8, sky_blue, 0.0);
    cf.draw_text_3d(m, 12.0, 4.75, 31.86, 1.0, "RVS ACADEMY", 0.17, 0.16, 0.25, white_txt, 0.25);

    // Black & yellow striped courtyard curb + dark green garden railing + potted planters
    for i in 0..16 {
        let sx = -18.0 + i as f32 * 3.8;
        let curb_c = if i % 2 == 0 { [0.09, 0.09, 0.10] } else { [0.90, 0.72, 0.08] };
        cf.b(m, sx, 0.18, 6.2, 3.8, 0.36, 0.40, curb_c, 0.0);
        if i % 3 == 0 && (sx - 17.0).abs() > 8.0 {
            cf.potted_shrub(m, sx, 0.15, 8.2, 0.58);
            cf.circle(col, sx, 8.2, 0.52);
        }
    }
    cf.b(m, -3.0, 1.05, 6.5, 24.0, 1.2, 0.10, dark_green, -4.0);
    cf.b(m, 34.0, 1.05, 6.5, 19.0, 1.2, 0.10, dark_green, -4.0);

    // Basketball court + hoop stanchion colliders
    cf.basketball_court(m, 19.5, -45.0, 25.0, 14.5);
    cf.circle(col, 19.5 - 12.9, -45.0, 0.35);
    cf.circle(col, 19.5 + 12.9, -45.0, 0.35);

    // Indian Tricolor Flagpoles + plinth colliders
    cf.tricolor_flagpole(m, 23.5, 35.8, 17.5);
    cf.obb(col, 23.5, 35.8, 4.0, 4.0);
    cf.tricolor_flagpole(m, 6.2, 0.2, 13.5);
    cf.obb(col, 6.2, 0.2, 4.0, 4.0);

    // 2 authentic R.V.S. Academy yellow Tata school buses (+ SOLID OBB colliders!)
    cf.b(m, -13.0, 3.7, 36.5, 18.0, 0.28, 6.8, sky_dark, 0.0);
    cf.detailed_school_bus(m, -16.5, 36.5, false, gate_maroon);
    cf.obb(col, -16.5, 36.5, 2.7, 9.5);
    cf.detailed_school_bus(m, -9.8, 36.5, false, gate_maroon);
    cf.obb(col, -9.8, 36.5, 2.7, 9.5);

    // Perimeter compound walls with SOLID OBB colliders (front gate x in [6.3, 17.7] open & drivable!)
    cf.iron_boundary_wall_solid(m, Some(col), -25.5, 42.6, 4.5, 42.6, white_wing, sky_blue, [0.10, 0.12, 0.14]);
    cf.iron_boundary_wall_solid(m, Some(col), 19.5, 42.6, 59.5, 42.6, white_wing, sky_blue, [0.10, 0.12, 0.14]);
    cf.iron_boundary_wall_solid(m, Some(col), -25.5, -59.5, -25.5, 42.6, white_wing, sky_blue, [0.10, 0.12, 0.14]);
    cf.iron_boundary_wall_solid(m, Some(col), 59.5, -59.5, 59.5, 42.6, white_wing, sky_blue, [0.10, 0.12, 0.14]);
    cf.iron_boundary_wall_solid(m, Some(col), -25.5, -59.5, 59.5, -59.5, white_wing, sky_blue, [0.10, 0.12, 0.14]);

    // Grand Dimna Road Entrance Gate Arch (`RVS ACADEMY` sky-blue & white!)
    cf.entrance_gate(m, 12.0, 42.6, 11.4, white_wing, sky_blue, [0.94, 0.80, 0.24], 1.0, "RVS ACADEMY");
    cf.obb(col, 12.0 - 6.85, 42.6, 2.35, 2.35);
    cf.obb(col, 12.0 + 6.85, 42.6, 2.35, 2.35);
    cf.obb(col, 12.0 + 10.0, 42.6 - 2.2, 3.3, 2.9);

    // Lush organic branching Neem & Rain trees (+ SOLID trunk colliders!)
    for (i, &(tx, tz, sc)) in [
        (-22.0, 38.0, 1.40),
        (-1.0, 38.5, 1.15),
        (29.0, 37.5, 1.25),
        (46.0, 37.5, 1.48),
        (55.0, 36.0, 1.35),
        (36.0, -50.0, 1.50),
        (4.0, -52.0, 1.45),
        (19.0, -54.0, 1.35),
        (35.0, -6.0, 1.22),
    ]
    .iter()
    .enumerate()
    {
        cf.organic_tree(m, tx, tz, sc, i as u32 + 11);
        cf.circle(col, tx, tz, (0.48 * sc).clamp(0.45, 0.85));
    }
}

/// 2. D.A.V. PUBLIC SCHOOL — Road No. 4, Contractors Area, Bistupur (22.79721, 86.17662)
/// Photo-matched to `dav_jd.jpg` & `dav_g6.jpg`, anchored onto real Overture satellite quadrangle:
///   - Centerpiece OLD HERITAGE BUILDING (`Admin block`): crisp white-grey heritage plaster,
///     deep slate-navy cornice & arch eyebrow trims, projecting 2-storey SEMICIRCULAR ROTUNDA,
///     3 tall dark-teak shuttered windows, repeating symmetrical arched veranda bays (left & right),
///     raised scalloped/vaulted white-and-blue roof behind, and semicircular concrete assembly stage!
///   - Modern Academic Wings (West L-Wing, South Senior Wing, East Auditorium Wing, NE Annex):
///     pale warm cream walls, deep maroon-terracotta fascia band (`dav_g6.jpg`), round portico columns,
///     vertical corridor safety grilles, solar panel farm, rooftop tanks & interlocking paver walkways!
fn build_dav_bistupur(m: &mut MeshBuilder, terrain: &Terrain) {
    let mut dummy = Colliders::new();
    build_dav_bistupur_solid(m, &mut dummy, terrain);
}

fn build_dav_bistupur_solid(m: &mut MeshBuilder, col: &mut Colliders, terrain: &Terrain) {
    let cf = CampusFrame::new(-2680.0, 825.0, 0.165, terrain);

    // Exact photo-matched colors from dav_jd.jpg (Heritage Bldg) & dav_g6.jpg (Modern Wing)
    let herit_white = [0.76, 0.79, 0.82];
    let slate_navy = [0.14, 0.22, 0.32];
    let teak = [0.24, 0.13, 0.08];
    let arch_dark = [0.06, 0.08, 0.10];
    let mod_cream = [0.79, 0.74, 0.62];
    let mod_maroon = [0.40, 0.12, 0.10];
    let mod_dark = [0.26, 0.08, 0.07];
    let grille_dark = [0.68, 0.67, 0.64];
    let white_trim = [0.88, 0.88, 0.86];
    let gold = [0.90, 0.72, 0.24];
    let paver_tan = [0.54, 0.47, 0.39];
    let maidaan = [0.26, 0.31, 0.12]; // golden-green sandy assembly field (dav_jd.jpg!)
    let lawn = [0.07, 0.23, 0.06];

    // Full campus courtyard apron (`emit = -5.0` interlocking concrete paver slabs, flush at +0.035m!)
    cf.b(m, 3.0, -0.365, -11.5, 126.0, 0.80, 110.0, paver_tan, -5.0);
    // Extended south-east paver wedge matching angled East compound wall
    cf.b_rot(m, 64.0, -0.365, 18.0, 26.0, 0.80, 52.0, 0.25, paver_tan, -5.0);
    // Big central golden-green sandy assembly ground (`maidaan`, flush at +0.052m)
    cf.b(m, 16.5, -0.348, -10.5, 48.0, 0.80, 56.0, maidaan, -6.0);
    // Front lush green entry lawn beside north entry driveway
    cf.b(m, -20.0, -0.348, -40.0, 30.0, 0.80, 32.0, lawn, -6.0);
    // Dark asphalt driveway straight from Road No. 4 Gate into quadrangle (flush at +0.068m)
    cf.b(m, -1.0, -0.332, -45.0, 12.5, 0.80, 44.0, [0.088, 0.092, 0.100], -2.0);

    // =========================================================================
    // A. ICONIC OLD HERITAGE BUILDING (`dav_jd.jpg` — exact OSM `Admin block`!)
    //    Faces +X directly across the golden-green assembly ground (`maidaan`).
    // =========================================================================
    let hx = -19.0_f32;
    let hz = 1.0_f32;
    let hw_z = 34.0_f32; // wide symmetrical facade matching dav_jd.jpg
    let hd_x = 14.5_f32;
    let hf_h = 4.55_f32;
    let h_top = 0.65 + 2.0 * hf_h;

    // Foundation plinth & main white-grey colonial stucco body (+ SOLID OBB collider)
    cf.b(m, hx, -0.35, hz, hd_x + 0.6, 2.0, hw_z + 0.6, [0.46, 0.45, 0.43], 0.0);
    cf.b(m, hx, 0.65 + hf_h, hz, hd_x, hf_h * 2.0, hw_z, herit_white, 0.0);
    cf.obb(col, hx, hz, hd_x + 0.5, hw_z + 0.5);

    // Horizontal slate-navy molded string courses, beltline & roof cornice
    for ly in [0.65 + hf_h - 0.15, 0.65 + hf_h + 0.18, h_top - 0.35, h_top + 0.75] {
        cf.b(m, hx, ly, hz, hd_x + 0.52, 0.24, hw_z + 0.52, slate_navy, 0.0);
    }
    // White parapet wall + blue coping
    cf.b(m, hx, h_top + 0.35, hz, hd_x + 0.25, 0.90, hw_z + 0.25, herit_white, 0.0);

    // 4 Symmetrical ARCHED Heritage Veranda Bays on LEFT + 4 on RIGHT (Ground & 1st floor = 16 arches!)
    let fx_face = hx + hd_x * 0.5 + 0.08;
    for side in [-1.0_f32, 1.0_f32] {
        for bi in 0..4 {
            let az = hz + side * (6.8 + bi as f32 * 2.85);
            for f in 0..2 {
                let ay = 0.65 + f as f32 * hf_h;
                // Dark recessed arched opening
                cf.b(m, fx_face, ay + 1.48, az, 0.18, 2.55, 1.65, arch_dark, 0.0);
                // Multi-segment semicircular slate-navy eyebrow arch trim above opening!
                cf.b(m, fx_face + 0.08, ay + 2.82, az, 0.22, 0.26, 1.72, arch_dark, 0.0);
                for seg in -2..=2 {
                    let ang = seg as f32 * 0.42;
                    let dz = ang.sin() * 0.98;
                    let dy = ang.cos() * 0.85;
                    cf.b(m, fx_face + 0.14, ay + 2.38 + dy, az + dz, 0.22, 0.26, 0.42, slate_navy, 0.0);
                }
                // Warm dark teakwood inner shutter frame
                cf.b(m, fx_face + 0.02, ay + 1.42, az, 0.08, 2.05, 1.15, teak, 0.0);
            }
            // Subtle white pilaster between arched bays
            cf.b(m, fx_face + 0.06, 0.65 + hf_h, az + side * 1.42, 0.26, hf_h * 2.0, 0.36, herit_white, 0.0);
        }
    }

    // CENTERPIECE: Projecting 2-Storey SEMICIRCULAR Curved Rotunda (`dav_jd.jpg` exact! + SOLID Circle collider)
    let rx = hx + hd_x * 0.5 + 0.2;
    let rz = hz;
    let rad = 5.0_f32;
    cf.cyl(m, rx, -0.4, rz, rad + 0.3, rad + 0.3, 1.12, 16, [0.46, 0.45, 0.43]);
    cf.cyl(m, rx, 0.65, rz, rad, rad, hf_h * 2.0 + 1.35, 16, herit_white);
    cf.circle(col, rx, rz, rad + 0.25);
    // Curved slate-navy cornice rings around the rotunda
    for ly in [0.65 + hf_h - 0.15, h_top - 0.10, h_top + 1.32] {
        cf.cyl(m, rx, ly, rz, rad + 0.32, rad + 0.32, 0.24, 16, slate_navy);
    }
    // 3 Tall dark teakwood shuttered rectangular windows around upper curved face (+X)
    for ang_deg in [-36.0_f32, 0.0, 36.0] {
        let a = ang_deg.to_radians();
        let wx = rx + a.cos() * (rad + 0.05);
        let wz = rz + a.sin() * (rad + 0.05);
        cf.b_rot(m, wx, 0.65 + hf_h + 1.95, wz, 0.22, 2.55, 1.42, -a, teak, 0.0);
        cf.b_rot(m, wx + a.cos() * 0.12, 0.65 + hf_h + 3.30, wz + a.sin() * 0.12, 0.32, 0.20, 1.68, -a, slate_navy, 0.0);
    }
    // Wide recessed ground-floor doorway on curved front + curved canopy ledge
    cf.b(m, rx + rad + 0.02, 1.95, rz, 0.34, 2.75, 2.35, teak, 0.0);
    cf.b(m, rx + rad + 0.14, 1.95, rz, 0.10, 2.55, 0.14, arch_dark, 0.0);
    cf.cyl(m, rx, 3.65, rz, rad + 0.55, rad + 0.55, 0.26, 16, slate_navy);
    // Raised Heritage Signboard Arc above rotunda windows (facing +X!)
    cf.b(m, rx + rad + 0.18, h_top - 0.90, rz, 0.18, 0.65, 6.2, slate_navy, 0.0);
    m.add_box_yaw(cf.pt(rx + rad + 0.28, h_top - 0.90, rz), Vec3::new(0.10, 0.42, 5.2), cf.yaw, white_trim, 0.18);

    // RAISED SCALLOPED / VAULTED WHITE-AND-BLUE ROOF behind Heritage facade (`dav_jd.jpg` signature silhouette!)
    for vi in -3..=3 {
        let vz = hz + vi as f32 * 4.4;
        cf.b(m, hx - 2.6, h_top + 1.85, vz, 8.8, 2.2, 4.1, [0.70, 0.75, 0.82], 0.0);
        cf.cyl(m, hx - 2.6, h_top + 2.85, vz, 2.15, 2.15, 0.65, 10, slate_navy);
    }

    // SEMICIRCULAR CONCRETE ASSEMBLY STAGE directly in front of the Heritage Rotunda (+ SOLID Circle collider!)
    cf.cyl(m, rx + 7.6, -0.25, rz, 5.2, 5.2, 1.00, 16, [0.68, 0.66, 0.62]);
    cf.cyl(m, rx + 7.6, 0.75, rz, 5.35, 5.35, 0.16, 16, slate_navy);
    cf.circle(col, rx + 7.6, rz, 5.2);
    // Flanking trimmed round shrubs & terracotta pots (`dav_jd.jpg` & `dav_g6.jpg`!)
    for (sx, sz, sr) in [
        (rx + 4.8, rz - 7.8, 0.95),
        (rx + 4.8, rz + 7.8, 0.95),
        (rx + 6.4, rz - 12.2, 0.72),
        (rx + 6.4, rz + 12.2, 0.72),
    ] {
        cf.potted_shrub(m, sx, 0.0, sz, sr);
        cf.circle(col, sx, sz, sr * 0.75);
    }

    // =========================================================================
    // B. MODERN ACADEMIC WINGS (`dav_g6.jpg` palette: warm cream + deep maroon fascia!)
    //    Exact Overture satellite quadrangle positions + SOLID OBB colliders.
    // =========================================================================
    // West Heritage L-Wing (2 storeys behind Admin Block)
    cf.rvs_corridor_wing(m, -50.5, 2.0, 74.0, 14.0, 2, 4.2, false, mod_cream, mod_maroon, [0.74, 0.70, 0.56], grille_dark, white_trim, false, true, 1.4);
    cf.obb(col, -50.5, 2.0, 14.5, 74.5);
    cf.rvs_corridor_wing(m, -33.0, 36.5, 36.0, 13.0, 2, 4.2, true, mod_cream, mod_maroon, [0.74, 0.70, 0.56], grille_dark, white_trim, true, false, 1.4);
    cf.obb(col, -33.0, 36.5, 36.5, 13.5);
    cf.rooftop_tank(m, -50.5, 0.72 + 8.4 + 0.2, -24.0, [0.88, 0.88, 0.86]);

    // South Senior Wing (3 storeys, cream & deep maroon fascia band, rooftop solar array!)
    cf.rvs_corridor_wing(m, 16.5, 36.5, 62.0, 13.0, 3, 4.0, true, mod_maroon, mod_dark, mod_cream, grille_dark, white_trim, true, false, 1.8);
    cf.obb(col, 16.5, 36.5, 62.5, 13.5);
    let sh = 0.72 + 3.0 * 4.0;
    cf.b(m, 16.5, sh + 1.85, 31.2, 14.5, 2.8, 4.2, mod_cream, 0.0);
    cf.b(m, 16.5, sh + 3.35, 31.2, 15.2, 0.52, 4.6, mod_maroon, 0.0);
    cf.draw_text_3d(m, 16.5, sh + 1.85, 29.0, -1.0, "DAV BISTUPUR", 0.20, 0.18, 0.28, gold, 0.25);
    // Rooftop solar panel array on South Senior Wing
    for sx in [-12.0_f32, -5.0, 34.0, 41.0] {
        cf.b(m, sx, sh + 1.25, 36.5, 5.2, 0.16, 4.2, [0.06, 0.15, 0.34], 0.0);
        cf.b(m, sx, sh + 0.65, 36.5, 4.6, 1.0, 0.32, [0.38, 0.40, 0.44], 0.0);
    }
    cf.rooftop_tank(m, 34.0, sh + 0.2, 40.0, [0.12, 0.32, 0.56]);

    // East Auditorium & Academic Block (pulled slightly west to clear real OSM Way 111977651!)
    cf.rvs_corridor_wing(m, 55.5, 2.5, 62.0, 14.0, 3, 4.0, false, mod_cream, mod_maroon, [0.76, 0.72, 0.60], grille_dark, mod_maroon, true, false, 1.8);
    cf.obb(col, 55.5, 2.5, 14.5, 62.5);
    cf.b(m, 46.8, 6.2, -1.0, 4.6, 0.85, 17.0, mod_maroon, 0.0);
    for pz in [-7.0_f32, 0.0, 7.0] {
        cf.cyl(m, 45.2, 0.0, -1.0 + pz, 0.36, 0.34, 6.0, 10, mod_cream);
        cf.circle(col, 45.2, -1.0 + pz, 0.45);
    }
    cf.rooftop_tank(m, 55.5, sh + 0.2, 22.0, [0.88, 0.88, 0.86]);

    // North-East Annex (shifted west/south of Road No. 4 gate so sightline stays wide open!)
    cf.rvs_corridor_wing(m, 32.0, -49.0, 26.0, 13.0, 2, 4.0, true, mod_cream, mod_maroon, mod_cream, grille_dark, slate_navy, false, true, 1.3);
    cf.obb(col, 32.0, -49.0, 26.5, 13.5);

    // Central Assembly Flagpole (+ solid plinth collider) + Basketball Court (+ solid hoop posts)
    cf.tricolor_flagpole(m, 13.5, -13.0, 15.8);
    cf.obb(col, 13.5, -13.0, 4.0, 4.0);
    cf.basketball_court(m, 22.0, -21.0, 25.0, 14.5);
    cf.circle(col, 22.0 - 12.9, -21.0, 0.35);
    cf.circle(col, 22.0 + 12.9, -21.0, 0.35);

    // 2 detailed yellow DAV school buses parked neatly inside north-west bay (+ SOLID OBB colliders!)
    cf.detailed_school_bus(m, -31.5, -48.0, true, slate_navy);
    cf.obb(col, -31.5, -48.0, 9.5, 2.7);
    cf.detailed_school_bus(m, -31.5, -53.2, true, slate_navy);
    cf.obb(col, -31.5, -53.2, 9.5, 2.7);

    // Perimeter compound wall with SOLID OBB colliders!
    // Angled East wall hugs 7–9m west of real OSM residential street `Way 111977651`.
    // North gate opening: x in [-7.5, +5.5] (13.0m wide — physically open and drivable!)
    cf.iron_boundary_wall_solid(m, Some(col), -61.5, -66.5, -9.0, -66.5, herit_white, slate_navy, [0.10, 0.12, 0.14]);
    cf.iron_boundary_wall_solid(m, Some(col), 7.0, -66.5, 54.0, -66.5, herit_white, slate_navy, [0.10, 0.12, 0.14]);
    cf.iron_boundary_wall_solid(m, Some(col), 54.0, -66.5, 61.5, -45.0, herit_white, slate_navy, [0.10, 0.12, 0.14]);
    cf.iron_boundary_wall_solid(m, Some(col), 61.5, -45.0, 75.5, 0.0, herit_white, slate_navy, [0.10, 0.12, 0.14]);
    cf.iron_boundary_wall_solid(m, Some(col), 75.5, 0.0, 85.5, 44.0, herit_white, slate_navy, [0.10, 0.12, 0.14]);
    cf.iron_boundary_wall_solid(m, Some(col), -61.5, -66.5, -61.5, 44.0, herit_white, slate_navy, [0.10, 0.12, 0.14]);
    cf.iron_boundary_wall_solid(m, Some(col), -61.5, 44.0, 85.5, 44.0, herit_white, slate_navy, [0.10, 0.12, 0.14]);

    // Grand Road No. 4 Entrance Gate Arch (`DAV BISTUPUR` — heritage white & slate-navy!)
    cf.entrance_gate(m, -1.0, -66.5, 13.0, herit_white, slate_navy, gold, -1.0, "DAV BISTUPUR");
    // Solid colliders for twin gate pillars + security guard booth (opening remains clear!)
    cf.obb(col, -1.0 - 7.65, -66.5, 2.35, 2.35);
    cf.obb(col, -1.0 + 7.65, -66.5, 2.35, 2.35);
    cf.obb(col, -1.0 + 10.8, -66.5 + 2.2, 3.3, 2.9);

    // Lush organic branching Neem & Banyan heritage trees flanking the Heritage Building (+ SOLID trunk colliders!)
    for (i, &(tx, tz, sc)) in [
        (-42.0, -61.0, 1.55),
        (-22.0, -61.0, 1.38),
        (16.0, -61.0, 1.48),
        (48.0, -59.0, 1.50),
        (66.0, -14.0, 1.38),
        (-13.0, -18.5, 1.52), // iconic heritage tree framing left of Heritage Rotunda
        (-13.0, 21.5, 1.45),  // iconic heritage tree framing right of Heritage Rotunda
        (39.0, 20.0, 1.32),
        (40.0, -24.0, 1.28),
    ]
    .iter()
    .enumerate()
    {
        cf.organic_tree(m, tx, tz, sc, i as u32 + 37);
        cf.circle(col, tx, tz, (0.48 * sc).clamp(0.45, 0.85));
    }
}

/// 3. D.A.V. Public School — Patel Nagar / Agrico (22.80722, 86.21726)
fn build_dav_patel_nagar(m: &mut MeshBuilder, terrain: &Terrain) {
    let cf = CampusFrame::new(1492.0, -295.0, 0.29, terrain);
    let cream = [0.78, 0.72, 0.58];
    let maroon = [0.42, 0.13, 0.09];
    let navy = [0.14, 0.22, 0.32];
    let gold = [0.90, 0.72, 0.24];
    let grille = [0.74, 0.74, 0.72];

    cf.b(m, 0.0, -0.32, 0.0, 68.0, 0.82, 62.0, [0.54, 0.49, 0.42], -5.0);
    cf.b(m, 0.0, -0.20, -4.0, 42.0, 0.74, 34.0, [0.08, 0.22, 0.06], -6.0);

    cf.rvs_corridor_wing(m, 0.0, 14.0, 52.0, 13.0, 3, 3.9, true, cream, maroon, cream, grille, gold, true, false, 1.6);
    cf.rvs_corridor_wing(m, -20.0, -8.0, 32.0, 12.0, 2, 4.0, false, cream, maroon, cream, grille, gold, false, true, 1.3);
    cf.rooftop_tank(m, 16.0, 0.72 + 11.7 + 0.2, 14.0, [0.12, 0.32, 0.56]);

    cf.tricolor_flagpole(m, 6.0, -2.0, 15.0);
    cf.basketball_court(m, 10.0, -16.0, 20.0, 12.0);
    cf.detailed_school_bus(m, -10.0, -21.0, true, navy);

    cf.iron_boundary_wall(m, -33.0, -30.0, -6.5, -30.0, cream, navy, [0.10, 0.12, 0.14]);
    cf.iron_boundary_wall(m, 6.5, -30.0, 33.0, -30.0, cream, navy, [0.10, 0.12, 0.14]);
    cf.iron_boundary_wall(m, -33.0, -30.0, -33.0, 30.0, cream, navy, [0.10, 0.12, 0.14]);
    cf.iron_boundary_wall(m, 33.0, -30.0, 33.0, 30.0, cream, navy, [0.10, 0.12, 0.14]);
    cf.iron_boundary_wall(m, -33.0, 30.0, 33.0, 30.0, cream, navy, [0.10, 0.12, 0.14]);
    cf.entrance_gate(m, 0.0, -30.0, 10.6, cream, navy, gold, -1.0, "DAV SCHOOL");

    for (i, &(tx, tz, sc)) in [(-28.0, -24.0, 1.35), (27.0, -23.0, 1.40), (26.0, 2.0, 1.28)].iter().enumerate() {
        cf.organic_tree(m, tx, tz, sc, i as u32 + 71);
    }
}
