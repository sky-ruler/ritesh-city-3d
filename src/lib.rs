//! RITESH.CITY — Pure Rust + WebGL2 + WebAssembly open-world driving portfolio.
//! Zero JavaScript 3D libraries.

mod math;
mod mesh;
mod shaders;
mod world;

use std::f32::consts::PI;

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{
    HtmlCanvasElement, WebGl2RenderingContext as GL, WebGlProgram, WebGlShader,
    WebGlUniformLocation, WebGlVertexArrayObject,
};

use math::{Mat4, Vec3};
use mesh::MeshBuilder;
use world::{WorldState, DISTRICTS, MAX_PARTICLES};

struct GpuMesh {
    vao: WebGlVertexArrayObject,
    index_count: i32,
    tri_count: u32,
}

struct WorldUniforms {
    model: Option<WebGlUniformLocation>,
    view_proj: Option<WebGlUniformLocation>,
    normal_mat: Option<WebGlUniformLocation>,
    camera_pos: Option<WebGlUniformLocation>,
    car_pos: Option<WebGlUniformLocation>,
}

struct SkyUniforms {
    aspect: Option<WebGlUniformLocation>,
    cam_yaw: Option<WebGlUniformLocation>,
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
    part_buf: web_sys::WebGlBuffer,
    part_u: ParticleUniforms,
    part_scratch: Vec<f32>,

    city_mesh: GpuMesh,
    car_mesh: GpuMesh,
    wheel_mesh: GpuMesh,
    cone_mesh: GpuMesh,
    token_mesh: GpuMesh,
    ring_mesh: GpuMesh,

    world: WorldState,
    last_view_proj: Mat4,
    last_draw_calls: u32,
    total_tris: u32,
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

        // Compile shader programs
        let sky_prog = link_program(&gl, shaders::SKY_VERT, shaders::SKY_FRAG)?;
        let world_prog = link_program(&gl, shaders::WORLD_VERT, shaders::WORLD_FRAG)?;
        let glow_prog = link_program(&gl, shaders::GLOW_VERT, shaders::GLOW_FRAG)?;
        let part_prog = link_program(&gl, shaders::PARTICLE_VERT, shaders::PARTICLE_FRAG)?;

        // Sky VAO (fullscreen triangle via gl_VertexID)
        let sky_vao = gl.create_vertex_array().ok_or("Failed sky VAO")?;

        // Upload static batched city + vehicles + props
        let (city_builder, colliders) = world::build_city_static();
        let city_mesh = upload_mesh(&gl, &city_builder)?;
        let car_mesh = upload_mesh(&gl, &mesh::build_car_chassis())?;
        let wheel_mesh = upload_mesh(&gl, &mesh::build_wheel())?;
        let cone_mesh = upload_mesh(&gl, &mesh::build_cone())?;
        let token_mesh = upload_mesh(&gl, &mesh::build_token())?;
        let ring_mesh = upload_mesh(&gl, &mesh::build_beacon_ring())?;

        let total_tris = city_mesh.tri_count
            + car_mesh.tri_count
            + wheel_mesh.tri_count * 4
            + cone_mesh.tri_count * 18
            + token_mesh.tri_count * 10
            + ring_mesh.tri_count;

        // Glow quad VAO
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

