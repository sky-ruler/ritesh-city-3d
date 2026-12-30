//! Bistupur Contractors Area (DAV Public School, Bistupur) — exact single-district
//! physics, solid OBB/Circle collisions, 4-wheel slope suspension, camera wall raycast,
//! road-following AI traffic, boost crystals, cones, and particles.

use std::f32::consts::PI;

use crate::collision::{ray_cast_obbs, resolve_circle_circle, resolve_circle_obb, Colliders};
use crate::focus::{BridgeDeck, RoadPath, ROAD_Y_OFF};
use crate::math::{damp, damp_vec3, wrap_angle, Vec3};
use crate::terrain::Terrain;

pub const WORLD_MIN_X: f32 = -3216.0;
pub const WORLD_MAX_X: f32 = -2144.0;
pub const WORLD_MIN_Z: f32 = 289.0;
pub const WORLD_MAX_Z: f32 = 1361.0;

// Exact spawn directly on real Road No. 4 asphalt outside DAV Bistupur Gate facing +Z local
pub const SPAWN_X: f32 = -2693.24;
pub const SPAWN_Z: f32 = 751.58;
pub const SPAWN_YAW: f32 = 3.3066;

pub const PAD_RADIUS: f32 = 11.5;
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

/// Six portfolio/landmark anchors inside the exact 1.1 km Bistupur Contractors Area.
pub const DISTRICTS: [DistrictDef; NUM_DISTRICTS] = [
    // 0: DAV Public School Gate (Cyan #22D3EE)
    DistrictDef {
        id: 0,
        pad_x: -2693.2,
        pad_z: 751.6,
        arch_x: -2691.9,
        arch_z: 759.6,
        arch_yaw: 0.165,
        spawn_x: -2693.24,
        spawn_z: 751.58,
        spawn_yaw: 3.3066,
        accent: [0.13, 0.83, 0.94],
    },
    // 1: DAV Heritage Rotunda & Stage (Warm Copper #D97736)
    DistrictDef {
        id: 1,
        pad_x: -2668.0,
        pad_z: 824.0,
        arch_x: -2668.0,
        arch_z: 824.0,
        arch_yaw: 0.165,
        spawn_x: -2672.0,
        spawn_z: 798.0,
        spawn_yaw: 3.3066,
        accent: [0.85, 0.44, 0.16],
    },
    // 2: Inner Circle Road (Emerald #10B981) — exact snapped road centerline
    DistrictDef {
        id: 2,
        pad_x: -2507.2,
        pad_z: 614.4,
        arch_x: -2507.2,
        arch_z: 614.4,
        arch_yaw: -1.547,
        spawn_x: -2507.2,
        spawn_z: 614.4,
        spawn_yaw: -1.547,
        accent: [0.06, 0.73, 0.51],
    },
    // 3: Kharkai Link Road (Silver #CBD5E1) — exact snapped road centerline
    DistrictDef {
        id: 3,
        pad_x: -2927.8,
        pad_z: 570.9,
        arch_x: -2927.8,
        arch_z: 570.9,
        arch_yaw: 1.513,
        spawn_x: -2927.8,
        spawn_z: 570.9,
        spawn_yaw: 1.513,
        accent: [0.76, 0.82, 0.89],
    },
    // 4: P&M Hi-Tech Mall Road (Warm Amber) — exact snapped road centerline
    DistrictDef {
        id: 4,
        pad_x: -2751.8,
        pad_z: 1214.6,
        arch_x: -2751.8,
        arch_z: 1214.6,
        arch_yaw: -2.622,
        spawn_x: -2751.8,
        spawn_z: 1214.6,
        spawn_yaw: -2.622,
        accent: [0.92, 0.56, 0.26],
    },
    // 5: TMH North / Outer Circle (Ice Cyan) — exact snapped road centerline
    DistrictDef {
        id: 5,
        pad_x: -2427.9,
        pad_z: 538.2,
        arch_x: -2427.9,
        arch_z: 538.2,
        arch_yaw: -1.453,
        spawn_x: -2427.9,
        spawn_z: 538.2,
        spawn_yaw: -1.453,
        accent: [0.22, 0.74, 0.97],
    },
];

