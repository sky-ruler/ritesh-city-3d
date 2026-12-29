//! Handcrafted iconic Jamshedpur hero landmarks anchored onto real DEM terrain:
//!   - Dimna Dam concrete wall, spillway gates & watchtowers
//!   - Tata Steel Works (hyperbolic cooling towers, twin striped stacks, blast furnaces)
//!   - Mango Bridge & Adityapur Toll Bridge arches, piers & toll plaza canopy
//!   - Jubilee Park central fountain plaza & rose garden colonnade
//!   - JRD Tata Sports Complex & Keenan Stadium bowls + floodlight pylons
//!   - Tatanagar Railway Station arched canopy & coach silhouettes
//!   - Sakchi Golchakkar RK Monument & 6 glowing portfolio district arches

use crate::math::Vec3;
use crate::mesh::MeshBuilder;
use crate::terrain::Terrain;
use crate::world::DISTRICTS;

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
