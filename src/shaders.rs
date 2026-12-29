//! GLSL ES 3.00 shaders for RITESH.CITY Max-Detail Jamshedpur 3D Clone.
//! Features:
//!   - 4 live sky moods (0 = Golden Daylight default, 1 = Coastal Dusk, 2 = Vice City Sunset, 3 = Midnight Neon)
//!   - Layered drifting FBM clouds + atmospheric sun halo + pinpoint stars
//!   - Procedural world-space textures (zero external PNG downloads):
//!       v_emit == -1.0 -> Animated river/lake water with sky reflection & sun glints
//!       v_emit == -2.0 -> Grained asphalt roads with subtle tire tracks
//!       v_emit == -3.0 -> Procedural multi-storey architectural window facades
//!       v_emit >= 0.0  -> Terrain/landmarks/trees/cars/emissive signs

pub const SKY_VERT: &str = r#"#version 300 es
precision highp float;

const vec2 POS[3] = vec2[3](
    vec2(-1.0, -1.0),
    vec2( 3.0, -1.0),
    vec2(-1.0,  3.0)
);

out vec2 v_uv;

void main() {
    vec2 p = POS[gl_VertexID];
    v_uv = p * 0.5 + 0.5;
    gl_Position = vec4(p, 0.9999, 1.0);
}
"#;

pub const SKY_FRAG: &str = r#"#version 300 es
precision highp float;

in vec2 v_uv;
uniform float u_aspect;
uniform float u_cam_yaw;
uniform float u_mood; // 0 = Golden Daylight, 1 = Coastal Dusk, 2 = Vice City Sunset, 3 = Midnight Neon
uniform float u_time;

out vec4 fragColor;

float hash12(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

float noise2(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    vec2 u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash12(i), hash12(i + vec2(1.0, 0.0)), u.x),
        mix(hash12(i + vec2(0.0, 1.0)), hash12(i + vec2(1.0, 1.0)), u.x),
        u.y
    );
}

float fbm(vec2 p) {
    float v = 0.0;
    float a = 0.5;
    mat2 rot = mat2(0.8, 0.6, -0.6, 0.8);
    for (int i = 0; i < 4; i++) {
        v += a * noise2(p);
        p = rot * p * 2.05;
        a *= 0.5;
    }
    return v;
}