pub const RVS_DISTRICTS: [DistrictDef; NUM_DISTRICTS] = [
    // 0: RVS Academy Dimna Rd Gate (Cyan #22D3EE)
    DistrictDef {
        id: 0,
        pad_x: 3022.7,
        pad_z: -4326.9,
        arch_x: 3025.6,
        arch_z: -4337.7,
        arch_yaw: -0.262,
        spawn_x: 3022.66,
        spawn_z: -4326.93,
        spawn_yaw: -0.262,
        accent: [0.13, 0.83, 0.94],
    },
    // 1: RVS Academy Courtyard (Warm Copper #D97736)
    DistrictDef {
        id: 1,
        pad_x: 3048.4,
        pad_z: -4403.7,
        arch_x: 3048.4,
        arch_z: -4403.7,
        arch_yaw: 2.8796,
        spawn_x: 3048.41,
        spawn_z: -4403.68,
        spawn_yaw: 2.8796,
        accent: [0.85, 0.44, 0.16],
    },
    // 2: Mango Bridge over Subarnarekha River (Emerald #10B981)
    DistrictDef {
        id: 2,
        pad_x: 894.9,
        pad_z: -1568.2,
        arch_x: 860.8,
        arch_z: -1469.6,
        arch_yaw: 2.8505,
        spawn_x: 894.85,
        spawn_z: -1568.15,
        spawn_yaw: 2.8505,
        accent: [0.06, 0.73, 0.51],
    },
    // 3: Mango Chowk / Market (Silver #CBD5E1)
    DistrictDef {
        id: 3,
        pad_x: 916.9,
        pad_z: -2638.7,
        arch_x: 916.9,
        arch_z: -2638.7,
        arch_yaw: 0.3032,
        spawn_x: 916.89,
        spawn_z: -2638.69,
        spawn_yaw: 0.3032,
        accent: [0.76, 0.82, 0.89],
    },
    // 4: Dimna Rd / MGM Hospital & NH-33 (Warm Amber)
    DistrictDef {
        id: 4,
        pad_x: 2873.8,
        pad_z: -3713.6,
        arch_x: 2873.8,
        arch_z: -3713.6,
        arch_yaw: -1.9570,
        spawn_x: 2873.75,
        spawn_z: -3713.59,
        spawn_yaw: -1.9570,
        accent: [0.92, 0.56, 0.26],
    },
    // 5: Dimna Lake & Dam (Ice Cyan)
    DistrictDef {
        id: 5,
        pad_x: 4758.6,
        pad_z: -5814.7,
        arch_x: 4758.6,
        arch_z: -5814.7,
        arch_yaw: 1.1255,
        spawn_x: 4758.58,
        spawn_z: -5814.65,
        spawn_yaw: 1.1255,
        accent: [0.22, 0.74, 0.97],
    },
];

pub fn zone_districts(zone_id: i32) -> &'static [DistrictDef; NUM_DISTRICTS] {
    if zone_id == 1 { &RVS_DISTRICTS } else { &DISTRICTS }
}

pub fn zone_bounds(zone_id: i32) -> (f32, f32, f32, f32) {
    if zone_id == 1 {
        (420.0, 4988.0, -6300.0, -1220.0)
    } else {
        (WORLD_MIN_X, WORLD_MAX_X, WORLD_MIN_Z, WORLD_MAX_Z)
    }
}

/// Kept for module compatibility (no longer used by focus baker).
#[allow(dead_code)]
pub const SAFE_ZONES: [(f32, f32); 1] = [(SPAWN_X, SPAWN_Z)];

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
pub struct TrafficCar {
    pub path_idx: usize,
    pub seg_idx: usize,
    pub t: f32,
    pub dir: i32,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub speed: f32,
    pub color_idx: usize,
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
            y: -20.0,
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

pub fn initial_cones() -> Vec<Cone> {
    initial_cones_for_zone(0)
}

pub fn initial_cones_for_zone(zone_id: i32) -> Vec<Cone> {
    let coords: [(f32, f32); 6] = if zone_id == 1 {
        [
            (3015.0, -4330.0),
            (3031.0, -4326.0),
            (3024.0, -4348.0),
            (3032.0, -4362.0),
            (3045.0, -4374.0),
            (3038.0, -4390.0),
        ]
    } else {
        [
            (-2701.0, 755.5),
            (-2684.5, 753.0),
            (-2692.0, 774.0),
            (-2679.0, 792.0),
            (-2656.0, 798.0),
            (-2675.0, 810.0),
        ]
    };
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
            hit: false,
        })
        .collect()
}

pub fn initial_tokens() -> Vec<Token> {
    initial_tokens_for_zone(0)
}

pub fn initial_tokens_for_zone(zone_id: i32) -> Vec<Token> {
    let coords: [(f32, f32); 8] = if zone_id == 1 {
        [
            (3025.0, -4346.0), // Inside RVS Dimna Rd Gate
            (3042.7, -4382.4), // RVS Courtyard
            (3050.0, -4418.0), // Rear basketball court
            (2836.7, -4380.7), // West Mango St
            (3195.4, -4373.9), // East Mango St
            (3005.9, -4457.5), // North Siroman Rd
            (3038.9, -4121.9), // Dimna Rd South
            (3068.0, -4396.0), // Near RVS East Wing
        ]
    } else {
        [
            (-2689.5, 773.0),
            (-2668.0, 822.0),
            (-2656.0, 804.0),
            (-2606.0, 780.0),
            (-2792.0, 795.0),
            (-2507.2, 614.4),
            (-2927.8, 570.9),
            (-2751.8, 1214.6),
        ]
    };
    coords
        .into_iter()
        .enumerate()
        .map(|(i, (x, z))| Token {
            x,
            z,
            phase: i as f32 * 0.72,
            collected: false,
        })
        .collect()
}

