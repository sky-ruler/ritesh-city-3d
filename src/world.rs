//! Real Jamshedpur open-world physics, district anchors, GPS waypoint,
//! time-of-day mood cycle, traffic cars, cones, boost crystals, and particles.

use std::f32::consts::PI;

use crate::math::{damp, damp_vec3, wrap_angle, Vec3};
use crate::tiles::Aabb;

pub const WORLD_MIN_X: f32 = -6350.0;
pub const WORLD_MAX_X: f32 = 6550.0;
pub const WORLD_MIN_Z: f32 = -6950.0;
pub const WORLD_MAX_Z: f32 = 5950.0;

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

/// Six portfolio districts placed at real Jamshedpur coordinates (origin = Sakchi Golchakkar).
pub const DISTRICTS: [DistrictDef; NUM_DISTRICTS] = [
    // 0: Telco / Hudco — precislide (Cyan #22D3EE)
    DistrictDef {
        id: 0,
        pad_x: 4782.0,
        pad_z: 3462.1,
        arch_x: 4782.0,
        arch_z: 3452.0,
        arch_yaw: 0.0,
        spawn_x: 4782.0,
        spawn_z: 3478.0,
        spawn_yaw: 0.0,
        accent: [0.13, 0.83, 0.94],
    },
    // 1: Bistupur — Algorithm Arena V2 (Warm Copper #D97736)
    DistrictDef {
        id: 1,
        pad_x: -1919.0,
        pad_z: 1347.0,
        arch_x: -1919.0,
        arch_z: 1337.0,
        arch_yaw: 0.0,
        spawn_x: -1919.0,
        spawn_z: 1363.0,
        spawn_yaw: 0.0,
        accent: [0.85, 0.44, 0.16],
    },
    // 2: Dimna Lake — Household Electricity Forecasting (Emerald #10B981)
    DistrictDef {
        id: 2,
        pad_x: 4371.5,
        pad_z: -6111.5,
        arch_x: 4371.5,
        arch_z: -6121.5,
        arch_yaw: 0.0,
        spawn_x: 4371.5,
        spawn_z: -6095.5,
        spawn_yaw: 0.0,
        accent: [0.06, 0.73, 0.51],
    },
    // 3: Sakchi Golchakkar — BotKeep (Silver #CBD5E1)
    DistrictDef {
        id: 3,
        pad_x: 0.0,
        pad_z: 0.0,
        arch_x: 0.0,
        arch_z: -12.0,
        arch_yaw: 0.0,
        spawn_x: 0.0,
        spawn_z: 24.0,
        spawn_yaw: 0.0,
        accent: [0.76, 0.82, 0.89],
    },
    // 4: Jubilee Park — About Ritesh (Warm Amber)
    DistrictDef {
        id: 4,
        pad_x: -1221.2,
        pad_z: -545.5,
        arch_x: -1221.2,
        arch_z: -555.5,
        arch_yaw: 0.0,
        spawn_x: -1221.2,
        spawn_z: -529.5,
        spawn_yaw: 0.0,
        accent: [0.92, 0.56, 0.26],
    },
    // 5: Adityapur — Contact Beacon (Ice Cyan)
    DistrictDef {
        id: 5,
        pad_x: -5069.3,
        pad_z: 2181.9,
        arch_x: -5069.3,
        arch_z: 2171.9,
        arch_yaw: 0.0,
        spawn_x: -5069.3,
        spawn_z: 2197.9,
        spawn_yaw: 0.0,
        accent: [0.22, 0.74, 0.97],
    },
];

