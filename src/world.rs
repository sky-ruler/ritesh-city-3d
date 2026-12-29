//! Open-world city layout, colliders, car physics, knockable cones,
//! collectible boost tokens, and dynamic particle system for RITESH.CITY.

use std::f32::consts::PI;

use crate::math::{damp, damp_vec3, wrap_angle, Vec3};
use crate::mesh::MeshBuilder;

pub const ISLAND_HALF: f32 = 68.0;
pub const DRIVE_LIMIT: f32 = 65.2;
pub const PAD_RADIUS: f32 = 5.4;
pub const NUM_DISTRICTS: usize = 6;
pub const MAX_PARTICLES: usize = 180;

#[derive(Clone, Copy)]
pub struct DistrictDef {
    pub id: usize,
    pub pad_x: f32,
    pub pad_z: f32,
    pub arch_x: f32,
    pub arch_z: f32,
    pub arch_yaw: f32,
    pub spawn_x: f32,
    pub spawn_z: f32,
    pub spawn_yaw: f32,
    pub accent: [f32; 3],
}

/// Six drive-in districts around the central RK monument roundabout.
/// Forward car nose is `-Z` at `yaw = 0`.
pub const DISTRICTS: [DistrictDef; NUM_DISTRICTS] = [
    // 0: North — Household Electricity Forecasting (Cyan #22D3EE)
    DistrictDef {
        id: 0,
        pad_x: 0.0,
        pad_z: -28.0,
        arch_x: 0.0,
        arch_z: -31.8,
        arch_yaw: 0.0,
        spawn_x: 0.0,
        spawn_z: -21.0,
        spawn_yaw: 0.0,
        accent: [0.13, 0.83, 0.94],
    },
    // 1: East — Iter Wallah (Warm Copper #D97736)
    DistrictDef {
        id: 1,
        pad_x: 28.0,
        pad_z: 0.0,
        arch_x: 31.8,
        arch_z: 0.0,
        arch_yaw: PI * 0.5,
        spawn_x: 21.0,
        spawn_z: 0.0,
        spawn_yaw: -PI * 0.5,
        accent: [0.85, 0.44, 0.16],
    },
    // 2: South — Iter Social Connect (Emerald #10B981)
    DistrictDef {
        id: 2,
        pad_x: 0.0,
        pad_z: 28.0,
        arch_x: 0.0,
        arch_z: 31.8,
        arch_yaw: 0.0,
        spawn_x: 0.0,
        spawn_z: 21.0,
        spawn_yaw: PI,
        accent: [0.06, 0.73, 0.51],
    },
    // 3: West — Ritesh.one & OSS (Silver #CBD5E1)
    DistrictDef {
        id: 3,
        pad_x: -28.0,
        pad_z: 0.0,
        arch_x: -31.8,
        arch_z: 0.0,
        arch_yaw: PI * 0.5,
        spawn_x: -21.0,
        spawn_z: 0.0,
        spawn_yaw: PI * 0.5,
        accent: [0.76, 0.82, 0.89],
    },
    // 4: Northwest — About Ritesh (Warm Amber)
    DistrictDef {
        id: 4,
        pad_x: -20.5,
        pad_z: -20.5,
        arch_x: -23.5,
        arch_z: -23.5,
        arch_yaw: PI * 0.25,
        spawn_x: -15.5,
        spawn_z: -15.5,
        spawn_yaw: PI * 0.25,
        accent: [0.92, 0.56, 0.26],
    },
    // 5: Northeast — Contact (Ice Cyan)
    DistrictDef {
        id: 5,
        pad_x: 20.5,
        pad_z: -20.5,
        arch_x: 23.5,
        arch_z: -23.5,
        arch_yaw: -PI * 0.25,
        spawn_x: 15.5,
        spawn_z: -15.5,
        spawn_yaw: -PI * 0.25,
        accent: [0.22, 0.74, 0.97],
    },
];

#[derive(Clone, Copy)]
pub enum Collider {
    Box { x: f32, z: f32, hx: f32, hz: f32 },
    Circle { x: f32, z: f32, r: f32 },
}

#[derive(Clone, Copy)]
pub struct Cone {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub tilt: f32,
    pub tilt_vel: f32,
    pub yaw: f32,
    pub hit: bool,
}

#[derive(Clone, Copy)]
pub struct Token {
    pub x: f32,
    pub z: f32,
    pub phase: f32,
    pub collected: bool,
}

#[derive(Clone, Copy)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub life: f32,
    pub max_life: f32,
    pub col: [f32; 3],
    pub size: f32,
}

impl Default for Particle {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: -10.0,
            z: 0.0,
            vx: 0.0,
            vy: 0.0,
            vz: 0.0,
            life: 0.0,
            max_life: 1.0,
            col: [1.0, 1.0, 1.0],
            size: 1.0,
        }
    }
}