        // Dynamic particle VAO
        let part_vao = gl.create_vertex_array().ok_or("Failed particle VAO")?;
        gl.bind_vertex_array(Some(&part_vao));
        let part_buf = gl.create_buffer().ok_or("Failed particle buffer")?;
        gl.bind_buffer(GL::ARRAY_BUFFER, Some(&part_buf));
        gl.buffer_data_with_i32(
            GL::ARRAY_BUFFER,
            (MAX_PARTICLES * 8 * 4) as i32,
            GL::DYNAMIC_DRAW,
        );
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
        };
        let sky_u = SkyUniforms {
            aspect: gl.get_uniform_location(&sky_prog, "u_aspect"),
            cam_yaw: gl.get_uniform_location(&sky_prog, "u_cam_yaw"),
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
        gl.clear_color(0.012, 0.025, 0.048, 1.0);

        Ok(GameEngine {
            gl,
            width: 1280.0,
            height: 720.0,
            dpr: 1.0,
            paused: false,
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
            city_mesh,
            car_mesh,
            wheel_mesh,
            cone_mesh,
            token_mesh,
            ring_mesh,
            world: WorldState::new(colliders),
            last_view_proj: Mat4::identity(),
            last_draw_calls: 0,
            total_tris,
        })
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

    pub fn reset_car(&mut self) {
        self.world.reset_car();
    }

    pub fn teleport_to_district(&mut self, id: i32) {
        self.world.teleport_to_district(id);
    }

    pub fn step_and_render(&mut self, dt: f32) {
        if !self.paused {
            self.world.step(dt);
        }
        self.render();
    }

    pub fn get_hud_state(&self) -> Box<[f32]> {
        let w = &self.world;
        let kmh = (w.speed_ms * 3.8).round();
        let heading = (-w.car_yaw * 180.0 / PI).rem_euclid(360.0);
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
        ])
    }

    pub fn get_world_pins(&self) -> Box<[f32]> {
        let mut out = Vec::with_capacity(DISTRICTS.len() * 4);
        let m = &self.last_view_proj.m;
        for d in &DISTRICTS {
            let px = d.arch_x;
            let py = 6.9;
            let pz = d.arch_z;
            let cx = m[0] * px + m[4] * py + m[8] * pz + m[12];
            let cy = m[1] * px + m[5] * py + m[9] * pz + m[13];
            let cw = m[3] * px + m[7] * py + m[11] * pz + m[15];
            let dx = px - self.world.car_pos.x;
            let dz = pz - self.world.car_pos.z;
            let dist = (dx * dx + dz * dz).sqrt();
            if cw > 0.1 {
                let nx = cx / cw;
                let ny = cy / cw;
                let sx = nx * 0.5 + 0.5;
                let sy = 0.5 - ny * 0.5;
                let vis = if sx >= -0.05 && sx <= 1.05 && sy >= -0.05 && sy <= 1.05 {
                    1.0
                } else {
                    0.0
                };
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
        self.total_tris
    }

    pub fn draw_call_count(&self) -> u32 {
        self.last_draw_calls
    }

    fn render(&mut self) {
        let gl = &self.gl;
        let w = &self.world;
        let mut draws = 0u32;

        let aspect = (self.width / self.height).max(0.3);
        let shake = w.shake_offset();
        let eye = w.cam_pos.add(shake);
        let target = w.cam_target.add(shake.scale(0.5));
        let proj = Mat4::perspective(w.cam_fov, aspect, 0.4, 290.0);
        let view = Mat4::look_at(eye, target, Vec3::new(0.0, 1.0, 0.0));
        let view_proj = proj.mul(view);
        self.last_view_proj = view_proj;

        let look_dir = target.sub(eye);
        let cam_yaw = look_dir.x.atan2(-look_dir.z);

        gl.clear(GL::COLOR_BUFFER_BIT | GL::DEPTH_BUFFER_BIT);

        // 1. Coastal dusk sky dome
        gl.disable(GL::DEPTH_TEST);
        gl.depth_mask(false);
        gl.disable(GL::BLEND);
        gl.disable(GL::CULL_FACE);
        gl.use_program(Some(&self.sky_prog));
        gl.uniform1f(self.sky_u.aspect.as_ref(), aspect);
        gl.uniform1f(self.sky_u.cam_yaw.as_ref(), cam_yaw);
        gl.bind_vertex_array(Some(&self.sky_vao));
        gl.draw_arrays(GL::TRIANGLES, 0, 3);
        draws += 1;

        // 2. Opaque 3D city + vehicles + cones + tokens + central beacon ring
        gl.enable(GL::DEPTH_TEST);
        gl.depth_mask(true);
        gl.enable(GL::CULL_FACE);
        gl.use_program(Some(&self.world_prog));
        gl.uniform_matrix4fv_with_f32_array(
            self.world_u.view_proj.as_ref(),
            false,
            &view_proj.m,
        );
        gl.uniform3f(self.world_u.camera_pos.as_ref(), eye.x, eye.y, eye.z);
        gl.uniform3f(
            self.world_u.car_pos.as_ref(),
            w.car_pos.x,
            w.car_pos.y + 0.65,
            w.car_pos.z,
        );

        // Static batched city (1 draw call!)
        let identity = Mat4::identity();
        gl.uniform_matrix4fv_with_f32_array(self.world_u.model.as_ref(), false, &identity.m);
        gl.uniform_matrix3fv_with_f32_array(
            self.world_u.normal_mat.as_ref(),
            false,
            &identity.normal_mat3(),
        );
        draw_mesh(gl, &self.city_mesh);
        draws += 1;

        // Rotating cyan beacon ring above central RK monument
        let ring_bob = (w.time * 1.4).sin() * 0.25;
        let ring_mat = Mat4::translation(Vec3::new(0.0, 7.6 + ring_bob, 0.0))
            .mul(Mat4::rotation_y(w.time * 0.55))
            .mul(Mat4::rotation_x(0.28));
        draw_model(gl, &self.world_u, &self.ring_mesh, ring_mat);
        draws += 1;

        // Articulated sports coupe chassis
        let car_base = Mat4::translation(Vec3::new(w.car_pos.x, w.car_pos.y, w.car_pos.z))
            .mul(Mat4::rotation_y(w.car_yaw));
        let body_mat = car_base
            .mul(Mat4::rotation_x(w.chassis_pitch))
            .mul(Mat4::rotation_z(w.chassis_roll));
        draw_model(gl, &self.world_u, &self.car_mesh, body_mat);
        draws += 1;

        // 4 individually steered & rolling wheels (front = -Z)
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
        }

        // 18 knockable physics traffic cones
        for c in &w.cones {
            let cm = Mat4::translation(Vec3::new(c.x, c.y, c.z))
                .mul(Mat4::rotation_y(c.yaw))
                .mul(Mat4::rotation_x(c.tilt));
            draw_model(gl, &self.world_u, &self.cone_mesh, cm);
            draws += 1;
        }

        // Uncollected spinning boost crystals
        for t in &w.tokens {
            if t.collected {
                continue;
            }
            let bob = 1.25 + (w.time * 2.8 + t.phase).sin() * 0.28;
            let tm = Mat4::translation(Vec3::new(t.x, bob, t.z))
                .mul(Mat4::rotation_y(w.time * 1.9 + t.phase));
            draw_model(gl, &self.world_u, &self.token_mesh, tm);
            draws += 1;
        }

        // 3. Ground contact drop shadow + additive glowing drive-in pads & headlights
        gl.enable(GL::BLEND);
        gl.depth_mask(false);
        gl.disable(GL::CULL_FACE);
        gl.use_program(Some(&self.glow_prog));
        gl.uniform_matrix4fv_with_f32_array(
            self.glow_u.view_proj.as_ref(),
            false,
            &view_proj.m,
        );
        gl.uniform1f(self.glow_u.time.as_ref(), w.time);
        gl.bind_vertex_array(Some(&self.glow_vao));

        // Soft contact shadow directly under coupe
        gl.blend_func(GL::SRC_ALPHA, GL::ONE_MINUS_SRC_ALPHA);
        let shadow_mat = car_base
            .mul(Mat4::translation(Vec3::new(0.0, 0.095, 0.0)))
            .mul(Mat4::scale(Vec3::new(1.65, 1.0, 3.05)));
        gl.uniform_matrix4fv_with_f32_array(self.glow_u.model.as_ref(), false, &shadow_mat.m);
        gl.uniform3f(self.glow_u.color.as_ref(), 0.005, 0.008, 0.015);
        gl.uniform1f(self.glow_u.alpha.as_ref(), 0.72);
        gl.uniform1f(self.glow_u.kind.as_ref(), 0.0);
        gl.draw_arrays(GL::TRIANGLES, 0, 6);
        draws += 1;

        // Switch to additive blending for emissive pools, pads & beams
        gl.blend_func(GL::SRC_ALPHA, GL::ONE);

        // Cyan car underglow pool
        let under_mat = car_base
            .mul(Mat4::translation(Vec3::new(0.0, 0.09, 0.0)))
            .mul(Mat4::scale(Vec3::new(1.9, 1.0, 3.1)));
        gl.uniform_matrix4fv_with_f32_array(self.glow_u.model.as_ref(), false, &under_mat.m);
        if w.boost_active {
            gl.uniform3f(self.glow_u.color.as_ref(), 0.95, 0.56, 0.18);
            gl.uniform1f(self.glow_u.alpha.as_ref(), 0.52);
        } else {
            gl.uniform3f(self.glow_u.color.as_ref(), 0.13, 0.85, 0.96);
            gl.uniform1f(self.glow_u.alpha.as_ref(), 0.34);
        }
        gl.uniform1f(self.glow_u.kind.as_ref(), 0.0);
        gl.draw_arrays(GL::TRIANGLES, 0, 6);
        draws += 1;

        // Twin projected headlight cones forward onto asphalt (-Z)
        for side in [-0.72_f32, 0.72_f32] {
            let beam_mat = car_base
                .mul(Mat4::translation(Vec3::new(side, 0.10, -5.8)))
                .mul(Mat4::scale(Vec3::new(1.55, 1.0, 3.9)));
            gl.uniform_matrix4fv_with_f32_array(self.glow_u.model.as_ref(), false, &beam_mat.m);
            gl.uniform3f(self.glow_u.color.as_ref(), 1.0, 0.88, 0.65);
            gl.uniform1f(self.glow_u.alpha.as_ref(), 0.36);
            gl.uniform1f(self.glow_u.kind.as_ref(), 2.0);
            gl.draw_arrays(GL::TRIANGLES, 0, 6);
            draws += 1;
        }

        // 6 pulsing drive-in district pads
        for d in &DISTRICTS {
            let active = w.active_district == d.id as i32;
            let rad = if active { 4.9 } else { 4.4 };
            let pm = Mat4::translation(Vec3::new(d.pad_x, 0.105, d.pad_z))
                .mul(Mat4::scale(Vec3::new(rad, 1.0, rad)));
            gl.uniform_matrix4fv_with_f32_array(self.glow_u.model.as_ref(), false, &pm.m);
            gl.uniform3f(self.glow_u.color.as_ref(), d.accent[0], d.accent[1], d.accent[2]);
            gl.uniform1f(self.glow_u.alpha.as_ref(), if active { 0.85 } else { 0.56 });
            gl.uniform1f(self.glow_u.kind.as_ref(), 1.0);
            gl.draw_arrays(GL::TRIANGLES, 0, 6);
            draws += 1;
        }

        // Soft glowing ground pools beneath uncollected boost tokens
        gl.uniform1f(self.glow_u.kind.as_ref(), 0.0);
        for t in &w.tokens {
            if t.collected {
                continue;
            }
            let pm = Mat4::translation(Vec3::new(t.x, 0.10, t.z))
                .mul(Mat4::scale(Vec3::new(2.0, 1.0, 2.0)));
            gl.uniform_matrix4fv_with_f32_array(self.glow_u.model.as_ref(), false, &pm.m);
            gl.uniform3f(self.glow_u.color.as_ref(), 0.13, 0.85, 0.96);
            gl.uniform1f(self.glow_u.alpha.as_ref(), 0.36);
            gl.draw_arrays(GL::TRIANGLES, 0, 6);
            draws += 1;
        }

        // 4. Dynamic GPU particle points (tire smoke, boost flames, cone sparks, token bursts)
        self.part_scratch.clear();
        let mut active_pts = 0i32;
        for p in &w.particles {
            if p.life > 0.0 {
                let norm = (p.life / p.max_life).clamp(0.0, 1.0);
                self.part_scratch.extend_from_slice(&[
                    p.x, p.y, p.z, norm, p.col[0], p.col[1], p.col[2], p.size,
                ]);
                active_pts += 1;
            }
        }
        if active_pts > 0 {
            gl.use_program(Some(&self.part_prog));
            gl.uniform_matrix4fv_with_f32_array(
                self.part_u.view_proj.as_ref(),
                false,
                &view_proj.m,
            );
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

        // Restore defaults cleanly
        gl.depth_mask(true);
        gl.disable(GL::BLEND);
        gl.enable(GL::CULL_FACE);
        self.last_draw_calls = draws;
    }
}

fn draw_model(gl: &GL, u: &WorldUniforms, mesh: &GpuMesh, model: Mat4) {
    gl.uniform_matrix4fv_with_f32_array(u.model.as_ref(), false, &model.m);
    gl.uniform_matrix3fv_with_f32_array(u.normal_mat.as_ref(), false, &model.normal_mat3());
    draw_mesh(gl, mesh);
}

fn draw_mesh(gl: &GL, mesh: &GpuMesh) {
    gl.bind_vertex_array(Some(&mesh.vao));
    gl.draw_elements_with_i32(GL::TRIANGLES, mesh.index_count, GL::UNSIGNED_SHORT, 0);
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
        let view = js_sys::Uint16Array::view(&builder.indices);
        gl.buffer_data_with_array_buffer_view(GL::ELEMENT_ARRAY_BUFFER, &view, GL::STATIC_DRAW);
    }

    // Stride = 10 floats * 4 bytes = 40 bytes
    let stride = 40;
    gl.enable_vertex_attrib_array(0);
    gl.vertex_attrib_pointer_with_i32(0, 3, GL::FLOAT, false, stride, 0);
    gl.enable_vertex_attrib_array(1);
    gl.vertex_attrib_pointer_with_i32(1, 3, GL::FLOAT, false, stride, 12);
    gl.enable_vertex_attrib_array(2);
    gl.vertex_attrib_pointer_with_i32(2, 3, GL::FLOAT, false, stride, 24);
    gl.enable_vertex_attrib_array(3);
    gl.vertex_attrib_pointer_with_i32(3, 1, GL::FLOAT, false, stride, 36);

    gl.bind_vertex_array(None);
    let idx_count = builder.indices.len() as i32;
    Ok(GpuMesh {
        vao,
        index_count: idx_count,
        tri_count: (idx_count / 3) as u32,
    })
}

