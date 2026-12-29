//! GLSL ES 3.00 shaders for RITESH.CITY Jamshedpur open-world driving engine.
//! Supports 3 live time-of-day moods (0 = Coastal Dusk, 1 = Vice City Sunset, 2 = Midnight Neon),
//! distant Dalma Hills silhouette, animated river/lake water, and spec-safe ascending smoothsteps.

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
uniform float u_mood; // 0 = Coastal Dusk, 1 = Vice City Sunset, 2 = Midnight Neon

out vec4 fragColor;

float hash12(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

void main() {
    vec2 uv = v_uv;

    vec3 zenith  = vec3(0.012, 0.025, 0.048);
    vec3 midsky  = vec3(0.032, 0.068, 0.105);
    vec3 horizon = vec3(0.32, 0.14, 0.068);
    vec3 sun_tint = vec3(1.15, 0.68, 0.34);
    vec3 glow_tint = vec3(0.85, 0.36, 0.12);
    float star_amt = 0.75;

    if (u_mood > 0.5 && u_mood < 1.5) {
        // Vice City tropical sunset
        zenith    = vec3(0.048, 0.026, 0.105);
        midsky    = vec3(0.24, 0.072, 0.145);
        horizon   = vec3(0.72, 0.24, 0.11);
        sun_tint  = vec3(1.35, 0.78, 0.32);
        glow_tint = vec3(1.0, 0.28, 0.42);
        star_amt  = 0.22;
    } else if (u_mood >= 1.5) {
        // Midnight neon
        zenith    = vec3(0.006, 0.011, 0.024);
        midsky    = vec3(0.014, 0.026, 0.052);
        horizon   = vec3(0.042, 0.075, 0.115);
        sun_tint  = vec3(0.72, 0.86, 1.0);
        glow_tint = vec3(0.14, 0.44, 0.62);
        star_amt  = 1.25;
    }

    vec3 ocean = vec3(0.012, 0.028, 0.044);
    vec3 sky = mix(horizon, midsky, smoothstep(0.42, 0.66, uv.y));
    sky = mix(sky, zenith, smoothstep(0.46, 0.98, uv.y));
    vec3 col = mix(ocean, sky, smoothstep(0.38, 0.46, uv.y));

    // Sun or Moon shifting subtly with camera heading
    float sun_x = fract(0.68 - u_cam_yaw * 0.15915);
    float sun_y = u_mood >= 1.5 ? 0.66 : (u_mood > 0.5 ? 0.50 : 0.48);
    vec2 sd = (uv - vec2(sun_x, sun_y)) * vec2(u_aspect, 1.0);
    float d = length(sd);
    float sun_glow = exp(-d * d * (u_mood >= 1.5 ? 18.0 : 8.2));
    float sun_disc = 1.0 - smoothstep(0.046, 0.056, d);
    col += glow_tint * sun_glow * 0.58;
    col += sun_tint * sun_disc * 0.88;

    // Distant Dalma Hills silhouette along horizon (higher when looking North/NE)
    float az = u_cam_yaw + (uv.x - 0.5) * 1.45;
    float north_bias = 0.55 + 0.45 * cos(az - 0.45);
    float ridge = 0.445 + north_bias * (
        0.024 * sin(az * 3.1 + 0.4) +
        0.013 * sin(az * 7.4 - 1.2) +
        0.006 * sin(az * 16.0)
    );
    float hill_mask = 1.0 - smoothstep(ridge - 0.004, ridge + 0.004, uv.y);
    float ground_mask = smoothstep(0.40, 0.435, uv.y);
    vec3 hill_col = mix(vec3(0.018, 0.026, 0.038), horizon * 0.28, 0.35);
    col = mix(col, hill_col, hill_mask * ground_mask * 0.92);

    // Subtle pinpoint starfield in zenith
    vec2 star_uv = uv * vec2(u_aspect * 210.0, 210.0);
    vec2 star_cell = floor(star_uv);
    vec2 star_f = fract(star_uv) - 0.5;
    float st = hash12(star_cell);
    float star_pt = 1.0 - smoothstep(0.08, 0.34, length(star_f));
    float star_mask = smoothstep(0.992, 0.9985, st) * star_pt * smoothstep(0.54, 0.86, uv.y);
    col += vec3(0.76, 0.88, 1.0) * star_mask * star_amt * 1.15;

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

void main() {
    vec3 N = normalize(v_normal);
    vec3 V = normalize(u_camera_pos - v_world_pos);
    float dist = length(u_camera_pos - v_world_pos);

    vec3 L_sun = normalize(vec3(0.55, 0.42, -0.72));
    vec3 L_rim = normalize(vec3(-0.6, 0.5, 0.6));

    vec3 sun_col = vec3(1.18, 0.66, 0.34);
    vec3 sky_col = vec3(0.18, 0.36, 0.50);
    vec3 fog_a   = vec3(0.030, 0.052, 0.080);
    vec3 fog_b   = vec3(0.22, 0.10, 0.055);
    float emit_mul = 1.38;

    if (u_mood > 0.5 && u_mood < 1.5) {
        // Vice City Sunset
        sun_col = vec3(1.42, 0.64, 0.38);
        sky_col = vec3(0.32, 0.18, 0.34);
        fog_a   = vec3(0.085, 0.038, 0.095);
        fog_b   = vec3(0.42, 0.14, 0.12);
        emit_mul = 1.55;
    } else if (u_mood >= 1.5) {
        // Midnight Neon
        sun_col = vec3(0.36, 0.48, 0.68);
        sky_col = vec3(0.08, 0.16, 0.28);
        fog_a   = vec3(0.012, 0.022, 0.042);
        fog_b   = vec3(0.024, 0.052, 0.082);
        emit_mul = 1.85;
    }

    float diff_sun = max(dot(N, L_sun), 0.0);
    float diff_rim = max(dot(N, L_rim), 0.0);
    float sky_hemi = N.y * 0.5 + 0.5;
    float spec = pow(max(dot(N, normalize(L_sun + V)), 0.0), 40.0);
    float fresnel = pow(1.0 - max(dot(N, V), 0.0), 3.2);

    vec3 gnd_col = vec3(0.045, 0.048, 0.065);
    vec3 ambient = mix(gnd_col, sky_col, sky_hemi) * 0.90;
    vec3 lit = v_col * (ambient + sun_col * diff_sun * 1.1 + vec3(0.22, 0.52, 0.68) * diff_rim * 0.32);
    lit += sun_col * spec * (0.14 * (1.0 - step(0.1, v_emit)));
    lit += vec3(0.22, 0.65, 0.78) * fresnel * 0.08;

    // Animated water shimmer when v_emit < -0.5 (reserved for river/lake chunk geometry)
    if (v_emit < -0.5) {
        float w1 = sin(v_world_pos.x * 0.085 + u_time * 1.35 + v_world_pos.z * 0.05);
        float w2 = cos(v_world_pos.z * 0.11 - u_time * 1.05 + v_world_pos.x * 0.035);
        float ripple = (w1 + w2) * 0.5;
        vec3 base_w = u_mood > 0.5 && u_mood < 1.5 ? vec3(0.025, 0.075, 0.125) : vec3(0.015, 0.058, 0.095);
        float sheen = smoothstep(0.35, 1.0, ripple) * 0.22;
        lit = base_w + sun_col * sheen * (0.55 + fresnel * 0.85) + sky_col * 0.28;
    } else {
        // Dynamic car headlight illumination on nearby streets/buildings
        vec3 to_car = v_world_pos - u_car_pos;
        float car_d2 = dot(to_car, to_car);
        lit += v_col * vec3(0.95, 0.80, 0.58) * exp(-car_d2 * 0.009) * 0.32;
        // Emissive windows, lamps, lane dashes, headlights, arches
        lit += v_col * v_emit * emit_mul;
    }

    // Smooth expansive city horizon fog
    float fog_f = smoothstep(140.0, 680.0, dist);
    vec3 dir = normalize(v_world_pos - u_camera_pos);
    vec3 fog_col = mix(fog_a, fog_b, smoothstep(-0.2, 0.85, -dir.z));
    vec3 col = mix(lit, fog_col, fog_f * 0.86);

    col = aces_tonemap(col);
    col = pow(col, vec3(1.0 / 2.2));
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
uniform float u_kind; // 0 = soft radial pool, 1 = pulsing pad ring, 2 = headlight cone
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