/// Generates the entire static city in a single batched vertex-colored mesh
/// along with matching physics colliders.
pub fn build_city_static() -> (MeshBuilder, Vec<Collider>) {
    let mut m = MeshBuilder::new();
    let mut cols = Vec::new();

    // Color palette (linear RGB tuned for ACES Filmic + sRGB 2.2 encoding)
    let ocean = [0.012, 0.032, 0.052];
    let seawall = [0.075, 0.088, 0.11];
    let plaza = [0.048, 0.056, 0.072];
    let asphalt = [0.022, 0.025, 0.032];
    let curb = [0.10, 0.11, 0.135];
    let dash_warm = [0.92, 0.56, 0.22];
    let dash_cool = [0.55, 0.66, 0.78];
    let grass = [0.022, 0.095, 0.068];
    let dark_metal = [0.042, 0.052, 0.07];

    // 1. Vast surrounding ocean floor + coastal seawall island base
    m.add_box(Vec3::new(0.0, -1.75, 0.0), Vec3::new(340.0, 0.5, 340.0), ocean, 0.0);
    // Island foundation slab (top surface at y = 0.0)
    m.add_box(
        Vec3::new(0.0, -0.8, 0.0),
        Vec3::new(ISLAND_HALF * 2.0, 1.6, ISLAND_HALF * 2.0),
        plaza,
        0.0,
    );
    // Coastal seawall outer rim & glowing harbor lip
    let edge = ISLAND_HALF + 0.6;
    let wall_len = ISLAND_HALF * 2.0 + 2.4;
    let walls = [
        (Vec3::new(0.0, 0.22, -edge), Vec3::new(wall_len, 1.0, 1.4)),
        (Vec3::new(0.0, 0.22, edge), Vec3::new(wall_len, 1.0, 1.4)),
        (Vec3::new(-edge, 0.22, 0.0), Vec3::new(1.4, 1.0, wall_len)),
        (Vec3::new(edge, 0.22, 0.0), Vec3::new(1.4, 1.0, wall_len)),
    ];
    for (pos, sz) in walls {
        m.add_box(pos, sz, seawall, 0.0);
    }
    // Glowing cyan/copper harbor trim along seawall edges
    m.add_box(Vec3::new(0.0, 0.75, -edge), Vec3::new(wall_len - 1.5, 0.08, 0.22), [0.13, 0.83, 0.94], 0.85);
    m.add_box(Vec3::new(0.0, 0.75, edge), Vec3::new(wall_len - 1.5, 0.08, 0.22), [0.85, 0.44, 0.16], 0.75);
    m.add_box(Vec3::new(-edge, 0.75, 0.0), Vec3::new(0.22, 0.08, wall_len - 1.5), [0.76, 0.82, 0.89], 0.7);
    m.add_box(Vec3::new(edge, 0.75, 0.0), Vec3::new(0.22, 0.08, wall_len - 1.5), [0.85, 0.44, 0.16], 0.75);

    // 2. Road network (slight height offsets avoid z-fighting)
    let road_y = 0.03;
    // Main North-South boulevard
    m.add_box(Vec3::new(0.0, road_y, 0.0), Vec3::new(11.6, 0.06, 106.0), asphalt, 0.0);
    // Main East-West boulevard
    m.add_box(Vec3::new(0.0, road_y + 0.004, 0.0), Vec3::new(106.0, 0.06, 11.6), asphalt, 0.0);
    // Diagonal access spurs for NW (About) & NE (Contact)
    m.add_box_yaw(Vec3::new(-16.0, road_y + 0.006, -16.0), Vec3::new(9.2, 0.06, 26.0), PI * 0.25, asphalt, 0.0);
    m.add_box_yaw(Vec3::new(16.0, road_y + 0.006, -16.0), Vec3::new(9.2, 0.06, 26.0), -PI * 0.25, asphalt, 0.0);
    // Outer perimeter ring loop road at ±48.5
    let ring = 48.5;
    let r_len = ring * 2.0 + 10.4;
    m.add_box(Vec3::new(0.0, road_y + 0.008, -ring), Vec3::new(r_len, 0.06, 10.4), asphalt, 0.0);
    m.add_box(Vec3::new(0.0, road_y + 0.008, ring), Vec3::new(r_len, 0.06, 10.4), asphalt, 0.0);
    m.add_box(Vec3::new(-ring, road_y + 0.008, 0.0), Vec3::new(10.4, 0.06, r_len), asphalt, 0.0);
    m.add_box(Vec3::new(ring, road_y + 0.008, 0.0), Vec3::new(10.4, 0.06, r_len), asphalt, 0.0);

    // Central roundabout asphalt ring
    m.add_cylinder(Vec3::new(0.0, 0.0, 0.0), 15.2, 15.2, 0.072, 28, asphalt, 0.0);

    // Painted boulevard dashes
    let dash_y = 0.08;
    for i in -12..=12 {
        let p = i as f32 * 4.0;
        if p.abs() > 16.0 && p.abs() < 42.5 {
            m.add_box(Vec3::new(0.0, dash_y, p), Vec3::new(0.24, 0.02, 2.0), dash_warm, 0.55);
            m.add_box(Vec3::new(p, dash_y, 0.0), Vec3::new(2.0, 0.02, 0.24), dash_warm, 0.55);
        }
        // Perimeter loop dashes
        if p.abs() < 44.0 {
            m.add_box(Vec3::new(p, dash_y, -ring), Vec3::new(2.1, 0.02, 0.24), dash_cool, 0.45);
            m.add_box(Vec3::new(p, dash_y, ring), Vec3::new(2.1, 0.02, 0.24), dash_cool, 0.45);
            m.add_box(Vec3::new(-ring, dash_y, p), Vec3::new(0.24, 0.02, 2.1), dash_cool, 0.45);
            m.add_box(Vec3::new(ring, dash_y, p), Vec3::new(0.24, 0.02, 2.1), dash_cool, 0.45);
        }
    }

    // Glowing roundabout rim lane guide
    m.add_torus_ring(Vec3::new(0.0, 0.08, 0.0), 14.8, 0.07, 36, 4, [0.13, 0.83, 0.94], 0.65);

    // 3. Central RK Monument Roundabout (0, 0)
    m.add_cylinder(Vec3::new(0.0, 0.04, 0.0), 6.2, 6.0, 0.24, 24, curb, 0.0);
    m.add_cylinder(Vec3::new(0.0, 0.28, 0.0), 5.4, 5.4, 0.10, 24, grass, 0.0);
    m.add_cylinder(Vec3::new(0.0, 0.36, 0.0), 3.2, 2.8, 1.1, 8, [0.055, 0.068, 0.09], 0.0);
    // Twin sculpted RK monolith blades in cyan & warm copper
    m.add_box_yaw(Vec3::new(-0.95, 3.2, 0.0), Vec3::new(0.65, 4.4, 1.35), 0.22, [0.06, 0.075, 0.10], 0.0);
    m.add_box_yaw(Vec3::new(-0.95, 3.2, 0.72), Vec3::new(0.2, 4.2, 0.1), 0.22, [0.13, 0.83, 0.94], 1.75);
    m.add_box_yaw(Vec3::new(-0.95, 3.2, -0.72), Vec3::new(0.2, 4.2, 0.1), 0.22, [0.13, 0.83, 0.94], 1.75);
    m.add_box_yaw(Vec3::new(0.95, 3.6, 0.0), Vec3::new(0.65, 5.2, 1.35), -0.22, [0.06, 0.075, 0.10], 0.0);
    m.add_box_yaw(Vec3::new(0.95, 3.6, 0.72), Vec3::new(0.2, 4.9, 0.1), -0.22, [0.85, 0.44, 0.16], 1.65);
    m.add_box_yaw(Vec3::new(0.95, 3.6, -0.72), Vec3::new(0.2, 4.9, 0.1), -0.22, [0.85, 0.44, 0.16], 1.65);
    // Connecting neon bridge bar
    m.add_box(Vec3::new(0.0, 4.15, 0.0), Vec3::new(2.2, 0.28, 0.28), [0.13, 0.83, 0.94], 1.85);
    cols.push(Collider::Circle { x: 0.0, z: 0.0, r: 5.9 });

    // Small manicured lawn squares in SW & SE corners
    m.add_box(Vec3::new(-24.5, 0.06, 24.5), Vec3::new(22.0, 0.12, 22.0), grass, 0.0);
    m.add_box(Vec3::new(24.5, 0.06, 24.5), Vec3::new(22.0, 0.12, 22.0), grass, 0.0);

    // 4. All 6 Drive-in District Arches & Signature Landmarks
    for d in &DISTRICTS {
        m.add_arch(d.arch_x, d.arch_z, d.arch_yaw, 8.6, 6.2, d.accent);
    }

    // District 0: North — Household Electricity Forecasting (Substation & FFT waveform towers)
    m.add_building(0.0, -39.5, 9.5, 5.2, 8.4, [0.04, 0.055, 0.08], [0.13, 0.83, 0.94]);
    cols.push(Collider::Box { x: 0.0, z: -39.5, hx: 5.0, hz: 2.9 });
    // Waveform bars rising across roof
    let fft_h = [2.6, 4.8, 3.2, 6.0, 2.9];
    for (i, &h) in fft_h.iter().enumerate() {
        let bx = -3.0 + i as f32 * 1.5;
        m.add_box(Vec3::new(bx, 8.5 + h * 0.5, -39.5), Vec3::new(0.55, h, 0.55), [0.13, 0.83, 0.94], 1.55);
    }

    // District 1: East — Iter Wallah (Stepped Campus Hall + Copper Spire)
    m.add_building(39.5, 0.0, 5.4, 11.2, 9.0, [0.065, 0.055, 0.06], [0.85, 0.44, 0.16]);
    m.add_box(Vec3::new(39.5, 11.0, 0.0), Vec3::new(3.6, 4.0, 4.2), [0.08, 0.065, 0.065], 0.0);
    m.add_cylinder(Vec3::new(39.5, 13.0, 0.0), 0.25, 0.06, 4.8, 6, [0.92, 0.52, 0.22], 1.5);
    cols.push(Collider::Box { x: 39.5, z: 0.0, hx: 3.0, hz: 5.9 });

    // District 2: South — Iter Social Connect (Emerald Pavilion & Connection Pylons)
    m.add_building(0.0, 39.5, 10.6, 5.0, 6.8, [0.038, 0.062, 0.06], [0.06, 0.73, 0.51]);
    m.add_torus_ring(Vec3::new(0.0, 9.0, 39.5), 2.1, 0.18, 24, 6, [0.06, 0.73, 0.51], 1.7);
    m.add_cylinder(Vec3::new(-4.4, 0.0, 35.8), 0.3, 0.18, 5.2, 6, dark_metal, 0.0);
    m.add_cylinder(Vec3::new(4.4, 0.0, 35.8), 0.3, 0.18, 5.2, 6, dark_metal, 0.0);
    m.add_box(Vec3::new(-4.4, 5.3, 35.8), Vec3::new(0.45, 0.45, 0.45), [0.06, 0.73, 0.51], 1.9);
    m.add_box(Vec3::new(4.4, 5.3, 35.8), Vec3::new(0.45, 0.45, 0.45), [0.06, 0.73, 0.51], 1.9);
    cols.push(Collider::Box { x: 0.0, z: 39.5, hx: 5.6, hz: 2.8 });

    // District 3: West — Ritesh.one & OSS (Stacked Silver Monolith Blocks)
    m.add_building(-39.5, 0.0, 5.2, 10.2, 11.4, [0.062, 0.068, 0.082], [0.76, 0.82, 0.89]);
    m.add_box(Vec3::new(-39.5, 13.0, -2.1), Vec3::new(3.0, 3.2, 3.0), [0.10, 0.11, 0.13], 0.0);
    m.add_box(Vec3::new(-39.5, 14.7, -2.1), Vec3::new(3.15, 0.18, 3.15), [0.82, 0.88, 0.94], 1.35);
    m.add_box(Vec3::new(-39.5, 12.6, 2.2), Vec3::new(2.8, 2.4, 2.8), [0.09, 0.10, 0.12], 0.0);
    m.add_box(Vec3::new(-39.5, 13.9, 2.2), Vec3::new(2.95, 0.18, 2.95), [0.13, 0.83, 0.94], 1.45);
    cols.push(Collider::Box { x: -39.5, z: 0.0, hx: 2.9, hz: 5.4 });

    // District 4: NW — About Ritesh (Night Studio Garage)
    m.add_box_yaw(Vec3::new(-28.8, 2.9, -28.8), Vec3::new(8.6, 5.8, 5.6), PI * 0.25, [0.065, 0.065, 0.08], 0.0);
    m.add_box_yaw(Vec3::new(-28.8, 6.0, -28.8), Vec3::new(9.0, 0.35, 6.0), PI * 0.25, [0.92, 0.56, 0.26], 1.4);
    m.add_box_yaw(Vec3::new(-26.8, 1.8, -26.8), Vec3::new(5.2, 3.2, 0.25), PI * 0.25, [0.95, 0.62, 0.26], 1.15);
    cols.push(Collider::Circle { x: -28.8, z: -28.8, r: 4.5 });

    // District 5: NE — Contact (Tall Coastal Radio Beacon Tower)
    m.add_building(28.8, -28.8, 5.6, 5.6, 13.5, [0.042, 0.055, 0.075], [0.22, 0.74, 0.97]);
    m.add_cylinder(Vec3::new(28.8, 13.5, -28.8), 0.35, 0.08, 11.0, 6, dark_metal, 0.0);
    m.add_box(Vec3::new(28.8, 24.8, -28.8), Vec3::new(0.85, 0.85, 0.85), [0.22, 0.74, 0.97], 2.5);
    m.add_torus_ring(Vec3::new(28.8, 18.2, -28.8), 1.6, 0.1, 20, 6, [0.85, 0.44, 0.16], 1.6);
    cols.push(Collider::Box { x: 28.8, z: -28.8, hx: 3.0, hz: 3.0 });

    // 5. SW & SE Park Landmarks (keep wide driving clearances around them)
    // SW plaza sculpture & trees
    m.add_cylinder(Vec3::new(-24.5, 0.1, 24.5), 2.4, 2.0, 0.8, 12, curb, 0.0);
    m.add_torus_ring(Vec3::new(-24.5, 2.6, 24.5), 1.8, 0.16, 20, 6, [0.85, 0.44, 0.16], 1.4);
    cols.push(Collider::Circle { x: -24.5, z: 24.5, r: 2.3 });

    // SE coastal plaza tower
    m.add_building(24.5, 24.5, 6.4, 6.4, 9.8, [0.048, 0.06, 0.078], [0.13, 0.83, 0.94]);
    cols.push(Collider::Box { x: 24.5, z: 24.5, hx: 3.4, hz: 3.4 });

    // 6. Outer Skyline Skyscrapers (beyond perimeter ring road `±48.5` -> placed around `±59.5`)
    let sky_specs: [(f32, f32, f32, f32, f32, [f32; 3], [f32; 3]); 20] = [
        // North waterfront skyline
        (-58.0, -58.0, 9.5, 9.5, 22.0, [0.036, 0.048, 0.07], [0.13, 0.83, 0.94]),
        (-38.0, -60.0, 8.2, 7.6, 17.0, [0.042, 0.052, 0.072], [0.85, 0.44, 0.16]),
        (-19.0, -60.0, 9.0, 7.0, 26.0, [0.032, 0.042, 0.062], [0.76, 0.82, 0.89]),
        (0.0, -60.5, 11.0, 7.4, 30.0, [0.038, 0.05, 0.072], [0.13, 0.83, 0.94]),
        (19.0, -60.0, 8.6, 7.2, 23.0, [0.044, 0.05, 0.068], [0.85, 0.44, 0.16]),
        (38.0, -60.0, 8.4, 7.4, 18.5, [0.034, 0.048, 0.066], [0.06, 0.73, 0.51]),
        (58.0, -58.0, 10.0, 10.0, 25.0, [0.038, 0.052, 0.074], [0.22, 0.74, 0.97]),
        // East skyline
        (60.0, -35.0, 7.4, 9.0, 19.0, [0.045, 0.052, 0.07], [0.85, 0.44, 0.16]),
        (60.0, -14.0, 7.2, 8.4, 24.0, [0.035, 0.046, 0.068], [0.13, 0.83, 0.94]),
        (60.0, 14.0, 7.4, 8.8, 21.0, [0.042, 0.05, 0.066], [0.85, 0.44, 0.16]),
        (60.0, 35.0, 7.8, 9.2, 16.5, [0.038, 0.052, 0.068], [0.06, 0.73, 0.51]),
        // South skyline
        (58.0, 58.0, 9.6, 9.6, 20.5, [0.036, 0.048, 0.068], [0.85, 0.44, 0.16]),
        (32.0, 60.0, 9.2, 7.4, 18.0, [0.038, 0.054, 0.068], [0.06, 0.73, 0.51]),
        (12.0, 60.0, 8.4, 7.0, 22.0, [0.035, 0.046, 0.068], [0.13, 0.83, 0.94]),
        (-12.0, 60.0, 8.8, 7.2, 24.0, [0.044, 0.052, 0.072], [0.76, 0.82, 0.89]),
        (-32.0, 60.0, 9.0, 7.4, 17.5, [0.038, 0.05, 0.068], [0.85, 0.44, 0.16]),
        (-58.0, 58.0, 9.6, 9.6, 22.5, [0.034, 0.045, 0.065], [0.13, 0.83, 0.94]),
        // West skyline
        (-60.0, 35.0, 7.4, 8.8, 18.0, [0.04, 0.052, 0.07], [0.76, 0.82, 0.89]),
        (-60.0, 14.0, 7.2, 9.2, 25.0, [0.035, 0.048, 0.072], [0.13, 0.83, 0.94]),
        (-60.0, -24.0, 7.6, 9.4, 21.5, [0.045, 0.052, 0.07], [0.85, 0.44, 0.16]),
    ];
    for (x, z, w, d, h, base, win) in sky_specs {
        m.add_building(x, z, w, d, h, base, win);
        cols.push(Collider::Box { x, z, hx: w * 0.5 + 0.15, hz: d * 0.5 + 0.15 });
    }

    // 7. Boulevard Streetlamps
    let lamps: [(f32, f32, f32, f32); 16] = [
        (-6.6, -18.5, 1.3, 0.0),
        (6.6, -18.5, -1.3, 0.0),
        (-6.6, 18.5, 1.3, 0.0),
        (6.6, 18.5, -1.3, 0.0),
        (-18.5, -6.6, 0.0, 1.3),
        (-18.5, 6.6, 0.0, -1.3),
        (18.5, -6.6, 0.0, 1.3),
        (18.5, 6.6, 0.0, -1.3),
        (-42.5, -42.5, 1.1, 1.1),
        (42.5, -42.5, -1.1, 1.1),
        (-42.5, 42.5, 1.1, -1.1),
        (42.5, 42.5, -1.1, -1.1),
        (-24.0, -42.5, 0.0, -1.3),
        (24.0, -42.5, 0.0, -1.3),
        (-24.0, 42.5, 0.0, 1.3),
        (24.0, 42.5, 0.0, 1.3),
    ];
    for (x, z, adx, adz) in lamps {
        m.add_lamp(x, z, adx, adz);
    }

    // 8. Low-poly Coastal Pine Trees around parks & outer curbs
    let trees: [(f32, f32, f32); 20] = [
        (-31.5, 21.0, 1.05),
        (-31.5, 29.0, 0.92),
        (-20.0, 31.5, 1.15),
        (-16.5, 22.0, 0.88),
        (20.0, 31.5, 1.05),
        (31.5, 21.0, 0.95),
        (31.5, 29.5, 1.12),
        (16.8, 22.2, 0.9),
        (-39.0, -24.0, 1.1),
        (-39.0, -34.0, 0.95),
        (-20.0, -39.0, 1.02),
        (20.0, -39.0, 1.08),
        (39.0, -24.0, 0.96),
        (39.0, -34.0, 1.14),
        (-37.0, 16.0, 1.0),
        (37.0, 16.0, 1.0),
        (-16.0, -35.0, 0.85),
        (16.0, -35.0, 0.85),
        (-34.0, 38.0, 1.12),
        (34.0, 38.0, 1.04),
    ];
    for (x, z, s) in trees {
        m.add_tree(x, z, s);
    }

    (m, cols)
}