pub fn init_road_traffic(paths: &[RoadPath]) -> Vec<TrafficCar> {
    let mut out = Vec::new();
    let long_paths: Vec<usize> = paths
        .iter()
        .enumerate()
        .filter(|(_, p)| p.pts.len() >= 4 && p.cls <= 3)
        .map(|(i, _)| i)
        .collect();
    if long_paths.is_empty() {
        return out;
    }
    let count = 10usize.min(long_paths.len());
    for i in 0..count {
        let pi = long_paths[(i * 7) % long_paths.len()];
        let pts = &paths[pi].pts;
        let seg = i % (pts.len() - 1);
        let dir = if i % 2 == 0 { 1 } else { -1 };
        let (ax, az) = pts[seg];
        let (bx, bz) = pts[seg + 1];
        let dx = bx - ax;
        let dz = bz - az;
        let yaw = (-dx * dir as f32).atan2(-dz * dir as f32);
        out.push(TrafficCar {
            path_idx: pi,
            seg_idx: seg,
            t: 0.25,
            dir,
            x: ax,
            z: az,
            yaw,
            speed: 7.0 + (i % 4) as f32 * 1.6,
            color_idx: i % 3,
        });
    }
    out
}

pub struct WorldState {
    pub active_zone: i32,
    pub started: bool,
    pub reduced_motion: bool,
    pub time: f32,
    pub mood: i32, // 0 = Golden Daylight, 1 = Coastal Dusk, 2 = Vice City Sunset, 3 = Midnight Neon

    // Car physics state
    pub car_pos: Vec3,
    pub car_vel: Vec3,
    pub car_yaw: f32,
    pub steer_visual: f32,
    pub wheel_spin: f32,
    pub chassis_pitch: f32,
    pub chassis_roll: f32,
    pub ground_pitch: f32,
    pub ground_roll: f32,
    pub drifting: bool,
    pub boost_charge: f32,
    pub boost_active: bool,
    pub boost_timer: f32,
    pub speed_ms: f32,
    pub gear: i32,
    pub throttle_input: f32,
    pub steer_input: f32,
    pub drift_input: bool,
    pub boost_input: bool,
    pub headlights_on: bool,

    // Interactive world objects
    pub cones: Vec<Cone>,
    pub cones_hit: u32,
    pub tokens: Vec<Token>,
    pub tokens_collected: u32,
    pub traffic: Vec<TrafficCar>,
    pub active_district: i32,
    pub gps_target: Option<(f32, f32)>,

    // Camera & juice
    pub camera_mode: i32, // 0 = Title Orbit, 1 = Chase, 2 = Overhead
    pub cam_pos: Vec3,
    pub cam_target: Vec3,
    pub cam_fov: f32,
    pub trauma: f32,
    pub title_angle: f32,

    // Particles
    pub particles: Vec<Particle>,
    pub particle_cursor: usize,
    pub rng_state: u32,

    // One-shot audio/haptic event counters
    pub ev_token: u32,
    pub ev_cone: u32,
    pub ev_wall: u32,
}