/// Safe zones where OSM building colliders are omitted so fast-travel never traps the car.
pub const SAFE_ZONES: [(f32, f32); 13] = [
    (0.0, 0.0),           // Sakchi
    (-1919.0, 1347.0),    // Bistupur
    (985.1, -2660.5),     // Mango
    (2934.9, -4330.3),    // Dimna
    (4371.5, -6111.5),    // Dimna Lake
    (4782.0, 3462.1),     // Telco
    (-5069.3, 2181.9),    // Adityapur
    (-1221.2, -545.5),    // Jubilee Park
    (-3735.3, 1736.6),    // Kadma
    (-3530.1, -935.1),    // Sonari
    (-3324.8, -1658.7),   // Marine Drive
    (677.3, -1380.4),     // Mango Bridge
    (-4453.6, 846.0),     // Adityapur Toll Bridge
];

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
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub speed: f32,
    pub color_idx: usize,
    pub lane_dir: f32,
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
    let mut out = Vec::new();
    let hubs = [
        (0.0, 10.0),         // Sakchi spawn
        (677.3, -1380.4),    // Mango Bridge
        (-1919.0, 1347.0),   // Bistupur
        (-4453.6, 846.0),    // Adityapur Toll Bridge
        (4371.5, -6095.5),   // Dimna Lake
        (4782.0, 3478.0),    // Telco
    ];
    for (hx, hz) in hubs {
        for (dx, dz) in [(-5.5, -6.0), (5.5, -6.0), (0.0, -14.0)] {
            out.push(Cone {
                x: hx + dx,
                y: 0.0,
                z: hz + dz,
                vx: 0.0,
                vy: 0.0,
                vz: 0.0,
                tilt: 0.0,
                tilt_vel: 0.0,
                hit: false,
            });
        }
    }
    out
}

pub fn initial_tokens() -> Vec<Token> {
    // 20 boost crystals placed at every neighborhood + major corridor midpoints
    let coords: [(f32, f32); 20] = [
        (0.0, -36.0),
        (220.0, -420.0),
        (677.3, -1380.4),    // Mango Bridge
        (985.1, -2660.5),    // Mango
        (1950.0, -3490.0),
        (2934.9, -4330.3),   // Dimna
        (4371.5, -6085.0),   // Dimna Lake
        (-610.0, -270.0),
        (-1221.2, -520.0),   // Jubilee Park
        (-1919.0, 1325.0),   // Bistupur
        (-2820.0, 1540.0),
        (-3735.3, 1736.6),   // Kadma
        (-3530.1, -935.1),   // Sonari
        (-3324.8, -1658.7),  // Marine Drive
        (-4453.6, 846.0),    // Adityapur Toll Bridge
        (-5069.3, 2158.0),   // Adityapur
        (1200.0, 900.0),
        (2600.0, 1850.0),
        (3700.0, 2700.0),
        (4782.0, 3440.0),    // Telco
    ];
    coords
        .into_iter()
        .enumerate()
        .map(|(i, (x, z))| Token {
            x,
            z,
            phase: i as f32 * 0.52,
            collected: false,
        })
        .collect()
}

pub fn initial_traffic() -> Vec<TrafficCar> {
    let mut out = Vec::with_capacity(12);
    for i in 0..12 {
        let a = (i as f32 / 12.0) * 2.0 * PI;
        out.push(TrafficCar {
            x: a.cos() * 140.0,
            z: a.sin() * 140.0,
            yaw: -a,
            speed: 13.0 + (i % 4) as f32 * 2.5,
            color_idx: i % 3,
            lane_dir: if i % 2 == 0 { 1.0 } else { -1.0 },
        });
    }
    out
}