pub fn initial_cones() -> Vec<Cone> {
    let coords: [(f32, f32); 18] = [
        // Roundabout chicane line (fun to smash right after clicking DRIVE!)
        (-4.8, 12.2), (4.8, 12.2),
        (-4.8, -14.2), (4.8, -14.2),
        // Along North approach
        (-4.2, -23.5), (4.2, -23.5),
        // Along East approach
        (14.5, -4.4), (14.5, 4.4),
        // Along West approach
        (-14.5, -4.4), (-14.5, 4.4),
        // Along South approach
        (-4.2, 23.0), (4.2, 23.0),
        // Perimeter loop corner apexes
        (-43.8, -43.8), (43.8, -43.8),
        (-43.8, 43.8), (43.8, 43.8),
        // Extra drift cones on southern loop
        (-12.0, 44.2), (12.0, 44.2),
    ];
    coords
        .into_iter()
        .map(|(x, z)| Cone {
            x,
            y: 0.0,
            z,
            vx: 0.0,
            vy: 0.0,
            vz: 0.0,
            tilt: 0.0,
            tilt_vel: 0.0,
            yaw: 0.0,
            hit: false,
        })
        .collect()
}

pub fn initial_tokens() -> Vec<Token> {
    let coords: [(f32, f32); 10] = [
        (0.0, -48.5),
        (26.0, -48.5),
        (48.5, -24.0),
        (48.5, 0.0),
        (48.5, 24.0),
        (24.0, 48.5),
        (0.0, 48.5),
        (-24.0, 48.5),
        (-48.5, 18.0),
        (-48.5, -22.0),
    ];
    coords
        .into_iter()
        .enumerate()
        .map(|(i, (x, z))| Token {
            x,
            z,
            phase: i as f32 * 0.65,
            collected: false,
        })
        .collect()
}

