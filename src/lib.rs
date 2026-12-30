//! RITESH.CITY — Exact Bistupur Contractors Area (DAV Public School, Bistupur) 3D Clone.
//! Pure Rust + WebGL2 + WebAssembly with:
//!   - High-resolution exact single-source-of-truth terrain (161x161 JTRN v1, 6.875m cells)
//!   - Road-cleared exact Overture + OSM buildings, layered asphalt roads, raised curbs, sidewalks, grass & trees (JFOC v1)
//!   - Photo-matched, 100%-solid D.A.V. Public School, Bistupur campus
//!   - Bulletproof OBB + Circle collisions (zero pass-through!), 4-wheel slope suspension & camera wall raycast

mod arch;
mod collision;
mod focus;
mod landmarks;
mod math;
mod mesh;
mod shaders;
mod terrain;
mod world;

use std::collections::BTreeMap;
use std::f32::consts::PI;

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{
    HtmlCanvasElement, WebGl2RenderingContext as GL, WebGlBuffer, WebGlProgram, WebGlShader,
    WebGlUniformLocation, WebGlVertexArrayObject,
};

use collision::Colliders;
use focus::{BridgeDeck, RoadPath, ROAD_Y_OFF};
use math::{Mat4, Vec3};
use mesh::MeshBuilder;
use terrain::Terrain;
use world::{zone_districts, WorldState, MAX_PARTICLES};

struct GpuMesh {
    vao: WebGlVertexArrayObject,
    vbo: WebGlBuffer,
    ebo: WebGlBuffer,
    index_count: i32,
    tri_count: u32,
}

impl GpuMesh {
    fn delete(&self, gl: &GL) {
        gl.delete_vertex_array(Some(&self.vao));
        gl.delete_buffer(Some(&self.vbo));
        gl.delete_buffer(Some(&self.ebo));
    }
}

struct StreamTile {
    mesh: GpuMesh,
    colliders: Colliders,
    bridge_decks: Vec<BridgeDeck>,
    traffic_paths: Vec<RoadPath>,
}

struct WorldUniforms {
    model: Option<WebGlUniformLocation>,
    view_proj: Option<WebGlUniformLocation>,
    normal_mat: Option<WebGlUniformLocation>,
    camera_pos: Option<WebGlUniformLocation>,
    car_pos: Option<WebGlUniformLocation>,
    mood: Option<WebGlUniformLocation>,
    time: Option<WebGlUniformLocation>,
}

struct SkyUniforms {
    aspect: Option<WebGlUniformLocation>,
    cam_yaw: Option<WebGlUniformLocation>,
    mood: Option<WebGlUniformLocation>,
    time: Option<WebGlUniformLocation>,
}

struct GlowUniforms {
    model: Option<WebGlUniformLocation>,
    view_proj: Option<WebGlUniformLocation>,
    color: Option<WebGlUniformLocation>,
    alpha: Option<WebGlUniformLocation>,
    kind: Option<WebGlUniformLocation>,
    time: Option<WebGlUniformLocation>,
}

struct ParticleUniforms {
    view_proj: Option<WebGlUniformLocation>,
    dpr: Option<WebGlUniformLocation>,
}

#[wasm_bindgen]
pub struct GameEngine {
    gl: GL,
    width: f32,
    height: f32,
    dpr: f32,
    paused: bool,
    quality: i32,

    sky_prog: WebGlProgram,
    sky_vao: WebGlVertexArrayObject,
    sky_u: SkyUniforms,

    world_prog: WebGlProgram,
    world_u: WorldUniforms,

    glow_prog: WebGlProgram,
    glow_vao: WebGlVertexArrayObject,
    glow_u: GlowUniforms,

    part_prog: WebGlProgram,
    part_vao: WebGlVertexArrayObject,
    part_buf: WebGlBuffer,
    part_u: ParticleUniforms,
    part_scratch: Vec<f32>,

    terrain: Terrain,
    terrain_mesh: GpuMesh,
    focus_mesh: Option<GpuMesh>,
    landmarks_mesh: GpuMesh,
    car_mesh: GpuMesh,
    wheel_mesh: GpuMesh,
    cone_mesh: GpuMesh,
    token_mesh: GpuMesh,
    beam_mesh: GpuMesh,
    traffic_meshes: [GpuMesh; 3],

    focus_colliders: Colliders,
    landmark_colliders: Colliders,
    all_colliders: Colliders,
    traffic_paths: Vec<RoadPath>,
    chunks: BTreeMap<(i16, i16), StreamTile>,
    active_bridge_decks: Vec<BridgeDeck>,

    world: WorldState,
    last_view_proj: Mat4,
    last_draw_calls: u32,
    visible_tris: u32,
}

#[wasm_bindgen]
impl GameEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(canvas_id: &str) -> Result<GameEngine, JsValue> {
        let win = web_sys::window().ok_or("Missing window")?;
        let doc = win.document().ok_or("Missing document")?;
        let canvas = doc
            .get_element_by_id(canvas_id)
            .ok_or("Canvas element not found")?
            .dyn_into::<HtmlCanvasElement>()?;

        let opts = js_sys::Object::new();
        js_sys::Reflect::set(&opts, &"antialias".into(), &true.into())?;
        js_sys::Reflect::set(&opts, &"alpha".into(), &false.into())?;
        js_sys::Reflect::set(&opts, &"stencil".into(), &false.into())?;
        js_sys::Reflect::set(&opts, &"preserveDrawingBuffer".into(), &false.into())?;
        js_sys::Reflect::set(&opts, &"powerPreference".into(), &"high-performance".into())?;