fn compile_shader(gl: &GL, shader_type: u32, src: &str) -> Result<WebGlShader, JsValue> {
    let shader = gl.create_shader(shader_type).ok_or("Failed to create shader")?;
    gl.shader_source(&shader, src);
    gl.compile_shader(&shader);
    if gl
        .get_shader_parameter(&shader, GL::COMPILE_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        Ok(shader)
    } else {
        let log = gl
            .get_shader_info_log(&shader)
            .unwrap_or_else(|| "Unknown shader compile error".into());
        Err(JsValue::from_str(&log))
    }
}

fn link_program(gl: &GL, vert_src: &str, frag_src: &str) -> Result<WebGlProgram, JsValue> {
    let vert = compile_shader(gl, GL::VERTEX_SHADER, vert_src)?;
    let frag = compile_shader(gl, GL::FRAGMENT_SHADER, frag_src)?;
    let prog = gl.create_program().ok_or("Failed to create program")?;
    gl.attach_shader(&prog, &vert);
    gl.attach_shader(&prog, &frag);
    gl.link_program(&prog);
    if gl
        .get_program_parameter(&prog, GL::LINK_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        Ok(prog)
    } else {
        let log = gl
            .get_program_info_log(&prog)
            .unwrap_or_else(|| "Unknown program link error".into());
        Err(JsValue::from_str(&log))
    }
}