pub struct WorldState {
    pub started: bool,
    pub reduced_motion: bool,
    pub time: f32,
    pub colliders: Vec<Collider>,

    // Car physics state
    pub car_pos: Vec3,
    pub car_vel: Vec3,
    pub car_yaw: f32,
    pub steer_visual: f32,
    pub wheel_spin: f32,
    pub chassis_pitch: f32,
    pub chassis_roll: f32,
    pub drifting: bool,
    pub boost_charge: f32,
    pub boost_active: bool,
    pub boost_timer: f32,
    pub speed_ms: f32,
    pub forward_speed: f32,
    pub gear: i32,
    pub throttle_input: f32,
    pub steer_input: f32,
    pub drift_input: bool,
    pub boost_input: bool,

    // Interactive world objects
    pub cones: Vec<Cone>,
    pub cones_hit: u32,
    pub tokens: Vec<Token>,
    pub tokens_collected: u32,
    pub active_district: i32,

    // Camera & juice
    pub camera_mode: i32, // 0 = Title Orbit, 1 = Chase, 2 = Overhead
    pub cam_pos: Vec3,
    pub cam_target: Vec3,
    pub cam_fov: f32,
    pub trauma: f32,
    pub title_angle: f32,

    // Particle pool
    pub particles: Vec<Particle>,
    pub particle_cursor: usize,
    pub rng_state: u32,