void main() {
    vec2 uv = v_uv;

    // 0: Golden Afternoon Daylight (default so every road, roof, school & hill reads crisply!)
    vec3 zenith    = vec3(0.11, 0.30, 0.62);
    vec3 midsky    = vec3(0.32, 0.54, 0.78);
    vec3 horizon   = vec3(0.76, 0.72, 0.64);
    vec3 sun_tint  = vec3(1.55, 1.25, 0.88);
    vec3 glow_tint = vec3(1.15, 0.78, 0.42);
    vec3 cloud_lit = vec3(1.05, 0.96, 0.88);
    vec3 cloud_shd = vec3(0.46, 0.54, 0.66);
    float cloud_amt = 1.0;
    float star_amt  = 0.0;

    if (u_mood > 0.5 && u_mood < 1.5) {
        // 1: Coastal Dusk
        zenith    = vec3(0.025, 0.052, 0.11);
        midsky    = vec3(0.085, 0.13, 0.22);
        horizon   = vec3(0.42, 0.22, 0.14);
        sun_tint  = vec3(1.25, 0.74, 0.38);
        glow_tint = vec3(0.92, 0.42, 0.16);
        cloud_lit = vec3(0.72, 0.38, 0.24);
        cloud_shd = vec3(0.09, 0.12, 0.20);
        cloud_amt = 0.85;
        star_amt  = 0.45;
    } else if (u_mood >= 1.5 && u_mood < 2.5) {
        // 2: Vice City Sunset
        zenith    = vec3(0.065, 0.032, 0.145);
        midsky    = vec3(0.32, 0.095, 0.20);
        horizon   = vec3(0.86, 0.30, 0.14);
        sun_tint  = vec3(1.45, 0.82, 0.36);
        glow_tint = vec3(1.10, 0.32, 0.48);
        cloud_lit = vec3(1.02, 0.44, 0.34);
        cloud_shd = vec3(0.20, 0.08, 0.20);
        cloud_amt = 0.95;
        star_amt  = 0.18;
    } else if (u_mood >= 2.5) {
        // 3: Midnight Neon
        zenith    = vec3(0.008, 0.015, 0.035);
        midsky    = vec3(0.018, 0.034, 0.072);
        horizon   = vec3(0.055, 0.092, 0.14);
        sun_tint  = vec3(0.82, 0.92, 1.05);
        glow_tint = vec3(0.16, 0.48, 0.68);
        cloud_lit = vec3(0.12, 0.18, 0.28);
        cloud_shd = vec3(0.02, 0.035, 0.065);
        cloud_amt = 0.42;
        star_amt  = 1.25;
    }

    vec3 ground_haze = horizon * 0.62;
    vec3 sky = mix(horizon, midsky, smoothstep(0.45, 0.68, uv.y));
    sky = mix(sky, zenith, smoothstep(0.56, 0.99, uv.y));
    vec3 col = mix(ground_haze, sky, smoothstep(0.39, 0.48, uv.y));

    // Sun or Moon shifting smoothly with camera heading
    float sun_x = fract(0.68 - u_cam_yaw * 0.15915);
    float sun_y = u_mood < 0.5 ? 0.67 : (u_mood >= 2.5 ? 0.70 : 0.53);
    vec2 sd = (uv - vec2(sun_x, sun_y)) * vec2(u_aspect, 1.0);
    float d = length(sd);
    float sun_glow = exp(-d * d * (u_mood >= 2.5 ? 18.0 : 6.5));
    float sun_disc = 1.0 - smoothstep(0.032, 0.042, d);
    col += glow_tint * sun_glow * (u_mood < 0.5 ? 0.45 : 0.58);
    col += sun_tint * sun_disc * 0.95;

    // Layered drifting clouds projected above horizon
    if (uv.y > 0.44 && cloud_amt > 0.05) {
        float proj_z = max(0.09, (uv.y - 0.415) * 1.65);
        vec2 c_uv = vec2((uv.x - 0.5) * u_aspect * 1.9 / proj_z + u_cam_yaw * 1.15, 1.8 / proj_z);
        c_uv += vec2(u_time * 0.014, u_time * 0.005);
        float c1 = fbm(c_uv * 0.62);
        float c2 = fbm(c_uv * 1.4 + vec2(4.2, 1.7));
        float density = smoothstep(0.47, 0.74, c1 * 0.78 + c2 * 0.28);
        float fade = smoothstep(0.45, 0.56, uv.y) * (1.0 - smoothstep(0.88, 1.0, uv.y));
        float sun_lit = clamp(0.42 + (c1 - fbm(c_uv * 0.62 + normalize(sd + 1e-4) * 0.15)) * 1.6 + sun_glow * 0.55, 0.0, 1.0);
        vec3 c_col = mix(cloud_shd, cloud_lit, sun_lit);
        col = mix(col, c_col, density * fade * 0.80 * cloud_amt);
    }

    // Crisp pinpoint stars at dusk/night
    if (star_amt > 0.02) {
        vec2 star_uv = uv * vec2(u_aspect * 210.0, 210.0);
        vec2 star_cell = floor(star_uv);
        vec2 star_f = fract(star_uv) - 0.5;
        float st = hash12(star_cell);
        float star_pt = 1.0 - smoothstep(0.08, 0.34, length(star_f));
        float star_mask = smoothstep(0.992, 0.9985, st) * star_pt * smoothstep(0.55, 0.86, uv.y);
        col += vec3(0.76, 0.88, 1.0) * star_mask * star_amt * 1.15;
    }

    col += (hash12(gl_FragCoord.xy) - 0.5) / 255.0;
    fragColor = vec4(pow(max(col, 0.0), vec3(1.0 / 2.2)), 1.0);
}
"#;

pub const WORLD_VERT: &str = r#"#version 300 es
precision highp float;

layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec3 a_nrm;
layout(location = 2) in vec3 a_col;
layout(location = 3) in float a_emit;

uniform mat4 u_model;
uniform mat4 u_view_proj;
uniform mat3 u_normal_mat;

out vec3 v_world_pos;
out vec3 v_normal;
out vec3 v_col;
out float v_emit;

void main() {
    vec4 world = u_model * vec4(a_pos, 1.0);
    v_world_pos = world.xyz;
    v_normal = normalize(u_normal_mat * a_nrm);
    v_col = a_col;
    v_emit = a_emit;
    gl_Position = u_view_proj * world;
}
"#;

pub const WORLD_FRAG: &str = r#"#version 300 es
precision highp float;

in vec3 v_world_pos;
in vec3 v_normal;
in vec3 v_col;
in float v_emit;

uniform vec3 u_camera_pos;
uniform vec3 u_car_pos;
uniform float u_mood;
uniform float u_time;

out vec4 fragColor;

vec3 aces_tonemap(vec3 x) {
    const float a = 2.51;
    const float b = 0.03;
    const float c = 2.43;
    const float d = 0.59;
    const float e = 0.14;
    return clamp((x * (a * x + b)) / (x * (c * x + d) + e), 0.0, 1.0);
}