        let gl = canvas
            .get_context_with_context_options("webgl2", &opts)?
            .ok_or("WebGL2 not supported on this device")?
            .dyn_into::<GL>()?;

        let sky_prog = link_program(&gl, shaders::SKY_VERT, shaders::SKY_FRAG)?;
        let world_prog = link_program(&gl, shaders::WORLD_VERT, shaders::WORLD_FRAG)?;
        let glow_prog = link_program(&gl, shaders::GLOW_VERT, shaders::GLOW_FRAG)?;
        let part_prog = link_program(&gl, shaders::PARTICLE_VERT, shaders::PARTICLE_FRAG)?;

        let sky_vao = gl.create_vertex_array().ok_or("Failed sky VAO")?;

        let terrain = Terrain::empty();
        let terrain_mesh = upload_mesh(&gl, &terrain.build_mesh())?;
        let (lm_mb, landmark_colliders) = landmarks::build_focus_landmarks(&terrain);
        let landmarks_mesh = upload_mesh(&gl, &lm_mb)?;

        let car_mesh = upload_mesh(&gl, &mesh::build_car_chassis())?;
        let wheel_mesh = upload_mesh(&gl, &mesh::build_wheel())?;
        let cone_mesh = upload_mesh(&gl, &mesh::build_cone())?;
        let token_mesh = upload_mesh(&gl, &mesh::build_token())?;
        let beam_mesh = upload_mesh(&gl, &mesh::build_gps_beam())?;

        let traffic_meshes = [
            upload_mesh(&gl, &mesh::build_traffic_car([0.66, 0.70, 0.74]))?,
            upload_mesh(&gl, &mesh::build_traffic_car([0.74, 0.24, 0.16]))?,
            upload_mesh(&gl, &mesh::build_traffic_car([0.14, 0.42, 0.56]))?,
        ];

        let glow_vao = gl.create_vertex_array().ok_or("Failed glow VAO")?;
        gl.bind_vertex_array(Some(&glow_vao));
        let glow_buf = gl.create_buffer().ok_or("Failed glow buffer")?;
        gl.bind_buffer(GL::ARRAY_BUFFER, Some(&glow_buf));
        let glow_data = mesh::build_glow_quad();
        unsafe {
            let view = js_sys::Float32Array::view(&glow_data);
            gl.buffer_data_with_array_buffer_view(GL::ARRAY_BUFFER, &view, GL::STATIC_DRAW);
        }
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_with_i32(0, 3, GL::FLOAT, false, 20, 0);
        gl.enable_vertex_attrib_array(1);
        gl.vertex_attrib_pointer_with_i32(1, 2, GL::FLOAT, false, 20, 12);
        gl.bind_vertex_array(None);

        let part_vao = gl.create_vertex_array().ok_or("Failed particle VAO")?;
        gl.bind_vertex_array(Some(&part_vao));
        let part_buf = gl.create_buffer().ok_or("Failed particle buffer")?;
        gl.bind_buffer(GL::ARRAY_BUFFER, Some(&part_buf));
        gl.buffer_data_with_i32(GL::ARRAY_BUFFER, (MAX_PARTICLES * 8 * 4) as i32, GL::DYNAMIC_DRAW);
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_with_i32(0, 4, GL::FLOAT, false, 32, 0);
        gl.enable_vertex_attrib_array(1);
        gl.vertex_attrib_pointer_with_i32(1, 4, GL::FLOAT, false, 32, 16);
        gl.bind_vertex_array(None);

        let world_u = WorldUniforms {
            model: gl.get_uniform_location(&world_prog, "u_model"),
            view_proj: gl.get_uniform_location(&world_prog, "u_view_proj"),
            normal_mat: gl.get_uniform_location(&world_prog, "u_normal_mat"),
            camera_pos: gl.get_uniform_location(&world_prog, "u_camera_pos"),
            car_pos: gl.get_uniform_location(&world_prog, "u_car_pos"),
            mood: gl.get_uniform_location(&world_prog, "u_mood"),
            time: gl.get_uniform_location(&world_prog, "u_time"),
        };
        let sky_u = SkyUniforms {
            aspect: gl.get_uniform_location(&sky_prog, "u_aspect"),
            cam_yaw: gl.get_uniform_location(&sky_prog, "u_cam_yaw"),
            mood: gl.get_uniform_location(&sky_prog, "u_mood"),
            time: gl.get_uniform_location(&sky_prog, "u_time"),
        };
        let glow_u = GlowUniforms {
            model: gl.get_uniform_location(&glow_prog, "u_model"),
            view_proj: gl.get_uniform_location(&glow_prog, "u_view_proj"),
            color: gl.get_uniform_location(&glow_prog, "u_color"),
            alpha: gl.get_uniform_location(&glow_prog, "u_alpha"),
            kind: gl.get_uniform_location(&glow_prog, "u_kind"),
            time: gl.get_uniform_location(&glow_prog, "u_time"),
        };
        let part_u = ParticleUniforms {
            view_proj: gl.get_uniform_location(&part_prog, "u_view_proj"),
            dpr: gl.get_uniform_location(&part_prog, "u_dpr"),
        };

        gl.enable(GL::DEPTH_TEST);
        gl.depth_func(GL::LEQUAL);
        gl.enable(GL::CULL_FACE);
        gl.cull_face(GL::BACK);
        gl.clear_color(0.45, 0.62, 0.78, 1.0);