    // One-shot monotonic counters for Web Audio foley
    pub ev_token: u32,
    pub ev_cone: u32,
    pub ev_wall: u32,
}

impl WorldState {
    pub fn new(colliders: Vec<Collider>) -> Self {
        Self {
            started: false,
            reduced_motion: false,
            time: 0.0,
            colliders,

            car_pos: Vec3::new(0.0, 0.0, 18.0),
            car_vel: Vec3::new(0.0, 0.0, 0.0),
            car_yaw: 0.0,
            steer_visual: 0.0,
            wheel_spin: 0.0,
            chassis_pitch: 0.0,
            chassis_roll: 0.0,
            drifting: false,
            boost_charge: 1.0,
            boost_active: false,
            boost_timer: 0.0,
            speed_ms: 0.0,
            forward_speed: 0.0,
            gear: 0,
            throttle_input: 0.0,
            steer_input: 0.0,
            drift_input: false,
            boost_input: false,

            cones: initial_cones(),
            cones_hit: 0,
            tokens: initial_tokens(),
            tokens_collected: 0,
            active_district: -1,

            camera_mode: 0,
            cam_pos: Vec3::new(-7.5, 4.4, 24.5),
            cam_target: Vec3::new(-2.0, 1.3, 14.0),
            cam_fov: 54.0_f32.to_radians(),
            trauma: 0.0,
            title_angle: 0.58,

            particles: vec![Particle::default(); MAX_PARTICLES],
            particle_cursor: 0,
            rng_state: 0xC057_A1D5,

            ev_token: 0,
            ev_cone: 0,
            ev_wall: 0,
        }
    }

