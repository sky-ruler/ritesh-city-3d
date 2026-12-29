//! GLSL ES 3.00 shaders for RITESH.CITY coastal twilight open-world driving engine.
//! Spec-safe: ascending smoothstep edges everywhere, zero early-Z discard.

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
    vec3 ocean   = vec3(0.015, 0.036, 0.055);

    float h_up = smoothstep(0.42, 0.98, uv.y);
    vec3 sky = mix(horizon, midsky, smoothstep(0.40, 0.64, uv.y));
    sky = mix(sky, zenith, h_up);
    vec3 col = mix(ocean, sky, smoothstep(0.36, 0.44, uv.y));

    // Low setting coastal sun that shifts subtly with camera heading
    float sun_x = fract(0.72 - u_cam_yaw * 0.16);
    vec2 sd = (uv - vec2(sun_x, 0.47)) * vec2(u_aspect, 1.0);
    float d = length(sd);
    float sun_glow = exp(-d * d * 8.5);
    float sun_disc = 1.0 - smoothstep(0.052, 0.062, d);
    col += vec3(0.85, 0.36, 0.12) * sun_glow * 0.55;
    col += vec3(1.15, 0.68, 0.34) * sun_disc * 0.85;

    // Subtle filmic starfield high in twilight zenith
    vec2 star_cell = floor(uv * vec2(u_aspect * 120.0, 120.0));
    float st = hash12(star_cell);
    float star_mask = smoothstep(0.9965, 0.999, st) * smoothstep(0.56, 0.85, uv.y);
    col += vec3(0.65, 0.82, 0.96) * star_mask;

    // Dither against banding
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

    // Coastal dusk key light + cool teal sky hemisphere fill
    vec3 L_sun = normalize(vec3(0.55, 0.42, -0.72));
    vec3 L_rim = normalize(vec3(-0.6, 0.5, 0.6));

    float diff_sun = max(dot(N, L_sun), 0.0);
    float diff_rim = max(dot(N, L_rim), 0.0);
    float sky_hemi = N.y * 0.5 + 0.5;
    float spec = pow(max(dot(N, normalize(L_sun + V)), 0.0), 42.0);
    float fresnel = pow(1.0 - max(dot(N, V), 0.0), 3.2);

    vec3 sun_col = vec3(1.22, 0.68, 0.36);
    vec3 sky_col = vec3(0.18, 0.38, 0.52);
    vec3 gnd_col = vec3(0.05, 0.05, 0.07);

    vec3 ambient = mix(gnd_col, sky_col, sky_hemi) * 0.85;
    vec3 lit = v_col * (ambient + sun_col * diff_sun * 1.15 + vec3(0.24, 0.54, 0.68) * diff_rim * 0.35);
    lit += sun_col * spec * (0.14 * (1.0 - step(0.1, v_emit)));
    lit += vec3(0.22, 0.65, 0.78) * fresnel * 0.09;

    // Soft dynamic headlight illumination on nearby geometry
    vec3 to_car = v_world_pos - u_car_pos;
    float car_d2 = dot(to_car, to_car);
    lit += v_col * vec3(0.95, 0.78, 0.55) * exp(-car_d2 * 0.018) * 0.25;

    // Self-emissive neon windows, lamps, beacon strips, headlights, brake lights
    lit += v_col * v_emit * 1.35;

    // Atmospheric coastal dusk distance fog
    float fog_f = smoothstep(32.0, 128.0, dist);
    vec3 fog_col = mix(vec3(0.032, 0.055, 0.082), vec3(0.24, 0.11, 0.055), smoothstep(-0.2, 0.8, -normalize(v_world_pos - u_camera_pos).z));
    vec3 col = mix(lit, fog_col, fog_f * 0.82);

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
uniform float u_kind; // 0 = soft radial pool, 1 = pulsing drive-in ring, 2 = headlight cone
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
        // Tapered forward headlight cone projected onto asphalt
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

// Dynamic particle attribute: (px, py, pz, life_and_size_packed)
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