        let mut all_colliders = Colliders::new();
        all_colliders.extend_from(&landmark_colliders);

        Ok(GameEngine {
            gl,
            width: 1280.0,
            height: 720.0,
            dpr: 1.0,
            paused: false,
            quality: 2,
            sky_prog,
            sky_vao,
            sky_u,
            world_prog,
            world_u,
            glow_prog,
            glow_vao,
            glow_u,
            part_prog,
            part_vao,
            part_buf,
            part_u,
            part_scratch: Vec::with_capacity(MAX_PARTICLES * 8),
            terrain,
            terrain_mesh,
            focus_mesh: None,
            landmarks_mesh,
            car_mesh,
            wheel_mesh,
            cone_mesh,
            token_mesh,
            beam_mesh,
            traffic_meshes,
            focus_colliders: Colliders::new(),
            landmark_colliders,
            all_colliders,
            traffic_paths: Vec::new(),
            chunks: BTreeMap::new(),
            active_bridge_decks: Vec::new(),
            world: WorldState::new(),
            last_view_proj: Mat4::identity(),
            last_draw_calls: 0,
            visible_tris: 0,
        })
    }

    /// Loads high-resolution 161x161 Bistupur DEM terrain (`www/terrain.bin`, `JTRN` v1)
    /// and rebuilds the photo-matched solid DAV Bistupur campus right onto exact elevation.
    pub fn load_terrain_data(&mut self, bytes: &[u8]) -> Result<(), JsValue> {
        let terr = Terrain::from_bytes(bytes).map_err(|e| JsValue::from_str(&e))?;
        let new_t_mesh = upload_mesh(&self.gl, &terr.build_mesh())?;
        let (lm_mb, lm_col) = landmarks::build_focus_landmarks(&terr);
        let new_l_mesh = upload_mesh(&self.gl, &lm_mb)?;
        self.terrain_mesh.delete(&self.gl);
        self.landmarks_mesh.delete(&self.gl);
        self.terrain = terr;
        self.terrain_mesh = new_t_mesh;
        self.landmarks_mesh = new_l_mesh;
        self.landmark_colliders = lm_col;
        self.rebuild_colliders();
        self.world.seat_on_terrain(&self.terrain, &self.active_bridge_decks);
        Ok(())
    }

    /// Loads the complete road-cleared 1.1 km Bistupur Contractors Area (`www/focus.bin`, `JFOC` v1).
    pub fn load_focus_data(&mut self, bytes: &[u8]) -> Result<u32, JsValue> {
        let scene = focus::build_focus_scene(bytes, &self.terrain).map_err(|e| JsValue::from_str(&e))?;
        let mesh = upload_mesh(&self.gl, &scene.mesh)?;
        let tris = mesh.tri_count;
        if let Some(old) = self.focus_mesh.replace(mesh) {
            old.delete(&self.gl);
        }
        self.focus_colliders = scene.colliders;
        self.traffic_paths = scene.traffic_paths;
        self.world.traffic = world::init_road_traffic(&self.traffic_paths);
        self.rebuild_colliders();
        self.world.seat_on_terrain(&self.terrain, &self.active_bridge_decks);
        Ok(tris)
    }

    /// Seamlessly swaps to a single-binary focus district (0 = DAV Bistupur).
    pub fn load_zone(&mut self, zone_id: i32, terrain_bytes: &[u8], focus_bytes: &[u8]) -> Result<u32, JsValue> {
        let zid = if zone_id == 1 { 1 } else { 0 };
        self.clear_all_chunks();
        let terr = Terrain::from_bytes(terrain_bytes).map_err(|e| JsValue::from_str(&e))?;
        let new_t_mesh = upload_mesh(&self.gl, &terr.build_mesh())?;
        let (lm_mb, lm_col) = landmarks::build_focus_landmarks_for_zone(zid, &terr);
        let new_l_mesh = upload_mesh(&self.gl, &lm_mb)?;
        let scene = focus::build_focus_scene(focus_bytes, &terr).map_err(|e| JsValue::from_str(&e))?;
        let new_f_mesh = upload_mesh(&self.gl, &scene.mesh)?;
        let tris = new_f_mesh.tri_count + new_l_mesh.tri_count;

        self.terrain_mesh.delete(&self.gl);
        self.landmarks_mesh.delete(&self.gl);
        if let Some(old) = self.focus_mesh.replace(new_f_mesh) {
            old.delete(&self.gl);
        }
        self.terrain = terr;
        self.terrain_mesh = new_t_mesh;
        self.landmarks_mesh = new_l_mesh;
        self.landmark_colliders = lm_col;
        self.focus_colliders = scene.colliders;
        self.traffic_paths = scene.traffic_paths;
        self.world.traffic = world::init_road_traffic(&self.traffic_paths);
        self.rebuild_colliders();
        self.world.set_zone(zid);
        self.world.seat_on_terrain(&self.terrain, &self.active_bridge_decks);
        Ok(tris)
    }

    /// Switches to a multi-tile streamed zone (1 = Full Lifelike Mango + Dimna, 80 active tiles).
    pub fn load_stream_zone(&mut self, zone_id: i32, terrain_bytes: &[u8]) -> Result<(), JsValue> {
        let zid = if zone_id == 1 { 1 } else { 0 };
        self.clear_all_chunks();
        if let Some(old) = self.focus_mesh.take() {
            old.delete(&self.gl);
        }
        let terr = Terrain::from_bytes(terrain_bytes).map_err(|e| JsValue::from_str(&e))?;
        let new_t_mesh = upload_mesh(&self.gl, &terr.build_mesh())?;
        let (lm_mb, lm_col) = landmarks::build_focus_landmarks_for_zone(zid, &terr);
        let new_l_mesh = upload_mesh(&self.gl, &lm_mb)?;

        self.terrain_mesh.delete(&self.gl);
        self.landmarks_mesh.delete(&self.gl);
        self.terrain = terr;
        self.terrain_mesh = new_t_mesh;
        self.landmarks_mesh = new_l_mesh;
        self.landmark_colliders = lm_col;
        self.focus_colliders.clear();
        self.traffic_paths.clear();
        self.world.traffic.clear();
        self.rebuild_colliders();
        self.world.set_zone(zid);
        self.world.seat_on_terrain(&self.terrain, &self.active_bridge_decks);
        Ok(())
    }

    pub fn active_zone(&self) -> i32 {
        self.world.active_zone
    }

    fn rebuild_colliders(&mut self) {
        self.all_colliders.clear();
        self.all_colliders.extend_from(&self.landmark_colliders);
        self.all_colliders.extend_from(&self.focus_colliders);
        self.active_bridge_decks.clear();
        for tile in self.chunks.values() {
            self.all_colliders.extend_from(&tile.colliders);
            self.active_bridge_decks.extend_from_slice(&tile.bridge_decks);
        }
    }

    pub fn load_skyline_data(&mut self, _bytes: &[u8]) -> Result<(), JsValue> {
        Ok(())
    }

    /// Streams one `JFOC` v2 tile (`www/mango_tiles/t_{tx}_{tz}.bin`) straight into GPU VAO/VBO + solid colliders.
    pub fn ingest_chunk(&mut self, tx: i16, tz: i16, bytes: &[u8]) -> Result<u32, JsValue> {
        if let Some(old) = self.chunks.remove(&(tx, tz)) {
            old.mesh.delete(&self.gl);
        }
        let scene = focus::build_focus_scene(bytes, &self.terrain).map_err(|e| JsValue::from_str(&e))?;
        let mesh = upload_mesh(&self.gl, &scene.mesh)?;
        let tris = mesh.tri_count;
        self.chunks.insert(
            (tx, tz),
            StreamTile {
                mesh,
                colliders: scene.colliders,
                bridge_decks: scene.bridge_decks,
                traffic_paths: scene.traffic_paths,
            },
        );
        self.rebuild_colliders();
        if self.world.traffic.is_empty() && !self.chunks.is_empty() {
            let mut paths = Vec::new();
            for t in self.chunks.values() {
                paths.extend(t.traffic_paths.iter().map(|p| RoadPath {
                    cls: p.cls,
                    hw: p.hw,
                    pts: p.pts.clone(),
                }));
            }
            self.traffic_paths = paths;
            self.world.traffic = world::init_road_traffic(&self.traffic_paths);
        }
        self.world.seat_on_terrain(&self.terrain, &self.active_bridge_decks);
        Ok(tris)
    }

    pub fn has_chunk(&self, tx: i16, tz: i16) -> bool {
        self.chunks.contains_key(&(tx, tz))
    }

    pub fn evict_distant_chunks(&mut self, keep_radius: i16) {
        let cx = ((self.world.car_pos.x - 400.0) / 512.0).floor() as i16;
        let cz = ((self.world.car_pos.z + 6320.0) / 512.0).floor() as i16;
        let r = keep_radius.max(1);
        let to_drop: Vec<(i16, i16)> = self
            .chunks
            .keys()
            .copied()
            .filter(|&(tx, tz)| (tx - cx).abs() > r || (tz - cz).abs() > r)
            .collect();
        if !to_drop.is_empty() {
            for k in to_drop {
                if let Some(old) = self.chunks.remove(&k) {
                    old.mesh.delete(&self.gl);
                }
            }
            self.rebuild_colliders();
        }
    }

    pub fn clear_all_chunks(&mut self) {
        let old: Vec<StreamTile> = self.chunks.values().map(|_| ()).count().eq(&0).then(Vec::new).unwrap_or_else(|| {
            std::mem::take(&mut self.chunks).into_values().collect()
        });
        for t in old {
            t.mesh.delete(&self.gl);
        }
        self.active_bridge_decks.clear();
        self.rebuild_colliders();
    }

    pub fn collider_count(&self) -> u32 {
        (self.all_colliders.obbs.len() + self.all_colliders.circles.len()) as u32
    }

    pub fn resize(&mut self, css_w: f32, css_h: f32, dpr: f32) {
        self.width = css_w.max(1.0);
        self.height = css_h.max(1.0);
        self.dpr = dpr.clamp(0.7, 2.0);
        let pw = (self.width * self.dpr).round() as i32;
        let ph = (self.height * self.dpr).round() as i32;
        self.gl.viewport(0, 0, pw, ph);
    }

    pub fn set_input(&mut self, throttle: f32, steer: f32, drift: bool, boost: bool) {
        self.world.throttle_input = throttle.clamp(-1.0, 1.0);
        self.world.steer_input = steer.clamp(-1.0, 1.0);
        self.world.drift_input = drift;
        self.world.boost_input = boost;
    }

    pub fn start_game(&mut self) {
        self.world.start_game();
    }

    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }

    pub fn set_reduced_motion(&mut self, reduced: bool) {
        self.world.reduced_motion = reduced;
    }

    pub fn cycle_camera(&mut self) {
        self.world.cycle_camera();
    }

    pub fn cycle_mood(&mut self) -> i32 {
        self.world.cycle_mood();
        self.world.mood
    }

    pub fn cycle_quality(&mut self) -> i32 {
        self.quality = (self.quality + 1) % 3;
        self.quality
    }

    pub fn set_quality(&mut self, q: i32) {
        self.quality = q.clamp(0, 2);
    }

    pub fn toggle_headlights(&mut self) -> bool {
        self.world.headlights_on = !self.world.headlights_on;
        self.world.headlights_on
    }

    pub fn reset_car(&mut self) {
        self.world.reset_car();
        self.world.seat_on_terrain(&self.terrain, &self.active_bridge_decks);
    }

    pub fn teleport_to_district(&mut self, id: i32) {
        self.world.teleport_to_district(id);
        self.world.seat_on_terrain(&self.terrain, &self.active_bridge_decks);
    }

    pub fn teleport_to_xz(&mut self, x: f32, z: f32, yaw: f32) {
        self.world.teleport_to_xz(x, z, yaw);
        self.world.seat_on_terrain(&self.terrain, &self.active_bridge_decks);
    }

    pub fn set_gps_target(&mut self, x: f32, z: f32) {
        self.world.gps_target = Some((x, z));
    }

    pub fn clear_gps_target(&mut self) {
        self.world.gps_target = None;
    }

    pub fn height_at(&self, x: f32, z: f32) -> f32 {
        self.terrain.height_at(x, z)
    }

    pub fn step_and_render(&mut self, dt: f32) {
        if !self.paused {
            self.world.step(
                dt,
                &self.all_colliders,
                &self.terrain,
                &self.traffic_paths,
                &self.active_bridge_decks,
            );
        }
        self.render();
    }

    pub fn get_hud_state(&self) -> Box<[f32]> {
        let w = &self.world;
        let kmh = (w.speed_ms * 3.6).round();
        let heading = (-w.car_yaw * 180.0 / PI).rem_euclid(360.0);
        let (gx, gz, gactive) = match w.gps_target {
            Some((x, z)) => (x, z, 1.0),
            None => (0.0, 0.0, 0.0),
        };
        Box::new([
            kmh,
            w.gear as f32,
            w.boost_charge,
            if w.drifting { 1.0 } else { 0.0 },
            if w.boost_active { 1.0 } else { 0.0 },
            w.tokens_collected as f32,
            w.tokens.len() as f32,
            w.cones_hit as f32,
            w.active_district as f32,
            w.car_pos.x,
            w.car_pos.z,
            w.car_yaw,
            w.camera_mode as f32,
            w.ev_token as f32,
            w.ev_cone as f32,
            w.ev_wall as f32,
            w.throttle_input.abs(),
            if w.started { 1.0 } else { 0.0 },
            heading,
            w.mood as f32,
            gx,
            gz,
            gactive,
            self.quality as f32,
        ])
    }

    pub fn get_world_pins(&self) -> Box<[f32]> {
        let dists = zone_districts(self.world.active_zone);
        let mut out = Vec::with_capacity(dists.len() * 4);
        let m = &self.last_view_proj.m;
        for d in dists {
            let px = d.arch_x;
            let py = self.terrain.height_at(d.arch_x, d.arch_z) + 10.5;
            let pz = d.arch_z;
            let cx = m[0] * px + m[4] * py + m[8] * pz + m[12];
            let cy = m[1] * px + m[5] * py + m[9] * pz + m[13];
            let cw = m[3] * px + m[7] * py + m[11] * pz + m[15];
            let dist = (px - self.world.car_pos.x).hypot(pz - self.world.car_pos.z);
            if cw > 0.1 {
                let sx = (cx / cw) * 0.5 + 0.5;
                let sy = 0.5 - (cy / cw) * 0.5;
                let vis = if sx >= -0.05 && sx <= 1.05 && sy >= -0.05 && sy <= 1.05 { 1.0 } else { 0.0 };
                out.extend_from_slice(&[sx, sy, vis, dist]);
            } else {
                out.extend_from_slice(&[0.5, 0.5, 0.0, dist]);
            }
        }
        out.into_boxed_slice()
    }

    pub fn get_dynamic_map_state(&self) -> Box<[f32]> {
        let mut out = Vec::with_capacity(self.world.cones.len() * 2 + self.world.tokens.len() * 3);
        for c in &self.world.cones {
            out.push(c.x);
            out.push(c.z);
        }
        for t in &self.world.tokens {
            out.push(t.x);
            out.push(t.z);
            out.push(if t.collected { 1.0 } else { 0.0 });
        }
        out.into_boxed_slice()
    }

    pub fn triangle_count(&self) -> u32 {
        self.visible_tris
    }

    pub fn draw_call_count(&self) -> u32 {
        self.last_draw_calls
    }

    pub fn loaded_tile_count(&self) -> u32 {
        if self.focus_mesh.is_some() { 1 } else { 0 }
    }

    fn render(&mut self) {
        let gl = &self.gl;
        let w = &self.world;
        let mut draws = 0u32;
        let mut tris = 0u32;

        let aspect = (self.width / self.height).max(0.3);
        let shake = w.shake_offset();
        let eye = w.cam_pos.add(shake);
        let target = w.cam_target.add(shake.scale(0.5));
        let proj = Mat4::perspective(w.cam_fov, aspect, 0.45, 5000.0);
        let view = Mat4::look_at(eye, target, Vec3::new(0.0, 1.0, 0.0));
        let view_proj = proj.mul(view);
        self.last_view_proj = view_proj;

        let look_dir = target.sub(eye);
        let cam_yaw = look_dir.x.atan2(-look_dir.z);
        let mood_f = w.mood as f32;

        gl.clear(GL::COLOR_BUFFER_BIT | GL::DEPTH_BUFFER_BIT);

        // 1. Procedural Cloud Sky Dome
        gl.disable(GL::DEPTH_TEST);
        gl.depth_mask(false);
        gl.disable(GL::BLEND);
        gl.disable(GL::CULL_FACE);
        gl.use_program(Some(&self.sky_prog));
        gl.uniform1f(self.sky_u.aspect.as_ref(), aspect);
        gl.uniform1f(self.sky_u.cam_yaw.as_ref(), cam_yaw);
        gl.uniform1f(self.sky_u.mood.as_ref(), mood_f);
        gl.uniform1f(self.sky_u.time.as_ref(), w.time);
        gl.bind_vertex_array(Some(&self.sky_vao));
        gl.draw_arrays(GL::TRIANGLES, 0, 3);
        draws += 1;

        // 2. World shader setup
        gl.enable(GL::DEPTH_TEST);
        gl.depth_mask(true);
        gl.enable(GL::CULL_FACE);
        gl.use_program(Some(&self.world_prog));
        gl.uniform_matrix4fv_with_f32_array(self.world_u.view_proj.as_ref(), false, &view_proj.m);
        gl.uniform3f(self.world_u.camera_pos.as_ref(), eye.x, eye.y, eye.z);
        gl.uniform3f(self.world_u.car_pos.as_ref(), w.car_pos.x, w.car_pos.y + 0.7, w.car_pos.z);
        gl.uniform1f(self.world_u.mood.as_ref(), mood_f);
        gl.uniform1f(self.world_u.time.as_ref(), w.time);

        let identity = Mat4::identity();
        gl.uniform_matrix4fv_with_f32_array(self.world_u.model.as_ref(), false, &identity.m);
        gl.uniform_matrix3fv_with_f32_array(self.world_u.normal_mat.as_ref(), false, &identity.normal_mat3());

        // Exact 161x161 grass terrain + horizon apron
        draw_mesh(gl, &self.terrain_mesh);
        draws += 1;
        tris += self.terrain_mesh.tri_count;

        // Road-cleared exact Bistupur Contractors Area (roads, curbs, sidewalks, buildings, grass, water, trees, lamps)
        if let Some(fm) = &self.focus_mesh {
            draw_mesh(gl, fm);
            draws += 1;
            tris += fm.tri_count;
        }

        // Streamed full-detail lifelike Mango + Dimna tiles (houses, temples, mosques, churches, gurudwaras, shops, bridges)
        for tile in self.chunks.values() {
            draw_mesh(gl, &tile.mesh);
            draws += 1;
            tris += tile.mesh.tri_count;
        }

        // Photo-matched solid DAV Public School, Bistupur campus
        draw_mesh(gl, &self.landmarks_mesh);
        draws += 1;
        tris += self.landmarks_mesh.tri_count;

        // Ambient AI traffic cars driving strictly on real OSM roads
        for tc in &w.traffic {
            if (tc.x - w.car_pos.x).hypot(tc.z - w.car_pos.z) < 420.0 {
                let ty = self.terrain.height_at(tc.x, tc.z) + ROAD_Y_OFF;
                let tm = Mat4::translation(Vec3::new(tc.x, ty, tc.z)).mul(Mat4::rotation_y(tc.yaw));
                let m = &self.traffic_meshes[tc.color_idx];
                draw_model(gl, &self.world_u, m, tm);
                draws += 1;
                tris += m.tri_count;
            }
        }

        // Player sports coupe seated flush on exact 4-wheel ground plane + slope tilt!
        let car_base = Mat4::translation(Vec3::new(w.car_pos.x, w.car_pos.y, w.car_pos.z))
            .mul(Mat4::rotation_y(w.car_yaw))
            .mul(Mat4::rotation_x(w.ground_pitch))
            .mul(Mat4::rotation_z(w.ground_roll));
        let body_mat = car_base
            .mul(Mat4::rotation_x(w.chassis_pitch))
            .mul(Mat4::rotation_z(w.chassis_roll));
        draw_model(gl, &self.world_u, &self.car_mesh, body_mat);
        draws += 1;
        tris += self.car_mesh.tri_count;

        let wheel_offsets: [(f32, f32, f32, bool); 4] = [
            (-1.04, 0.38, -1.36, true),
            (1.04, 0.38, -1.36, true),
            (-1.04, 0.38, 1.36, false),
            (1.04, 0.38, 1.36, false),
        ];
        for (wx, wy, wz, is_front) in wheel_offsets {
            let mut wm = car_base.mul(Mat4::translation(Vec3::new(wx, wy, wz)));
            if is_front {
                wm = wm.mul(Mat4::rotation_y(-w.steer_visual));
            }
            wm = wm.mul(Mat4::rotation_x(w.wheel_spin));
            draw_model(gl, &self.world_u, &self.wheel_mesh, wm);
            draws += 1;
            tris += self.wheel_mesh.tri_count;
        }

        // Knockable cones seated flush on exact asphalt/ground surface
        for c in &w.cones {
            if (c.x - w.car_pos.x).hypot(c.z - w.car_pos.z) < 320.0 {
                let cy = self.terrain.height_at(c.x, c.z) + ROAD_Y_OFF + c.y;
                let cm = Mat4::translation(Vec3::new(c.x, cy, c.z)).mul(Mat4::rotation_x(c.tilt));
                draw_model(gl, &self.world_u, &self.cone_mesh, cm);
                draws += 1;
                tris += self.cone_mesh.tri_count;
            }
        }

        // Boost crystals
        for t in &w.tokens {
            if !t.collected && (t.x - w.car_pos.x).hypot(t.z - w.car_pos.z) < 420.0 {
                let ty = self.terrain.height_at(t.x, t.z);
                let bob = ty + 1.45 + (w.time * 2.8 + t.phase).sin() * 0.25;
                let tm = Mat4::translation(Vec3::new(t.x, bob, t.z)).mul(Mat4::rotation_y(w.time * 1.9 + t.phase));
                draw_model(gl, &self.world_u, &self.token_mesh, tm);
                draws += 1;
                tris += self.token_mesh.tri_count;
            }
        }

        // 3. Additive glow overlays
        gl.enable(GL::BLEND);
        gl.depth_mask(false);
        gl.disable(GL::CULL_FACE);

        if let Some((gx, gz)) = w.gps_target {
            gl.blend_func(GL::SRC_ALPHA, GL::ONE);
            let gy = self.terrain.height_at(gx, gz);
            let bm = Mat4::translation(Vec3::new(gx, gy, gz)).mul(Mat4::rotation_y(w.time * 1.2));
            draw_model(gl, &self.world_u, &self.beam_mesh, bm);
            draws += 1;
            tris += self.beam_mesh.tri_count;
        }

        gl.use_program(Some(&self.glow_prog));
        gl.uniform_matrix4fv_with_f32_array(self.glow_u.view_proj.as_ref(), false, &view_proj.m);
        gl.uniform1f(self.glow_u.time.as_ref(), w.time);
        gl.bind_vertex_array(Some(&self.glow_vao));

        // Grounded soft car contact shadow right beneath tires (y = +0.025 above asphalt)
        gl.blend_func(GL::SRC_ALPHA, GL::ONE_MINUS_SRC_ALPHA);
        let shadow_mat = car_base
            .mul(Mat4::translation(Vec3::new(0.0, 0.025, 0.0)))
            .mul(Mat4::scale(Vec3::new(1.56, 1.0, 2.88)));
        gl.uniform_matrix4fv_with_f32_array(self.glow_u.model.as_ref(), false, &shadow_mat.m);
        gl.uniform3f(self.glow_u.color.as_ref(), 0.005, 0.008, 0.015);
        gl.uniform1f(self.glow_u.alpha.as_ref(), 0.72);
        gl.uniform1f(self.glow_u.kind.as_ref(), 0.0);
        gl.draw_arrays(GL::TRIANGLES, 0, 6);
        draws += 1;

        gl.blend_func(GL::SRC_ALPHA, GL::ONE);
        if w.boost_active {
            let under_mat = car_base
                .mul(Mat4::translation(Vec3::new(0.0, 0.04, 0.0)))
                .mul(Mat4::scale(Vec3::new(1.85, 1.0, 3.0)));
            gl.uniform_matrix4fv_with_f32_array(self.glow_u.model.as_ref(), false, &under_mat.m);
            gl.uniform3f(self.glow_u.color.as_ref(), 0.95, 0.56, 0.18);
            gl.uniform1f(self.glow_u.alpha.as_ref(), 0.48);
            gl.uniform1f(self.glow_u.kind.as_ref(), 0.0);
            gl.draw_arrays(GL::TRIANGLES, 0, 6);
            draws += 1;
        }

        if w.headlights_on && w.mood > 0 {
            for side in [-0.72_f32, 0.72_f32] {
                let beam_mat = car_base
                    .mul(Mat4::translation(Vec3::new(side, 0.06, -6.4)))
                    .mul(Mat4::scale(Vec3::new(1.75, 1.0, 4.4)));
                gl.uniform_matrix4fv_with_f32_array(self.glow_u.model.as_ref(), false, &beam_mat.m);
                gl.uniform3f(self.glow_u.color.as_ref(), 1.0, 0.88, 0.65);
                gl.uniform1f(self.glow_u.alpha.as_ref(), if w.mood == 3 { 0.48 } else { 0.32 });
                gl.uniform1f(self.glow_u.kind.as_ref(), 2.0);
                gl.draw_arrays(GL::TRIANGLES, 0, 6);
                draws += 1;
            }
        }

        // Subtle glowing ring marker ONLY at non-spawn anchor pads when driving close
        for d in zone_districts(w.active_zone) {
            if d.id == 0 || (d.pad_x - w.car_pos.x).hypot(d.pad_z - w.car_pos.z) > 220.0 {
                continue;
            }
            let py = self.terrain.height_at(d.pad_x, d.pad_z) + ROAD_Y_OFF + 0.04;
            let active = w.active_district == d.id as i32;
            let rad = if active { 6.5 } else { 5.4 };
            let pm = Mat4::translation(Vec3::new(d.pad_x, py, d.pad_z)).mul(Mat4::scale(Vec3::new(rad, 1.0, rad)));
            gl.uniform_matrix4fv_with_f32_array(self.glow_u.model.as_ref(), false, &pm.m);
            gl.uniform3f(self.glow_u.color.as_ref(), d.accent[0], d.accent[1], d.accent[2]);
            gl.uniform1f(self.glow_u.alpha.as_ref(), if active { 0.72 } else { 0.38 });
            gl.uniform1f(self.glow_u.kind.as_ref(), 1.0);
            gl.draw_arrays(GL::TRIANGLES, 0, 6);
            draws += 1;
        }

        // 4. Particles
        self.part_scratch.clear();
        let mut active_pts = 0i32;
        for p in &w.particles {
            if p.life > 0.0 {
                let norm = (p.life / p.max_life).clamp(0.0, 1.0);
                self.part_scratch.extend_from_slice(&[p.x, p.y, p.z, norm, p.col[0], p.col[1], p.col[2], p.size]);
                active_pts += 1;
            }
        }
        if active_pts > 0 {
            gl.use_program(Some(&self.part_prog));
            gl.uniform_matrix4fv_with_f32_array(self.part_u.view_proj.as_ref(), false, &view_proj.m);
            gl.uniform1f(self.part_u.dpr.as_ref(), self.dpr);
            gl.bind_vertex_array(Some(&self.part_vao));
            gl.bind_buffer(GL::ARRAY_BUFFER, Some(&self.part_buf));
            unsafe {
                let view = js_sys::Float32Array::view(&self.part_scratch);
                gl.buffer_sub_data_with_i32_and_array_buffer_view(GL::ARRAY_BUFFER, 0, &view);
            }
            gl.draw_arrays(GL::POINTS, 0, active_pts);
            draws += 1;
        }

        gl.depth_mask(true);
        gl.disable(GL::BLEND);
        gl.enable(GL::CULL_FACE);
        self.last_draw_calls = draws;
        self.visible_tris = tris;
    }
}