    #[inline]
    fn rand01(&mut self) -> f32 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = x;
        (x & 0x00FF_FFFF) as f32 / 16_777_215.0
    }

    fn spawn_particle(
        &mut self,
        x: f32,
        y: f32,
        z: f32,
        vx: f32,
        vy: f32,
        vz: f32,
        life: f32,
        col: [f32; 3],
        size: f32,
    ) {
        let i = self.particle_cursor;
        self.particle_cursor = (i + 1) % MAX_PARTICLES;
        self.particles[i] = Particle {
            x,
            y,
            z,
            vx,
            vy,
            vz,
            life,
            max_life: life,
            col,
            size,
        };
    }

    pub fn start_game(&mut self) {
        self.started = true;
        if self.camera_mode == 0 {
            self.camera_mode = 1;
        }
    }

    pub fn cycle_camera(&mut self) {
        if !self.started {
            self.start_game();
        }
        self.camera_mode = if self.camera_mode == 1 { 2 } else { 1 };
    }

    pub fn reset_car(&mut self) {
        self.car_pos = Vec3::new(0.0, 0.0, 18.0);
        self.car_vel = Vec3::new(0.0, 0.0, 0.0);
        self.car_yaw = 0.0;
        self.chassis_pitch = 0.0;
        self.chassis_roll = 0.0;
        self.boost_charge = 1.0;
        self.boost_timer = 0.0;
        self.boost_active = false;
        self.cones = initial_cones();
        self.cones_hit = 0;
        self.tokens = initial_tokens();
        self.tokens_collected = 0;
        self.trauma = 0.0;
    }

    pub fn teleport_to_district(&mut self, id: i32) {
        if let Some(d) = DISTRICTS.iter().find(|d| d.id as i32 == id) {
            self.started = true;
            if self.camera_mode == 0 {
                self.camera_mode = 1;
            }
            self.car_pos = Vec3::new(d.spawn_x, 0.0, d.spawn_z);
            self.car_vel = Vec3::new(0.0, 0.0, 0.0);
            self.car_yaw = d.spawn_yaw;
            self.chassis_pitch = 0.0;
            self.chassis_roll = 0.0;
            // Snap chase cam smoothly behind car for instant clarity
            let (sy, cy) = self.car_yaw.sin_cos();
            let fwd = Vec3::new(-sy, 0.0, -cy);
            self.cam_pos = self.car_pos.sub(fwd.scale(9.2)).add(Vec3::new(0.0, 4.3, 0.0));
            self.cam_target = self.car_pos.add(fwd.scale(3.0)).add(Vec3::new(0.0, 1.1, 0.0));
        }
    }

    pub fn step(&mut self, raw_dt: f32) {
        let dt = raw_dt.clamp(0.001, 0.05);
        self.time += dt;
        if self.time > 3600.0 {
            self.time -= 3600.0;
        }

        // Compute basis vectors for car (forward nose = -Z at yaw = 0)
        let (sy, cy) = self.car_yaw.sin_cos();
        let fwd = Vec3::new(-sy, 0.0, -cy);
        let right = Vec3::new(cy, 0.0, -sy);

        if self.started {
            let mut v_fwd = self.car_vel.dot(fwd);
            let mut v_lat = self.car_vel.dot(right);

            // Boost handling
            let wants_boost = self.boost_input && self.boost_charge > 0.08 && self.throttle_input > 0.1;
            if self.boost_timer > 0.0 {
                self.boost_timer = (self.boost_timer - dt).max(0.0);
                self.boost_active = true;
            } else if wants_boost {
                self.boost_active = true;
                self.boost_charge = (self.boost_charge - dt * 0.42).max(0.0);
            } else {
                self.boost_active = false;
                self.boost_charge = (self.boost_charge + dt * 0.10).min(1.0);
            }

            let accel = if self.boost_active { 38.0 } else { 22.5 };
            let max_fwd = if self.boost_active { 36.0 } else { 25.5 };
            let max_rev = -10.5;

            if self.throttle_input > 0.01 {
                v_fwd += self.throttle_input * accel * dt;
            } else if self.throttle_input < -0.01 {
                let mult = if v_fwd > 1.0 { 32.0 } else { 15.0 };
                v_fwd += self.throttle_input * mult * dt;
            } else {
                // Smooth engine coasting drag
                v_fwd *= (-1.85 * dt).exp();
            }
            v_fwd = v_fwd.clamp(max_rev, max_fwd);

            // Steering & drift physics
            let speed_abs = v_fwd.abs();
            let speed_factor = (speed_abs / 5.2).clamp(0.0, 1.0);
            let dir_sign = if v_fwd >= -0.3 { 1.0 } else { -1.0 };
            self.drifting = self.drift_input && speed_abs > 5.0;
            let turn_rate = if self.drifting { 2.75 } else { 2.15 };

            if speed_factor > 0.01 {
                self.car_yaw = wrap_angle(
                    self.car_yaw - self.steer_input * turn_rate * speed_factor * dir_sign * dt,
                );
            }

            // Recompute basis after steering yaw update
            let (sy2, cy2) = self.car_yaw.sin_cos();
            let fwd2 = Vec3::new(-sy2, 0.0, -cy2);
            let right2 = Vec3::new(cy2, 0.0, -sy2);

            // Lateral tire grip (lower during drift for juicy tail-out slides!)
            let lat_grip = if self.drifting { 1.95 } else { 7.8 };
            v_lat *= (-lat_grip * dt).exp();
            if self.drifting {
                v_lat += self.steer_input * (speed_abs * 0.22) * dt;
            }

            self.car_vel = fwd2.scale(v_fwd).add(right2.scale(v_lat));
            self.car_pos = self.car_pos.add(self.car_vel.scale(dt));

            // Collisions against island seawall boundary
            let mut hit_wall = false;
            if self.car_pos.x < -DRIVE_LIMIT {
                self.car_pos.x = -DRIVE_LIMIT;
                self.car_vel.x = self.car_vel.x.abs() * 0.42;
                hit_wall = true;
            } else if self.car_pos.x > DRIVE_LIMIT {
                self.car_pos.x = DRIVE_LIMIT;
                self.car_vel.x = -self.car_vel.x.abs() * 0.42;
                hit_wall = true;
            }
            if self.car_pos.z < -DRIVE_LIMIT {
                self.car_pos.z = -DRIVE_LIMIT;
                self.car_vel.z = self.car_vel.z.abs() * 0.42;
                hit_wall = true;
            } else if self.car_pos.z > DRIVE_LIMIT {
                self.car_pos.z = DRIVE_LIMIT;
                self.car_vel.z = -self.car_vel.z.abs() * 0.42;
                hit_wall = true;
            }

            // Collisions against city buildings & central monument (car radius = 1.45)
            let car_r = 1.45;
            for c in &self.colliders {
                match *c {
                    Collider::Circle { x, z, r } => {
                        let dx = self.car_pos.x - x;
                        let dz = self.car_pos.z - z;
                        let dist = (dx * dx + dz * dz).sqrt();
                        let min_d = r + car_r;
                        if dist < min_d && dist > 1e-4 {
                            let nx = dx / dist;
                            let nz = dz / dist;
                            self.car_pos.x = x + nx * min_d;
                            self.car_pos.z = z + nz * min_d;
                            let vn = self.car_vel.x * nx + self.car_vel.z * nz;
                            if vn < 0.0 {
                                self.car_vel.x -= 1.45 * vn * nx;
                                self.car_vel.z -= 1.45 * vn * nz;
                                if vn.abs() > 4.0 {
                                    hit_wall = true;
                                }
                            }
                        }
                    }
                    Collider::Box { x, z, hx, hz } => {
                        let cx = self.car_pos.x.clamp(x - hx, x + hx);
                        let cz = self.car_pos.z.clamp(z - hz, z + hz);
                        let dx = self.car_pos.x - cx;
                        let dz = self.car_pos.z - cz;
                        let dist2 = dx * dx + dz * dz;
                        if dist2 < car_r * car_r && dist2 > 1e-6 {
                            let dist = dist2.sqrt();
                            let nx = dx / dist;
                            let nz = dz / dist;
                            self.car_pos.x = cx + nx * car_r;
                            self.car_pos.z = cz + nz * car_r;
                            let vn = self.car_vel.x * nx + self.car_vel.z * nz;
                            if vn < 0.0 {
                                self.car_vel.x -= 1.42 * vn * nx;
                                self.car_vel.z -= 1.42 * vn * nz;
                                if vn.abs() > 4.0 {
                                    hit_wall = true;
                                }
                            }
                        }
                    }
                }
            }

            if hit_wall {
                self.trauma = (self.trauma + 0.36).min(0.85);
                self.ev_wall = self.ev_wall.wrapping_add(1);
                for _ in 0..8 {
                    let vx = (self.rand01() - 0.5) * 6.0;
                    let vy = 2.5 + self.rand01() * 3.0;
                    let vz = (self.rand01() - 0.5) * 6.0;
                    self.spawn_particle(
                        self.car_pos.x,
                        0.65,
                        self.car_pos.z,
                        vx,
                        vy,
                        vz,
                        0.45,
                        [0.98, 0.62, 0.24],
                        1.4,
                    );
                }
            }

            self.forward_speed = v_fwd;
            self.speed_ms = self.car_vel.length();
            self.wheel_spin -= v_fwd * dt / 0.38;
            self.steer_visual = damp(self.steer_visual, self.steer_input * 0.44, 12.0, dt);

            // Dynamic body roll & pitch suspension feel
            let target_pitch = -self.throttle_input * 0.038;
            let target_roll = self.steer_input * (speed_abs / 22.0).clamp(0.0, 1.0) * 0.068;
            self.chassis_pitch = damp(self.chassis_pitch, target_pitch, 9.0, dt);
            self.chassis_roll = damp(self.chassis_roll, target_roll, 9.0, dt);

            // Automatic transmission gear readout
            self.gear = if v_fwd < -0.6 {
                -1
            } else if self.speed_ms < 0.7 {
                0
            } else if self.speed_ms < 6.2 {
                1
            } else if self.speed_ms < 11.8 {
                2
            } else if self.speed_ms < 17.6 {
                3
            } else if self.speed_ms < 23.0 {
                4
            } else {
                5
            };

            // Drift tire smoke & boost exhaust flame particles
            if (self.drifting || v_lat.abs() > 3.6) && self.speed_ms > 4.0 {
                for side in [-0.95_f32, 0.95_f32] {
                    let wp = self
                        .car_pos
                        .sub(fwd2.scale(1.4))
                        .add(right2.scale(side));
                    let jx = (self.rand01() - 0.5) * 1.1;
                    let jy = 0.6 + self.rand01() * 0.7;
                    let jz = (self.rand01() - 0.5) * 1.1;
                    self.spawn_particle(
                        wp.x,
                        0.18,
                        wp.z,
                        jx,
                        jy,
                        jz,
                        0.55,
                        [0.62, 0.72, 0.80],
                        1.8,
                    );
                }
            }
            if self.boost_active {
                for side in [-0.42_f32, 0.42_f32] {
                    let ep = self
                        .car_pos
                        .sub(fwd2.scale(2.25))
                        .add(right2.scale(side));
                    let ex = -fwd2.x * 5.5 + (self.rand01() - 0.5) * 1.2;
                    let ey = 0.2 + self.rand01() * 0.4;
                    let ez = -fwd2.z * 5.5 + (self.rand01() - 0.5) * 1.2;
                    self.spawn_particle(
                        ep.x,
                        0.42,
                        ep.z,
                        ex,
                        ey,
                        ez,
                        0.28,
                        [0.18, 0.88, 1.0],
                        1.5,
                    );
                }
            }
        } else {
            self.steer_visual = damp(self.steer_visual, 0.0, 6.0, dt);
            self.title_angle += dt * (if self.reduced_motion { 0.0 } else { 0.16 });
        }

        // Update knockable traffic cones
        let mut cone_bursts: Vec<(f32, f32)> = Vec::new();
        for cone in &mut self.cones {
            let dx = cone.x - self.car_pos.x;
            let dz = cone.z - self.car_pos.z;
            let d2 = dx * dx + dz * dz;
            if d2 < 2.35 * 2.35 && self.speed_ms > 0.8 {
                let d = d2.sqrt().max(0.05);
                let nx = dx / d;
                let nz = dz / d;
                let impact = self.speed_ms * 1.15 + 4.5;
                cone.vx = nx * impact + self.car_vel.x * 0.6;
                cone.vz = nz * impact + self.car_vel.z * 0.6;
                cone.vy = 3.2 + (self.speed_ms * 0.16).min(3.5);
                cone.tilt_vel = 9.0;
                if !cone.hit {
                    cone.hit = true;
                    self.cones_hit += 1;
                }
                self.trauma = (self.trauma + 0.14).min(0.8);
                self.ev_cone = self.ev_cone.wrapping_add(1);
                cone_bursts.push((cone.x, cone.z));
            }
            if cone.y > 0.0 || cone.vy > 0.01 || cone.vx.abs() > 0.05 || cone.vz.abs() > 0.05 {
                cone.x += cone.vx * dt;
                cone.y += cone.vy * dt;
                cone.z += cone.vz * dt;
                cone.vy -= 14.5 * dt;
                cone.vx *= (-2.8 * dt).exp();
                cone.vz *= (-2.8 * dt).exp();
                cone.tilt = (cone.tilt + cone.tilt_vel * dt).clamp(0.0, 1.42);
                cone.tilt_vel *= (-1.8 * dt).exp();
                if cone.y <= 0.0 {
                    cone.y = 0.0;
                    if cone.vy < -1.0 {
                        cone.vy = -cone.vy * 0.32;
                    } else {
                        cone.vy = 0.0;
                    }
                }
                cone.x = cone.x.clamp(-DRIVE_LIMIT, DRIVE_LIMIT);
                cone.z = cone.z.clamp(-DRIVE_LIMIT, DRIVE_LIMIT);
            }
        }
        for (cx, cz) in cone_bursts {
            for _ in 0..6 {
                let vx = (self.rand01() - 0.5) * 4.5;
                let vy = 1.8 + self.rand01() * 2.5;
                let vz = (self.rand01() - 0.5) * 4.5;
                self.spawn_particle(
                    cx,
                    0.45,
                    cz,
                    vx,
                    vy,
                    vz,
                    0.42,
                    [0.95, 0.45, 0.14],
                    1.3,
                );
            }
        }

        // Collectible boost tokens
        let mut token_bursts: Vec<(f32, f32)> = Vec::new();
        for tok in &mut self.tokens {
            if tok.collected {
                continue;
            }
            let dx = tok.x - self.car_pos.x;
            let dz = tok.z - self.car_pos.z;
            if dx * dx + dz * dz < 2.8 * 2.8 {
                tok.collected = true;
                self.tokens_collected += 1;
                self.boost_charge = 1.0;
                self.boost_timer = 1.25;
                self.trauma = (self.trauma + 0.18).min(0.8);
                self.ev_token = self.ev_token.wrapping_add(1);
                token_bursts.push((tok.x, tok.z));
            }
        }
        for (tx, tz) in token_bursts {
            for _ in 0..14 {
                let a = self.rand01() * 2.0 * PI;
                let spd = 2.0 + self.rand01() * 4.5;
                let vy = 1.4 + self.rand01() * 2.8;
                let col = if self.rand01() > 0.4 {
                    [0.13, 0.85, 0.96]
                } else {
                    [0.92, 0.54, 0.20]
                };
                self.spawn_particle(
                    tx,
                    1.15,
                    tz,
                    a.cos() * spd,
                    vy,
                    a.sin() * spd,
                    0.65,
                    col,
                    1.8,
                );
            }
        }

        // Update particles
        for p in &mut self.particles {
            if p.life > 0.0 {
                p.life = (p.life - dt).max(0.0);
                p.x += p.vx * dt;
                p.y += p.vy * dt;
                p.z += p.vz * dt;
                p.vy -= 1.2 * dt;
                p.vx *= (-1.5 * dt).exp();
                p.vz *= (-1.5 * dt).exp();
                if p.y < 0.05 {
                    p.y = 0.05;
                }
            }
        }

        // Check active drive-in district pad
        let mut active = -1;
        let mut best_d = PAD_RADIUS;
        for d in &DISTRICTS {
            let dx = self.car_pos.x - d.pad_x;
            let dz = self.car_pos.z - d.pad_z;
            let dist = (dx * dx + dz * dz).sqrt();
            if dist < best_d {
                best_d = dist;
                active = d.id as i32;
            }
        }
        self.active_district = active;

        // Trauma decay (squared shake feels crisp & grounded per game-feel skill)
        self.trauma = (self.trauma - dt * 1.9).max(0.0);

        // Update camera
        let (csy, ccy) = self.car_yaw.sin_cos();
        let cfwd = Vec3::new(-csy, 0.0, -ccy);

        match self.camera_mode {
            0 => {
                // Cinematic title orbit showcasing coupe, RK monument, and sunset skyline
                let ang = 0.48 + self.title_angle.sin() * 0.28;
                let dist = 10.6;
                let target_eye = Vec3::new(
                    self.car_pos.x + ang.sin() * dist + 1.8,
                    4.1,
                    self.car_pos.z + ang.cos() * dist,
                );
                let target_look = Vec3::new(self.car_pos.x - 1.6, 1.35, self.car_pos.z - 5.2);
                self.cam_pos = damp_vec3(self.cam_pos, target_eye, 4.5, dt);
                self.cam_target = damp_vec3(self.cam_target, target_look, 4.5, dt);
                self.cam_fov = damp(self.cam_fov, 52.0_f32.to_radians(), 4.5, dt);
            }
            1 => {
                // GTA-style spring chase cam with speed FOV boost
                let back_dist = 8.4 + (self.speed_ms * 0.085);
                let height = 3.85 + (self.speed_ms * 0.025);
                let desired_eye = self
                    .car_pos
                    .sub(cfwd.scale(back_dist))
                    .add(Vec3::new(0.0, height, 0.0));
                let desired_look = self
                    .car_pos
                    .add(cfwd.scale(4.6))
                    .add(Vec3::new(0.0, 1.05, 0.0));
                self.cam_pos = damp_vec3(self.cam_pos, desired_eye, 7.2, dt);
                self.cam_target = damp_vec3(self.cam_target, desired_look, 9.5, dt);
                let fov_deg = 54.0 + (self.speed_ms / 34.0).clamp(0.0, 1.0) * 10.5
                    + if self.boost_active { 4.5 } else { 0.0 };
                self.cam_fov = damp(self.cam_fov, fov_deg.to_radians(), 6.0, dt);
            }
            _ => {
                // High tactical overhead camera
                let desired_eye = self.car_pos.add(Vec3::new(0.0, 29.0, 16.5));
                let desired_look = self.car_pos.add(Vec3::new(0.0, 0.5, -1.5));
                self.cam_pos = damp_vec3(self.cam_pos, desired_eye, 6.2, dt);
                self.cam_target = damp_vec3(self.cam_target, desired_look, 8.0, dt);
                self.cam_fov = damp(self.cam_fov, 50.0_f32.to_radians(), 5.0, dt);
            }
        }
    }

    pub fn shake_offset(&self) -> Vec3 {
        if self.reduced_motion || self.trauma <= 0.001 {
            return Vec3::new(0.0, 0.0, 0.0);
        }
        let s = self.trauma * self.trauma * 0.42;
        Vec3::new(
            (self.time * 47.0).sin() * s,
            (self.time * 61.0).cos() * s * 0.6,
            (self.time * 39.0).sin() * s * 0.5,
        )
    }
}