impl WorldState {
    pub fn new() -> Self {
        let (sy, cy) = SPAWN_YAW.sin_cos();
        let fwd = Vec3::new(-sy, 0.0, -cy);
        let start_pos = Vec3::new(SPAWN_X, 0.87, SPAWN_Z);
        Self {
            active_zone: 0,
            started: false,
            reduced_motion: false,
            time: 0.0,
            mood: 0,

            car_pos: start_pos,
            car_vel: Vec3::new(0.0, 0.0, 0.0),
            car_yaw: SPAWN_YAW,
            steer_visual: 0.0,
            wheel_spin: 0.0,
            chassis_pitch: 0.0,
            chassis_roll: 0.0,
            ground_pitch: 0.0,
            ground_roll: 0.0,
            drifting: false,
            boost_charge: 1.0,
            boost_active: false,
            boost_timer: 0.0,
            speed_ms: 0.0,
            gear: 0,
            throttle_input: 0.0,
            steer_input: 0.0,
            drift_input: false,
            boost_input: false,
            headlights_on: true,

            cones: initial_cones(),
            cones_hit: 0,
            tokens: initial_tokens(),
            tokens_collected: 0,
            traffic: Vec::new(),
            active_district: 0,
            gps_target: None,

            camera_mode: 0,
            // Title camera stands slightly angled off Road No. 4 showing car + DAV BISTUPUR Gate!
            cam_pos: start_pos.sub(fwd.scale(10.5)).add(Vec3::new(4.2, 4.0, 0.0)),
            cam_target: start_pos.add(fwd.scale(9.0)).add(Vec3::new(0.0, 2.2, 0.0)),
            cam_fov: 54.0_f32.to_radians(),
            trauma: 0.0,
            title_angle: 0.35,

            particles: vec![Particle::default(); MAX_PARTICLES],
            particle_cursor: 0,
            rng_state: 0x05A1_C177,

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

    fn spawn_particle(&mut self, x: f32, y: f32, z: f32, vx: f32, vy: f32, vz: f32, life: f32, col: [f32; 3], size: f32) {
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

    pub fn cycle_mood(&mut self) {
        self.mood = (self.mood + 1) % 4;
    }

    pub fn set_zone(&mut self, zone_id: i32) {
        self.active_zone = if zone_id == 1 { 1 } else { 0 };
        let d0 = &zone_districts(self.active_zone)[0];
        self.teleport_to_xz(d0.spawn_x, d0.spawn_z, d0.spawn_yaw);
        self.cones = initial_cones_for_zone(self.active_zone);
        self.cones_hit = 0;
        self.tokens = initial_tokens_for_zone(self.active_zone);
        self.tokens_collected = 0;
        self.boost_charge = 1.0;
        self.trauma = 0.0;
        self.gps_target = None;
    }

    pub fn reset_car(&mut self) {
        self.set_zone(self.active_zone);
    }

    pub fn teleport_to_district(&mut self, id: i32) {
        if let Some(d) = zone_districts(self.active_zone).iter().find(|d| d.id as i32 == id) {
            self.teleport_to_xz(d.spawn_x, d.spawn_z, d.spawn_yaw);
        }
    }

    pub fn teleport_to_xz(&mut self, x: f32, z: f32, yaw: f32) {
        self.started = true;
        if self.camera_mode == 0 {
            self.camera_mode = 1;
        }
        let (min_x, max_x, min_z, max_z) = zone_bounds(self.active_zone);
        self.car_pos = Vec3::new(x.clamp(min_x, max_x), self.car_pos.y, z.clamp(min_z, max_z));
        self.car_vel = Vec3::new(0.0, 0.0, 0.0);
        self.car_yaw = yaw;
        self.chassis_pitch = 0.0;
        self.chassis_roll = 0.0;
        self.ground_pitch = 0.0;
        self.ground_roll = 0.0;
        let (sy, cy) = yaw.sin_cos();
        let fwd = Vec3::new(-sy, 0.0, -cy);
        self.cam_pos = self.car_pos.sub(fwd.scale(9.6)).add(Vec3::new(0.0, 4.1, 0.0));
        self.cam_target = self.car_pos.add(fwd.scale(4.5)).add(Vec3::new(0.0, 1.15, 0.0));
    }

    pub fn seat_on_terrain(&mut self, terrain: &Terrain, bridges: &[BridgeDeck]) {
        let g = self.sample_ground(terrain, bridges);
        self.car_pos.y = g.0;
        self.ground_pitch = g.1;
        self.ground_roll = g.2;
    }

    #[inline]
    fn road_or_bridge_h(x: f32, z: f32, terrain: &Terrain, bridges: &[BridgeDeck]) -> f32 {
        let mut h = terrain.height_at(x, z) + ROAD_Y_OFF - 0.005;
        for b in bridges {
            if let Some(by) = b.sample(x, z) {
                if by - 0.005 > h {
                    h = by - 0.005;
                }
            }
        }
        h
    }

    /// 4-wheel exact ground/bridge sampling: returns `(center_y, pitch, roll)`.
    fn sample_ground(&self, terrain: &Terrain, bridges: &[BridgeDeck]) -> (f32, f32, f32) {
        let (sy, cy) = self.car_yaw.sin_cos();
        let fwd_x = -sy;
        let fwd_z = -cy;
        let right_x = cy;
        let right_z = -sy;

        let half_l = 1.36_f32;
        let half_w = 1.04_f32;
        let px = self.car_pos.x;
        let pz = self.car_pos.z;

        let h_fl = Self::road_or_bridge_h(px + fwd_x * half_l - right_x * half_w, pz + fwd_z * half_l - right_z * half_w, terrain, bridges);
        let h_fr = Self::road_or_bridge_h(px + fwd_x * half_l + right_x * half_w, pz + fwd_z * half_l + right_z * half_w, terrain, bridges);
        let h_rl = Self::road_or_bridge_h(px - fwd_x * half_l - right_x * half_w, pz - fwd_z * half_l - right_z * half_w, terrain, bridges);
        let h_rr = Self::road_or_bridge_h(px - fwd_x * half_l + right_x * half_w, pz - fwd_z * half_l + right_z * half_w, terrain, bridges);

        let avg = (h_fl + h_fr + h_rl + h_rr) * 0.25;
        let front = (h_fl + h_fr) * 0.5;
        let rear = (h_rl + h_rr) * 0.5;
        let left = (h_fl + h_rl) * 0.5;
        let right = (h_fr + h_rr) * 0.5;

        // Positive rotation_x tilts -Z nose UP when front > rear
        let pitch = ((front - rear) / (half_l * 2.0)).atan().clamp(-0.28, 0.28);
        // Positive rotation_z tilts +X right side UP when right > left
        let roll = ((right - left) / (half_w * 2.0)).atan().clamp(-0.24, 0.24);
        (avg, pitch, roll)
    }

    pub fn step(&mut self, raw_dt: f32, colliders: &Colliders, terrain: &Terrain, paths: &[RoadPath], bridges: &[BridgeDeck]) {
        let dt = raw_dt.clamp(0.001, 0.05);
        self.time += dt;
        if self.time > 3600.0 {
            self.time -= 3600.0;
        }

        if self.started {
            // Substep fast movement so boosted cars can NEVER tunnel through thin walls
            let substeps = if dt > 0.02 { 3 } else { 2 };
            let sdt = dt / substeps as f32;
            let mut hit_wall = false;
            let mut max_impact = 0.0_f32;
            let mut v_fwd_last = 0.0_f32;
            let mut v_lat_last = 0.0_f32;

            for _ in 0..substeps {
                let (sy, cy) = self.car_yaw.sin_cos();
                let fwd = Vec3::new(-sy, 0.0, -cy);
                let right = Vec3::new(cy, 0.0, -sy);

                let mut v_fwd = self.car_vel.dot(fwd);
                let mut v_lat = self.car_vel.dot(right);

                let wants_boost = self.boost_input && self.boost_charge > 0.06 && self.throttle_input > 0.1;
                if self.boost_timer > 0.0 {
                    self.boost_timer = (self.boost_timer - sdt).max(0.0);
                    self.boost_active = true;
                } else if wants_boost {
                    self.boost_active = true;
                    self.boost_charge = (self.boost_charge - sdt * 0.34).max(0.0);
                } else {
                    self.boost_active = false;
                    self.boost_charge = (self.boost_charge + sdt * 0.12).min(1.0);
                }

                // Tuned for crisp 1.1 km neighborhood driving (feels tight & controllable in streets!)
                let accel = if self.boost_active { 42.0 } else { 24.0 };
                let max_fwd = if self.boost_active { 46.0 } else { 30.0 };
                let max_rev = -12.0;

                if self.throttle_input > 0.01 {
                    v_fwd += self.throttle_input * accel * sdt;
                } else if self.throttle_input < -0.01 {
                    let mult = if v_fwd > 1.0 { 38.0 } else { 15.0 };
                    v_fwd += self.throttle_input * mult * sdt;
                } else {
                    v_fwd *= (-2.1 * sdt).exp();
                }
                v_fwd = v_fwd.clamp(max_rev, max_fwd);

                let speed_abs = v_fwd.abs();
                let speed_factor = (speed_abs / 4.8).clamp(0.0, 1.0);
                let dir_sign = if v_fwd >= -0.3 { 1.0 } else { -1.0 };
                self.drifting = self.drift_input && speed_abs > 5.5;
                let turn_rate = if self.drifting { 2.75 } else { 2.15 };
                if speed_factor > 0.01 {
                    self.car_yaw = wrap_angle(self.car_yaw - self.steer_input * turn_rate * speed_factor * dir_sign * sdt);
                }

                let (sy2, cy2) = self.car_yaw.sin_cos();
                let fwd2 = Vec3::new(-sy2, 0.0, -cy2);
                let right2 = Vec3::new(cy2, 0.0, -sy2);

                let lat_grip = if self.drifting { 2.1 } else { 8.4 };
                v_lat *= (-lat_grip * sdt).exp();
                if self.drifting {
                    v_lat += self.steer_input * (speed_abs * 0.18) * sdt;
                }

                self.car_vel = fwd2.scale(v_fwd).add(right2.scale(v_lat));
                self.car_pos.x += self.car_vel.x * sdt;
                self.car_pos.z += self.car_vel.z * sdt;

                // District bounds clamp
                let (min_x, max_x, min_z, max_z) = zone_bounds(self.active_zone);
                if self.car_pos.x < min_x {
                    self.car_pos.x = min_x;
                    self.car_vel.x = self.car_vel.x.abs() * 0.35;
                    hit_wall = true;
                } else if self.car_pos.x > max_x {
                    self.car_pos.x = max_x;
                    self.car_vel.x = -self.car_vel.x.abs() * 0.35;
                    hit_wall = true;
                }
                if self.car_pos.z < min_z {
                    self.car_pos.z = min_z;
                    self.car_vel.z = self.car_vel.z.abs() * 0.35;
                    hit_wall = true;
                } else if self.car_pos.z > max_z {
                    self.car_pos.z = max_z;
                    self.car_vel.z = -self.car_vel.z.abs() * 0.35;
                    hit_wall = true;
                }

                // 3-iteration solid collision resolution against ALL OBB buildings/walls/buses & Circle trees/poles!
                let car_r = 1.48_f32;
                for _iter in 0..3 {
                    let mut any = false;
                    for b in &colliders.obbs {
                        if let Some(imp) = resolve_circle_obb(
                            &mut self.car_pos.x,
                            &mut self.car_pos.z,
                            &mut self.car_vel.x,
                            &mut self.car_vel.z,
                            car_r,
                            b,
                        ) {
                            any = true;
                            if imp > max_impact {
                                max_impact = imp;
                            }
                            if imp > 3.5 {
                                hit_wall = true;
                            }
                        }
                    }
                    for c in &colliders.circles {
                        if let Some(imp) = resolve_circle_circle(
                            &mut self.car_pos.x,
                            &mut self.car_pos.z,
                            &mut self.car_vel.x,
                            &mut self.car_vel.z,
                            car_r,
                            c,
                        ) {
                            any = true;
                            if imp > max_impact {
                                max_impact = imp;
                            }
                            if imp > 3.5 {
                                hit_wall = true;
                            }
                        }
                    }
                    if !any {
                        break;
                    }
                }

                v_fwd_last = self.car_vel.dot(fwd2);
                v_lat_last = self.car_vel.dot(right2);
            }

            if hit_wall && max_impact > 2.0 {
                self.trauma = (self.trauma + 0.28).min(0.75);
                self.ev_wall = self.ev_wall.wrapping_add(1);
                let gy = self.car_pos.y + 0.5;
                for _ in 0..8 {
                    let vx = (self.rand01() - 0.5) * 6.0;
                    let vy = 2.0 + self.rand01() * 3.0;
                    let vz = (self.rand01() - 0.5) * 6.0;
                    self.spawn_particle(self.car_pos.x, gy, self.car_pos.z, vx, vy, vz, 0.38, [0.98, 0.62, 0.24], 1.4);
                }
            }

            self.speed_ms = (self.car_vel.x * self.car_vel.x + self.car_vel.z * self.car_vel.z).sqrt();
            self.wheel_spin -= v_fwd_last * dt / 0.38;
            self.steer_visual = damp(self.steer_visual, self.steer_input * 0.44, 12.0, dt);
            self.chassis_pitch = damp(self.chassis_pitch, -self.throttle_input * 0.032, 9.0, dt);
            let speed_abs = v_fwd_last.abs();
            self.chassis_roll = damp(self.chassis_roll, self.steer_input * (speed_abs / 24.0).clamp(0.0, 1.0) * 0.06, 9.0, dt);

            self.gear = if v_fwd_last < -0.6 {
                -1
            } else if self.speed_ms < 0.8 {
                0
            } else if self.speed_ms < 7.5 {
                1
            } else if self.speed_ms < 14.0 {
                2
            } else if self.speed_ms < 21.0 {
                3
            } else if self.speed_ms < 29.0 {
                4
            } else {
                5
            };

            let (sy2, cy2) = self.car_yaw.sin_cos();
            let fwd2 = Vec3::new(-sy2, 0.0, -cy2);
            let right2 = Vec3::new(cy2, 0.0, -sy2);
            if (self.drifting || v_lat_last.abs() > 3.8) && self.speed_ms > 4.5 {
                for side in [-0.95_f32, 0.95_f32] {
                    let wp = self.car_pos.sub(fwd2.scale(1.4)).add(right2.scale(side));
                    let jx = (self.rand01() - 0.5) * 1.2;
                    let jy = 0.5 + self.rand01() * 0.8;
                    let jz = (self.rand01() - 0.5) * 1.2;
                    self.spawn_particle(wp.x, self.car_pos.y + 0.14, wp.z, jx, jy, jz, 0.52, [0.68, 0.72, 0.76], 1.7);
                }
            }
            if self.boost_active {
                for side in [-0.42_f32, 0.42_f32] {
                    let ep = self.car_pos.sub(fwd2.scale(2.25)).add(right2.scale(side));
                    let ex = -fwd2.x * 7.5 + (self.rand01() - 0.5) * 1.4;
                    let ey = 0.2 + self.rand01() * 0.5;
                    let ez = -fwd2.z * 7.5 + (self.rand01() - 0.5) * 1.4;
                    self.spawn_particle(ep.x, self.car_pos.y + 0.35, ep.z, ex, ey, ez, 0.28, [0.18, 0.88, 1.0], 1.5);
                }
            }
        } else {
            self.steer_visual = damp(self.steer_visual, 0.0, 6.0, dt);
            self.title_angle += dt * (if self.reduced_motion { 0.0 } else { 0.12 });
        }

        // Exact 4-wheel ground contact & suspension tilt (ZERO floating!)
        let (target_y, target_pitch, target_roll) = self.sample_ground(terrain, bridges);
        self.car_pos.y = damp(self.car_pos.y, target_y, 26.0, dt);
        self.ground_pitch = damp(self.ground_pitch, target_pitch, 16.0, dt);
        self.ground_roll = damp(self.ground_roll, target_roll, 16.0, dt);

        // Update AI ambient traffic cars strictly along REAL OSM road polylines!
        if !paths.is_empty() {
            for tc in &mut self.traffic {
                let path = match paths.get(tc.path_idx) {
                    Some(p) if p.pts.len() >= 2 => p,
                    _ => continue,
                };
                let (ax, az) = path.pts[tc.seg_idx];
                let next_idx = (tc.seg_idx as i32 + tc.dir).clamp(0, path.pts.len() as i32 - 1) as usize;
                let (bx, bz) = path.pts[next_idx];
                let dx = bx - ax;
                let dz = bz - az;
                let seg_len = dx.hypot(dz).max(0.1);
                tc.t += tc.speed * dt / seg_len;
                while tc.t >= 1.0 {
                    tc.t -= 1.0;
                    let nseg = tc.seg_idx as i32 + tc.dir;
                    if nseg <= 0 {
                        tc.seg_idx = 0;
                        tc.dir = 1;
                    } else if nseg >= path.pts.len() as i32 - 1 {
                        tc.seg_idx = path.pts.len() - 1;
                        tc.dir = -1;
                    } else {
                        tc.seg_idx = nseg as usize;
                    }
                }
                let (ax2, az2) = path.pts[tc.seg_idx];
                let n2 = (tc.seg_idx as i32 + tc.dir).clamp(0, path.pts.len() as i32 - 1) as usize;
                let (bx2, bz2) = path.pts[n2];
                let sdx = bx2 - ax2;
                let sdz = bz2 - az2;
                let sl = sdx.hypot(sdz).max(0.1);
                // Keep slightly to the left lane (India drives on the left!)
                let lane_nx = sdz / sl;
                let lane_nz = -sdx / sl;
                let lane_off = (path.hw * 0.42).min(1.8);
                tc.x = ax2 + sdx * tc.t + lane_nx * lane_off;
                tc.z = az2 + sdz * tc.t + lane_nz * lane_off;
                tc.yaw = (-sdx).atan2(-sdz);
            }
        }

        // Knockable cones
        let mut cone_bursts: Vec<(f32, f32)> = Vec::new();
        for cone in &mut self.cones {
            let dx = cone.x - self.car_pos.x;
            let dz = cone.z - self.car_pos.z;
            let d2 = dx * dx + dz * dz;
            if d2 < 2.2 * 2.2 && self.speed_ms > 0.8 {
                let d = d2.sqrt().max(0.05);
                let nx = dx / d;
                let nz = dz / d;
                let impact = self.speed_ms * 1.1 + 4.5;
                cone.vx = nx * impact + self.car_vel.x * 0.5;
                cone.vz = nz * impact + self.car_vel.z * 0.5;
                cone.vy = 2.8 + (self.speed_ms * 0.14).min(3.8);
                cone.tilt_vel = 9.0;
                if !cone.hit {
                    cone.hit = true;
                    self.cones_hit += 1;
                }
                self.trauma = (self.trauma + 0.12).min(0.75);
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
                    cone.vy = if cone.vy < -1.0 { -cone.vy * 0.32 } else { 0.0 };
                }
            }
        }
        for (cx, cz) in cone_bursts {
            let cy = terrain.height_at(cx, cz) + 0.35;
            for _ in 0..6 {
                let vx = (self.rand01() - 0.5) * 4.5;
                let vy = 1.8 + self.rand01() * 2.5;
                let vz = (self.rand01() - 0.5) * 4.5;
                self.spawn_particle(cx, cy, cz, vx, vy, vz, 0.42, [0.95, 0.45, 0.14], 1.3);
            }
        }

        // Boost crystals
        let mut token_bursts: Vec<(f32, f32)> = Vec::new();
        for tok in &mut self.tokens {
            if tok.collected {
                continue;
            }
            let dx = tok.x - self.car_pos.x;
            let dz = tok.z - self.car_pos.z;
            if dx * dx + dz * dz < 4.2 * 4.2 {
                tok.collected = true;
                self.tokens_collected += 1;
                self.boost_charge = 1.0;
                self.boost_timer = 1.4;
                self.trauma = (self.trauma + 0.16).min(0.75);
                self.ev_token = self.ev_token.wrapping_add(1);
                token_bursts.push((tok.x, tok.z));
            }
        }
        for (tx, tz) in token_bursts {
            let ty = terrain.height_at(tx, tz) + 1.2;
            for _ in 0..14 {
                let a = self.rand01() * 2.0 * PI;
                let spd = 2.5 + self.rand01() * 5.0;
                let vy = 1.6 + self.rand01() * 3.0;
                let col = if self.rand01() > 0.4 { [0.13, 0.85, 0.96] } else { [0.92, 0.54, 0.20] };
                self.spawn_particle(tx, ty, tz, a.cos() * spd, vy, a.sin() * spd, 0.65, col, 1.9);
            }
        }

        // Clear GPS waypoint once player arrives within 22m
        if let Some((gx, gz)) = self.gps_target {
            if (self.car_pos.x - gx).hypot(self.car_pos.z - gz) < 22.0 {
                self.gps_target = None;
            }
        }

        // Particles
        for p in &mut self.particles {
            if p.life > 0.0 {
                p.life = (p.life - dt).max(0.0);
                p.x += p.vx * dt;
                p.y += p.vy * dt;
                p.z += p.vz * dt;
                p.vy -= 1.2 * dt;
                p.vx *= (-1.5 * dt).exp();
                p.vz *= (-1.5 * dt).exp();
                let py = terrain.height_at(p.x, p.z) + 0.08;
                if p.y < py {
                    p.y = py;
                }
            }
        }

        // Active anchor pad
        let mut active = -1;
        let mut best_d = PAD_RADIUS;
        for d in zone_districts(self.active_zone) {
            let dist = (self.car_pos.x - d.pad_x).hypot(self.car_pos.z - d.pad_z);
            if dist < best_d {
                best_d = dist;
                active = d.id as i32;
            }
        }
        self.active_district = active;

        self.trauma = (self.trauma - dt * 1.9).max(0.0);

        let (csy, ccy) = self.car_yaw.sin_cos();
        let cfwd = Vec3::new(-csy, 0.0, -ccy);

        match self.camera_mode {
            0 => {
                // Hero title view right on Road No. 4 framing sports coupe + DAV BISTUPUR arch cleanly on the right
                let sway = self.title_angle.sin() * 1.4;
                let right = Vec3::new(ccy, 0.0, -csy);
                let target_eye = self.car_pos.sub(cfwd.scale(14.0)).sub(right.scale(8.5 - sway)).add(Vec3::new(0.0, 4.4, 0.0));
                let target_look = self.car_pos.add(cfwd.scale(11.0)).sub(right.scale(5.5)).add(Vec3::new(0.0, 2.3, 0.0));
                self.cam_pos = damp_vec3(self.cam_pos, target_eye, 4.5, dt);
                self.cam_target = damp_vec3(self.cam_target, target_look, 4.5, dt);
                self.cam_fov = damp(self.cam_fov, 54.0_f32.to_radians(), 4.5, dt);
            }
            1 => {
                let back_dist = 8.4 + self.speed_ms * 0.07;
                let height = 3.75 + self.speed_ms * 0.025;
                let desired_look = self.car_pos.add(cfwd.scale(5.2)).add(Vec3::new(0.0, 1.15, 0.0));
                let ray_dir = cfwd.scale(-1.0);
                // Camera wall collision: pull forward if any building/compound wall blocks chase cam!
                let safe_d = ray_cast_obbs(self.car_pos.x, self.car_pos.z, ray_dir.x, ray_dir.z, back_dist, &colliders.obbs);
                let actual_back = (safe_d - 0.85).clamp(2.8, back_dist);
                let mut desired_eye = self.car_pos.sub(cfwd.scale(actual_back)).add(Vec3::new(0.0, height, 0.0));
                // Keep camera safely above real terrain surface!
                let min_cam_y = terrain.height_at(desired_eye.x, desired_eye.z) + 1.45;
                if desired_eye.y < min_cam_y {
                    desired_eye.y = min_cam_y;
                }
                self.cam_pos = damp_vec3(self.cam_pos, desired_eye, 8.2, dt);
                self.cam_target = damp_vec3(self.cam_target, desired_look, 10.5, dt);
                let fov_deg = 54.0 + (self.speed_ms / 40.0).clamp(0.0, 1.0) * 11.0 + if self.boost_active { 4.5 } else { 0.0 };
                self.cam_fov = damp(self.cam_fov, fov_deg.to_radians(), 6.0, dt);
            }
            _ => {
                let desired_eye = self.car_pos.add(Vec3::new(0.0, 62.0, 28.0));
                let desired_look = self.car_pos.add(Vec3::new(0.0, 0.5, -2.0));
                self.cam_pos = damp_vec3(self.cam_pos, desired_eye, 6.2, dt);
                self.cam_target = damp_vec3(self.cam_target, desired_look, 8.0, dt);
                self.cam_fov = damp(self.cam_fov, 52.0_f32.to_radians(), 5.0, dt);
            }
        }
    }

    pub fn shake_offset(&self) -> Vec3 {
        if self.reduced_motion || self.trauma <= 0.001 {
            return Vec3::new(0.0, 0.0, 0.0);
        }
        let s = self.trauma * self.trauma * 0.36;
        Vec3::new(
            (self.time * 47.0).sin() * s,
            (self.time * 61.0).cos() * s * 0.6,
            (self.time * 53.0).sin() * s * 0.7,
        )
    }
}