fn draw_model(gl: &GL, u: &WorldUniforms, mesh: &GpuMesh, model: Mat4) {
    gl.uniform_matrix4fv_with_f32_array(u.model.as_ref(), false, &model.m);
    gl.uniform_matrix3fv_with_f32_array(u.normal_mat.as_ref(), false, &model.normal_mat3());
    draw_mesh(gl, mesh);
}

fn draw_mesh(gl: &GL, mesh: &GpuMesh) {
    gl.bind_vertex_array(Some(&mesh.vao));
    gl.draw_elements_with_i32(GL::TRIANGLES, mesh.index_count, GL::UNSIGNED_INT, 0);
}

fn upload_mesh(gl: &GL, builder: &MeshBuilder) -> Result<GpuMesh, JsValue> {
    let vao = gl.create_vertex_array().ok_or("Failed to create VAO")?;
    gl.bind_vertex_array(Some(&vao));

    let vbo = gl.create_buffer().ok_or("Failed to create VBO")?;
    gl.bind_buffer(GL::ARRAY_BUFFER, Some(&vbo));
    unsafe {
        let view = js_sys::Float32Array::view(&builder.vertices);
        gl.buffer_data_with_array_buffer_view(GL::ARRAY_BUFFER, &view, GL::STATIC_DRAW);
    }

    let ebo = gl.create_buffer().ok_or("Failed to create EBO")?;
    gl.bind_buffer(GL::ELEMENT_ARRAY_BUFFER, Some(&ebo));
    unsafe {
        let view = js_sys::Uint32Array::view(&builder.indices);
        gl.buffer_data_with_array_buffer_view(GL::ELEMENT_ARRAY_BUFFER, &view, GL::STATIC_DRAW);
    }

    let stride = 10 * 4;
    gl.enable_vertex_attrib_array(0);
    gl.vertex_attrib_pointer_with_i32(0, 3, GL::FLOAT, false, stride, 0);
    gl.enable_vertex_attrib_array(1);
    gl.vertex_attrib_pointer_with_i32(1, 3, GL::FLOAT, false, stride, 12);
    gl.enable_vertex_attrib_array(2);
    gl.vertex_attrib_pointer_with_i32(2, 3, GL::FLOAT, false, stride, 24);
    gl.enable_vertex_attrib_array(3);
    gl.vertex_attrib_pointer_with_i32(3, 1, GL::FLOAT, false, stride, 36);

    gl.bind_vertex_array(None);
    Ok(GpuMesh {
        vao,
        vbo,
        ebo,
        index_count: builder.indices.len() as i32,
        tri_count: (builder.indices.len() / 3) as u32,
    })
}