float hash12(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

void main() {
    vec3 N = normalize(v_normal);
    vec3 V = normalize(u_camera_pos - v_world_pos);
    float dist = length(u_camera_pos - v_world_pos);

    vec3 L_sun = normalize(vec3(0.52, 0.72, -0.46));
    vec3 L_rim = normalize(vec3(-0.6, 0.45, 0.6));

    // Mood 0: Bright Golden Afternoon Daylight (default)
    vec3 sun_col = vec3(2.15, 1.98, 1.72);
    vec3 sky_col = vec3(0.58, 0.76, 0.96);
    vec3 gnd_col = vec3(0.24, 0.23, 0.20);
    vec3 fog_a   = vec3(0.56, 0.66, 0.76);
    vec3 fog_b   = vec3(0.84, 0.74, 0.60);
    float emit_mul = 0.45;
    float night_win = 0.0;

    if (u_mood > 0.5 && u_mood < 1.5) {
        // Mood 1: Coastal Dusk
        L_sun = normalize(vec3(0.55, 0.38, -0.74));
        sun_col = vec3(1.22, 0.70, 0.38);
        sky_col = vec3(0.22, 0.38, 0.54);
        gnd_col = vec3(0.06, 0.065, 0.08);
        fog_a   = vec3(0.08, 0.11, 0.16);
        fog_b   = vec3(0.32, 0.16, 0.11);
        emit_mul = 1.32;
        night_win = 0.85;
    } else if (u_mood >= 1.5 && u_mood < 2.5) {
        // Mood 2: Vice City Sunset
        L_sun = normalize(vec3(0.55, 0.28, -0.78));
        sun_col = vec3(1.48, 0.68, 0.42);
        sky_col = vec3(0.38, 0.20, 0.38);
        gnd_col = vec3(0.08, 0.055, 0.09);
        fog_a   = vec3(0.18, 0.08, 0.16);
        fog_b   = vec3(0.52, 0.18, 0.16);
        emit_mul = 1.48;
        night_win = 0.95;
    } else if (u_mood >= 2.5) {
        // Mood 3: Midnight Neon
        L_sun = normalize(vec3(0.42, 0.58, -0.68));
        sun_col = vec3(0.36, 0.48, 0.70);
        sky_col = vec3(0.08, 0.16, 0.28);
        gnd_col = vec3(0.03, 0.035, 0.05);
        fog_a   = vec3(0.018, 0.030, 0.054);
        fog_b   = vec3(0.032, 0.062, 0.098);
        emit_mul = 1.85;
        night_win = 1.25;
    }

    float diff_sun = max(dot(N, L_sun), 0.0);
    float diff_rim = max(dot(N, L_rim), 0.0);
    float sky_hemi = N.y * 0.5 + 0.5;
    float spec = pow(max(dot(N, normalize(L_sun + V)), 0.0), 36.0);
    float fresnel = pow(1.0 - max(dot(N, V), 0.0), 3.0);

    vec3 albedo = v_col;
    float emit_add = max(v_emit, 0.0);
    vec3 win_glow = vec3(0.0);

    if (v_emit < -5.5) {
        // Organic campus lawn / golden-green Jamshedpur maidaan turf
        float p1 = sin(v_world_pos.x * 0.16 + sin(v_world_pos.z * 0.11)) * cos(v_world_pos.z * 0.14);
        float p2 = hash12(floor(v_world_pos.xz * 4.5));
        float patch_m = smoothstep(-0.35, 0.55, p1) * 0.18 + p2 * 0.07;
        albedo = albedo * (0.86 + patch_m);
        emit_add = 0.0;
    } else if (v_emit < -4.5) {
        // Concrete courtyard expansion-joint slabs & interlocking paver subtle micro-grain
        vec2 slab_uv = v_world_pos.xz * 0.28;
        vec2 sf = fract(slab_uv);
        float seam = 1.0 - smoothstep(0.0, 0.045, min(min(sf.x, 1.0 - sf.x), min(sf.y, 1.0 - sf.y)));
        float tile_jit = (hash12(floor(slab_uv)) - 0.5) * 0.09;
        float grain = (hash12(floor(v_world_pos.xz * 12.0)) - 0.5) * 0.035;
        albedo = albedo * (1.0 + tile_jit + grain - seam * 0.26);
        emit_add = 0.0;
    } else if (v_emit < -3.5) {
        // Real Indian school corridor vertical steel safety grille bars + transom rails
        float u = abs(N.x) > abs(N.z) ? v_world_pos.z : v_world_pos.x;
        float v = v_world_pos.y;
        float bar_x = fract(u * 4.8);
        float bar_y = fract(v * 0.92);
        float vert_bar = 1.0 - smoothstep(0.08, 0.22, min(bar_x, 1.0 - bar_x));
        float rail_bar = 1.0 - smoothstep(0.03, 0.10, min(bar_y, 1.0 - bar_y));
        float grille = clamp(vert_bar * 0.92 + rail_bar * 0.95, 0.0, 1.0);
        // Dark shaded open corridor interior peeking behind crisp light steel bars
        vec3 interior = mix(vec3(0.11, 0.11, 0.10), vec3(0.32, 0.29, 0.20), step(0.45, fract(u * 0.22)));
        albedo = mix(interior, albedo, grille);
        emit_add = 0.0;
    } else if (v_emit < -2.5) {
        // Procedural multi-storey architectural facade with crisp scaled windows & white mullions
        float is_side = 1.0 - step(0.65, abs(N.y));
        if (is_side > 0.5) {
            float u = abs(N.x) > abs(N.z) ? v_world_pos.z : v_world_pos.x;
            float v = v_world_pos.y;
            float fx = fract(u * 0.42);
            float fy = fract((v - 0.6) * 0.36);
            float win_mask = step(0.24, fx) * step(fx, 0.76) * step(0.28, fy) * step(fy, 0.78) * step(1.4, v);
            float mull = (1.0 - step(0.035, abs(fx - 0.50))) + (1.0 - step(0.04, abs(fy - 0.53)));
            mull = clamp(mull, 0.0, 1.0) * win_mask;
            vec2 cell = vec2(floor(u * 0.42), floor((v - 0.6) * 0.36));
            float h = hash12(cell + floor(v_world_pos.xz * 0.08));
            float slab = 1.0 - smoothstep(0.0, 0.11, fy);
            vec3 glass_day = mix(vec3(0.05, 0.11, 0.18), sky_col * 0.36, 0.48);
            albedo = mix(albedo * (1.0 - slab * 0.20), glass_day, win_mask * 0.90);
            albedo = mix(albedo, vec3(0.76, 0.75, 0.72), mull * 0.65);
            float lit_on = step(0.58, h) * night_win * win_mask * (1.0 - mull * 0.7);
            win_glow = mix(vec3(0.95, 0.72, 0.38), vec3(0.45, 0.82, 0.96), step(0.86, h)) * lit_on * 1.15;
            albedo *= 0.95 + hash12(floor(vec2(u, v) * 3.8)) * 0.09;
        } else {
            albedo *= 0.88 + hash12(floor(v_world_pos.xz * 0.55)) * 0.12;
        }
        emit_add = 0.0;
    } else if (v_emit < -1.5) {
        // Fine dark charcoal asphalt grain + subtle longitudinal tire wear
        float grain = hash12(floor(v_world_pos.xz * 14.0)) * 0.018;
        float wear = sin(v_world_pos.x * 0.12 + v_world_pos.z * 0.12) * 0.006;
        albedo = albedo + vec3(grain + wear);
        emit_add = 0.0;
    } else if (v_emit >= 0.0 && v_emit < 0.05) {
        // Subtle architectural stucco micro-grain strictly on vertical walls (keeps terrain & car paint crisp!)
        if (abs(N.y) < 0.45) {
            float u = abs(N.x) > abs(N.z) ? v_world_pos.z : v_world_pos.x;
            float plaster = (hash12(floor(vec2(u, v_world_pos.y) * 5.2)) - 0.5) * 0.024;
            albedo = max(albedo + vec3(plaster), vec3(0.0));
        }
    }

    vec3 ambient = mix(gnd_col, sky_col, sky_hemi) * (u_mood < 0.5 ? 0.58 : 0.85);
    vec3 lit = albedo * (ambient + sun_col * diff_sun * 0.96 + sky_col * diff_rim * 0.24);
    float is_glass = (v_emit < -2.5 && v_emit > -3.5) ? 1.0 : 0.0;
    lit += sun_col * spec * ((u_mood < 0.5 ? 0.08 : 0.14) + is_glass * 0.22) * (1.0 - step(0.1, emit_add));
    lit += sky_col * fresnel * ((u_mood < 0.5 ? 0.04 : 0.07) + is_glass * 0.12);
    lit += win_glow;

    if (v_emit < -0.5 && v_emit > -1.5) {
        // Animated Subarnarekha / Kharkai / Dimna Lake shimmering water
        float w1 = sin(v_world_pos.x * 0.075 + u_time * 1.35 + v_world_pos.z * 0.045);
        float w2 = cos(v_world_pos.z * 0.095 - u_time * 1.05 + v_world_pos.x * 0.032);
        float ripple = (w1 + w2) * 0.5;
        vec3 base_w = u_mood < 0.5 ? vec3(0.055, 0.22, 0.34) : (u_mood < 2.5 ? vec3(0.025, 0.085, 0.145) : vec3(0.014, 0.045, 0.082));
        float sheen = smoothstep(0.30, 1.0, ripple) * 0.24;
        lit = mix(base_w, sky_col * 0.58, fresnel * 0.62 + 0.16) + sun_col * sheen * (0.28 + fresnel * 0.65);
    } else {
        // Subtle dynamic headlight cone on nearby surfaces in dusk/night
        if (u_mood > 0.5) {
            vec3 to_car = v_world_pos - u_car_pos;
            float car_d2 = dot(to_car, to_car);
            lit += albedo * vec3(0.95, 0.82, 0.60) * exp(-car_d2 * 0.009) * 0.28;
        }
        lit += v_col * emit_add * emit_mul;
    }

    // Smooth long-range aerial perspective fog showing Dalma Hills & Jamshedpur skyline cleanly
    float fog_f = smoothstep(520.0, 2900.0, dist);
    vec3 dir = normalize(v_world_pos - u_camera_pos);
    vec3 fog_col = mix(fog_a, fog_b, smoothstep(-0.1, 0.85, -dir.z));
    vec3 col = mix(lit, fog_col, fog_f * (u_mood < 0.5 ? 0.72 : 0.84));

    col = aces_tonemap(col);
    col = pow(max(col, 0.0), vec3(1.0 / 2.2));
    fragColor = vec4(col, 1.0);
}
"#;

pub const GLOW_VERT: &str = r#"#version 300 es
precision highp float;

layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec2 a_uv;

uniform mat4 u_model;
uniform mat4 u_view_proj;

out vec2 v_uv;

void main() {
    v_uv = a_uv;
    gl_Position = u_view_proj * u_model * vec4(a_pos, 1.0);
}
"#;

pub const GLOW_FRAG: &str = r#"#version 300 es
precision highp float;

in vec2 v_uv;

uniform vec3 u_color;
uniform float u_alpha;
uniform float u_kind;
uniform float u_time;

out vec4 fragColor;

float fall(float lo, float hi, float x) {
    return 1.0 - smoothstep(lo, hi, x);
}

void main() {
    vec2 p = v_uv * 2.0 - 1.0;
    float d = length(p);
    float mask = 0.0;

    if (u_kind < 0.5) {
        mask = pow(clamp(1.0 - d, 0.0, 1.0), 2.2);
    } else if (u_kind < 1.5) {
        float outer = fall(0.0, 0.085, abs(d - 0.86));
        float pulse = fall(0.0, 0.14, abs(d - fract(u_time * 0.45) * 0.88));
        float core  = fall(0.0, 0.86, d) * 0.24;
        mask = clamp(outer * 0.95 + pulse * 0.48 + core, 0.0, 1.0);
    } else {
        float forward = smoothstep(-0.98, 0.78, -p.y);
        float spread = mix(0.28, 0.98, clamp((-p.y + 1.0) * 0.5, 0.0, 1.0));
        float beam = fall(0.18, spread, abs(p.x));
        mask = forward * beam * 0.65;
    }

    fragColor = vec4(u_color, mask * u_alpha);
}
"#;

pub const PARTICLE_VERT: &str = r#"#version 300 es
precision highp float;

layout(location = 0) in vec4 a_pos_life;
layout(location = 1) in vec4 a_col_size;

uniform mat4 u_view_proj;
uniform float u_dpr;

out vec3 v_col;
out float v_alpha;

void main() {
    vec4 clip = u_view_proj * vec4(a_pos_life.xyz, 1.0);
    gl_Position = clip;
    float life = clamp(a_pos_life.w, 0.0, 1.0);
    v_col = a_col_size.rgb;
    v_alpha = life * 0.78;
    gl_PointSize = clamp(a_col_size.a * u_dpr * (28.0 / max(clip.w, 1.0)) * (0.65 + 0.35 * life), 1.5, 22.0);
}
"#;

pub const PARTICLE_FRAG: &str = r#"#version 300 es
precision highp float;

in vec3 v_col;
in float v_alpha;

out vec4 fragColor;

void main() {
    vec2 p = gl_PointCoord - 0.5;
    float d = length(p);
    float glow = pow(clamp(1.0 - d * 2.0, 0.0, 1.0), 1.8);
    fragColor = vec4(v_col, glow * v_alpha);
}
"#;