pub struct WorldState {
    pub started: bool,
    pub reduced_motion: bool,
    pub time: f32,
    pub mood: i32, // 0 = Coastal Dusk, 1 = Vice City Sunset, 2 = Midnight Neon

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
        Self {
            started: false,
            reduced_motion: false,
            time: 0.0,
            mood: 0,

            car_pos: Vec3::new(0.0, 0.2, 24.0),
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
            traffic: initial_traffic(),
            active_district: -1,
            gps_target: None,

            camera_mode: 0,
            cam_pos: Vec3::new(9.5, 5.2, 34.0),
            cam_target: Vec3::new(-2.0, 1.5, 16.0),
            cam_fov: 54.0_f32.to_radians(),
            trauma: 0.0,
            title_angle: 0.55,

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

    pub fn reset_car(&mut self) {
        self.teleport_to_xz(0.0, 24.0, 0.0);
        self.cones = initial_cones();
        self.cones_hit = 0;
        self.tokens = initial_tokens();
        self.tokens_collected = 0;
        self.boost_charge = 1.0;
        self.trauma = 0.0;
    }

    pub fn teleport_to_district(&mut self, id: i32) {
        if let Some(d) = DISTRICTS.iter().find(|d| d.id as i32 == id) {
            self.teleport_to_xz(d.spawn_x, d.spawn_z, d.spawn_yaw);
        }
    }

    pub fn teleport_to_xz(&mut self, x: f32, z: f32, yaw: f32) {
        self.started = true;
        if self.camera_mode == 0 {
            self.camera_mode = 1;
        }
        self.car_pos = Vec3::new(x.clamp(WORLD_MIN_X, WORLD_MAX_X), self.car_pos.y, z.clamp(WORLD_MIN_Z, WORLD_MAX_Z));
        self.car_vel = Vec3::new(0.0, 0.0, 0.0);
        self.car_yaw = yaw;
        self.chassis_pitch = 0.0;
        self.chassis_roll = 0.0;
        let (sy, cy) = yaw.sin_cos();
        let fwd = Vec3::new(-sy, 0.0, -cy);
        self.cam_pos = self.car_pos.sub(fwd.scale(10.0)).add(Vec3::new(0.0, 4.6, 0.0));
        self.cam_target = self.car_pos.add(fwd.scale(4.0)).add(Vec3::new(0.0, 1.1, 0.0));
    }

    pub fn step(&mut self, raw_dt: f32, local_buildings: &[Aabb], ground_y: f32) {
        let dt = raw_dt.clamp(0.001, 0.05);
        self.time += dt;
        if self.time > 3600.0 {
            self.time -= 3600.0;
        }
        // Smoothly seat car chassis onto real Jamshedpur terrain elevation
        self.car_pos.y = damp(self.car_pos.y, ground_y + 0.22, 18.0, dt);

        let (sy, cy) = self.car_yaw.sin_cos();
        let fwd = Vec3::new(-sy, 0.0, -cy);
        let right = Vec3::new(cy, 0.0, -sy);

        if self.started {
            let mut v_fwd = self.car_vel.dot(fwd);
            let mut v_lat = self.car_vel.dot(right);

            let wants_boost = self.boost_input && self.boost_charge > 0.06 && self.throttle_input > 0.1;
            if self.boost_timer > 0.0 {
                self.boost_timer = (self.boost_timer - dt).max(0.0);
                self.boost_active = true;
            } else if wants_boost {
                self.boost_active = true;
                self.boost_charge = (self.boost_charge - dt * 0.34).max(0.0);
            } else {
                self.boost_active = false;
                self.boost_charge = (self.boost_charge + dt * 0.12).min(1.0);
            }

            // Tuned for real 14.4 km Jamshedpur: snappy in galis, blazing fast on Marine Drive & NH-33!
            let accel = if self.boost_active { 52.0 } else { 29.0 };
            let max_fwd = if self.boost_active { 68.0 } else { 44.0 };
            let max_rev = -14.0;

            if self.throttle_input > 0.01 {
                v_fwd += self.throttle_input * accel * dt;
            } else if self.throttle_input < -0.01 {
                let mult = if v_fwd > 1.0 { 42.0 } else { 18.0 };
                v_fwd += self.throttle_input * mult * dt;
            } else {
                v_fwd *= (-1.65 * dt).exp();
            }
            v_fwd = v_fwd.clamp(max_rev, max_fwd);

            let speed_abs = v_fwd.abs();
            let speed_factor = (speed_abs / 5.5).clamp(0.0, 1.0);
            let dir_sign = if v_fwd >= -0.3 { 1.0 } else { -1.0 };
            self.drifting = self.drift_input && speed_abs > 6.5;
            let turn_rate = if self.drifting { 2.65 } else { 2.05 };
            if speed_factor > 0.01 {
                self.car_yaw = wrap_angle(self.car_yaw - self.steer_input * turn_rate * speed_factor * dir_sign * dt);
            }

            let (sy2, cy2) = self.car_yaw.sin_cos();
            let fwd2 = Vec3::new(-sy2, 0.0, -cy2);
            let right2 = Vec3::new(cy2, 0.0, -sy2);

            let lat_grip = if self.drifting { 1.85 } else { 7.6 };
            v_lat *= (-lat_grip * dt).exp();
            if self.drifting {
                v_lat += self.steer_input * (speed_abs * 0.20) * dt;
            }

            self.car_vel = fwd2.scale(v_fwd).add(right2.scale(v_lat));
            self.car_pos = self.car_pos.add(self.car_vel.scale(dt));

            // City bounds clamp
            let mut hit_wall = false;
            if self.car_pos.x < WORLD_MIN_X {
                self.car_pos.x = WORLD_MIN_X;
                self.car_vel.x = self.car_vel.x.abs() * 0.4;
                hit_wall = true;
            } else if self.car_pos.x > WORLD_MAX_X {
                self.car_pos.x = WORLD_MAX_X;
                self.car_vel.x = -self.car_vel.x.abs() * 0.4;
                hit_wall = true;
            }
            if self.car_pos.z < WORLD_MIN_Z {
                self.car_pos.z = WORLD_MIN_Z;
                self.car_vel.z = self.car_vel.z.abs() * 0.4;
                hit_wall = true;
            } else if self.car_pos.z > WORLD_MAX_Z {
                self.car_pos.z = WORLD_MAX_Z;
                self.car_vel.z = -self.car_vel.z.abs() * 0.4;
                hit_wall = true;
            }

            // Collide against real OSM buildings in nearby tiles
            let car_r = 1.5;
            for b in local_buildings {
                let dx_rough = (self.car_pos.x - b.cx).abs();
                let dz_rough = (self.car_pos.z - b.cz).abs();
                if dx_rough > b.hx + car_r + 1.0 || dz_rough > b.hz + car_r + 1.0 {
                    continue;
                }
                let cx = self.car_pos.x.clamp(b.cx - b.hx, b.cx + b.hx);
                let cz = self.car_pos.z.clamp(b.cz - b.hz, b.cz + b.hz);
                let dx = self.car_pos.x - cx;
                let dz = self.car_pos.z - cz;
                let d2 = dx * dx + dz * dz;
                if d2 < car_r * car_r && d2 > 1e-6 {
                    let d = d2.sqrt();
                    let nx = dx / d;
                    let nz = dz / d;
                    self.car_pos.x = cx + nx * car_r;
                    self.car_pos.z = cz + nz * car_r;
                    let vn = self.car_vel.x * nx + self.car_vel.z * nz;
                    if vn < 0.0 {
                        self.car_vel.x -= 1.38 * vn * nx;
                        self.car_vel.z -= 1.38 * vn * nz;
                        if vn.abs() > 5.0 {
                            hit_wall = true;
                        }
                    }
                }
            }

            if hit_wall {
                self.trauma = (self.trauma + 0.32).min(0.82);
                self.ev_wall = self.ev_wall.wrapping_add(1);
                for _ in 0..8 {
                    let vx = (self.rand01() - 0.5) * 6.0;
                    let vy = 2.0 + self.rand01() * 3.0;
                    let vz = (self.rand01() - 0.5) * 6.0;
                    self.spawn_particle(self.car_pos.x, 0.7, self.car_pos.z, vx, vy, vz, 0.42, [0.98, 0.62, 0.24], 1.4);
                }
            }

            self.speed_ms = self.car_vel.length();
            self.wheel_spin -= v_fwd * dt / 0.38;
            self.steer_visual = damp(self.steer_visual, self.steer_input * 0.44, 12.0, dt);
            self.chassis_pitch = damp(self.chassis_pitch, -self.throttle_input * 0.036, 9.0, dt);
            self.chassis_roll = damp(self.chassis_roll, self.steer_input * (speed_abs / 28.0).clamp(0.0, 1.0) * 0.068, 9.0, dt);

            self.gear = if v_fwd < -0.6 {
                -1
            } else if self.speed_ms < 0.8 {
                0
            } else if self.speed_ms < 9.0 {
                1
            } else if self.speed_ms < 18.0 {
                2
            } else if self.speed_ms < 28.0 {
                3
            } else if self.speed_ms < 40.0 {
                4
            } else {
                5
            };

            if (self.drifting || v_lat.abs() > 4.2) && self.speed_ms > 5.0 {
                for side in [-0.95_f32, 0.95_f32] {
                    let wp = self.car_pos.sub(fwd2.scale(1.4)).add(right2.scale(side));
                    let jx = (self.rand01() - 0.5) * 1.2;
                    let jy = 0.5 + self.rand01() * 0.8;
                    let jz = (self.rand01() - 0.5) * 1.2;
                    self.spawn_particle(wp.x, 0.3, wp.z, jx, jy, jz, 0.55, [0.62, 0.72, 0.80], 1.8);
                }
            }
            if self.boost_active {
                for side in [-0.42_f32, 0.42_f32] {
                    let ep = self.car_pos.sub(fwd2.scale(2.25)).add(right2.scale(side));
                    let ex = -fwd2.x * 7.5 + (self.rand01() - 0.5) * 1.4;
                    let ey = 0.2 + self.rand01() * 0.5;
                    let ez = -fwd2.z * 7.5 + (self.rand01() - 0.5) * 1.4;
                    self.spawn_particle(ep.x, 0.55, ep.z, ex, ey, ez, 0.28, [0.18, 0.88, 1.0], 1.55);
                }
            }
        } else {
            self.steer_visual = damp(self.steer_visual, 0.0, 6.0, dt);
            self.title_angle += dt * (if self.reduced_motion { 0.0 } else { 0.14 });
        }

        // Update local AI ambient traffic cruising around the player's Jamshedpur sector
        let px = self.car_pos.x;
        let pz = self.car_pos.z;
        for i in 0..self.traffic.len() {
            let (tsy, tcy) = self.traffic[i].yaw.sin_cos();
            let spd = self.traffic[i].speed;
            self.traffic[i].x += -tsy * spd * dt;
            self.traffic[i].z += -tcy * spd * dt;
            // Respawn gracefully ahead/around the player when far away
            if (self.traffic[i].x - px).hypot(self.traffic[i].z - pz) > 360.0 {
                let ang = self.rand01() * 2.0 * PI;
                let dist = 120.0 + self.rand01() * 160.0;
                let lane_dir = self.traffic[i].lane_dir;
                self.traffic[i].x = px + ang.cos() * dist;
                self.traffic[i].z = pz + ang.sin() * dist;
                self.traffic[i].yaw = ang + PI * 0.5 * lane_dir;
            }
        }

        // Knockable cones
        let mut cone_bursts: Vec<(f32, f32)> = Vec::new();
        for cone in &mut self.cones {
            let dx = cone.x - self.car_pos.x;
            let dz = cone.z - self.car_pos.z;
            let d2 = dx * dx + dz * dz;
            if d2 < 2.6 * 2.6 && self.speed_ms > 0.8 {
                let d = d2.sqrt().max(0.05);
                let nx = dx / d;
                let nz = dz / d;
                let impact = self.speed_ms * 1.1 + 5.0;
                cone.vx = nx * impact + self.car_vel.x * 0.55;
                cone.vz = nz * impact + self.car_vel.z * 0.55;
                cone.vy = 3.2 + (self.speed_ms * 0.14).min(4.0);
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
                    cone.vy = if cone.vy < -1.0 { -cone.vy * 0.32 } else { 0.0 };
                }
            }
        }
        for (cx, cz) in cone_bursts {
            for _ in 0..6 {
                let vx = (self.rand01() - 0.5) * 4.5;
                let vy = 1.8 + self.rand01() * 2.5;
                let vz = (self.rand01() - 0.5) * 4.5;
                self.spawn_particle(cx, 0.5, cz, vx, vy, vz, 0.42, [0.95, 0.45, 0.14], 1.3);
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
            if dx * dx + dz * dz < 4.5 * 4.5 {
                tok.collected = true;
                self.tokens_collected += 1;
                self.boost_charge = 1.0;
                self.boost_timer = 1.5;
                self.trauma = (self.trauma + 0.18).min(0.8);
                self.ev_token = self.ev_token.wrapping_add(1);
                token_bursts.push((tok.x, tok.z));
            }
        }
        for (tx, tz) in token_bursts {
            for _ in 0..14 {
                let a = self.rand01() * 2.0 * PI;
                let spd = 2.5 + self.rand01() * 5.0;
                let vy = 1.6 + self.rand01() * 3.0;
                let col = if self.rand01() > 0.4 { [0.13, 0.85, 0.96] } else { [0.92, 0.54, 0.20] };
                self.spawn_particle(tx, 1.3, tz, a.cos() * spd, vy, a.sin() * spd, 0.65, col, 1.9);
            }
        }

        // Clear GPS waypoint once player arrives within 28m
        if let Some((gx, gz)) = self.gps_target {
            if (self.car_pos.x - gx).hypot(self.car_pos.z - gz) < 28.0 {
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
                if p.y < 0.12 {
                    p.y = 0.12;
                }
            }
        }

        // Active drive-in district pad
        let mut active = -1;
        let mut best_d = PAD_RADIUS;
        for d in &DISTRICTS {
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
                let ang = 0.45 + self.title_angle.sin() * 0.25;
                let dist = 12.2;
                let target_eye = Vec3::new(self.car_pos.x + ang.sin() * dist + 2.0, 4.9, self.car_pos.z + ang.cos() * dist);
                let target_look = Vec3::new(self.car_pos.x - 1.8, 1.8, self.car_pos.z - 8.5);
                self.cam_pos = damp_vec3(self.cam_pos, target_eye, 4.5, dt);
                self.cam_target = damp_vec3(self.cam_target, target_look, 4.5, dt);
                self.cam_fov = damp(self.cam_fov, 54.0_f32.to_radians(), 4.5, dt);
            }
            1 => {
                let back_dist = 8.8 + self.speed_ms * 0.08;
                let height = 4.1 + self.speed_ms * 0.025;
                let desired_eye = self.car_pos.sub(cfwd.scale(back_dist)).add(Vec3::new(0.0, height, 0.0));
                let desired_look = self.car_pos.add(cfwd.scale(5.5)).add(Vec3::new(0.0, 1.15, 0.0));
                self.cam_pos = damp_vec3(self.cam_pos, desired_eye, 7.2, dt);
                self.cam_target = damp_vec3(self.cam_target, desired_look, 9.5, dt);
                let fov_deg = 54.0 + (self.speed_ms / 52.0).clamp(0.0, 1.0) * 12.0 + if self.boost_active { 5.0 } else { 0.0 };
                self.cam_fov = damp(self.cam_fov, fov_deg.to_radians(), 6.0, dt);
            }
            _ => {
                let desired_eye = self.car_pos.add(Vec3::new(0.0, 68.0, 32.0));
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
        let s = self.trauma * self.trauma * 0.42;
        Vec3::new(
            (self.time * 47.0).sin() * s,
            (self.time * 61.0).cos() * s * 0.6,
            (self.time * 39.0).sin() * s * 0.5,
        )
    }
}