fn compile_shader(gl: &GL, kind: u32, src: &str) -> Result<WebGlShader, String> {
    let sh = gl.create_shader(kind).ok_or("Failed creating shader")?;
    gl.shader_source(&sh, src);
    gl.compile_shader(&sh);
    if gl.get_shader_parameter(&sh, GL::COMPILE_STATUS).as_bool().unwrap_or(false) {
        Ok(sh)
    } else {
        Err(gl.get_shader_info_log(&sh).unwrap_or_else(|| "Shader compile failed".into()))
    }
}

fn link_program(gl: &GL, vert_src: &str, frag_src: &str) -> Result<WebGlProgram, JsValue> {
    let vs = compile_shader(gl, GL::VERTEX_SHADER, vert_src).map_err(|e| JsValue::from_str(&e))?;
    let fs = compile_shader(gl, GL::FRAGMENT_SHADER, frag_src).map_err(|e| JsValue::from_str(&e))?;
    let prog = gl.create_program().ok_or("Failed creating program")?;
    gl.attach_shader(&prog, &vs);
    gl.attach_shader(&prog, &fs);
    gl.link_program(&prog);
    gl.delete_shader(Some(&vs));
    gl.delete_shader(Some(&fs));
    if gl.get_program_parameter(&prog, GL::LINK_STATUS).as_bool().unwrap_or(false) {
        Ok(prog)
    } else {
        Err(JsValue::from_str(&gl.get_program_info_log(&prog).unwrap_or_else(|| "Program link failed".into())))
    }
}
