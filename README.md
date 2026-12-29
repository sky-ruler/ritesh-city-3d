# RITESH.CITY

An open-world 3D driving portfolio built from scratch in **pure Rust + WebGL2 + WebAssembly** with zero JavaScript 3D libraries (`~175 KiB` `.wasm`).

Live site: **https://ritesh-kumar-3d.cloud.run**

## Features

- **Pure Rust WebGL2 Engine**: Custom linear algebra ([`src/math.rs`](src/math.rs)), batched procedural city geometry ([`src/mesh.rs`](src/mesh.rs)), GLSL ES 3.00 twilight dusk shaders ([`src/shaders.rs`](src/shaders.rs)), and vehicle physics + colliders + particles ([`src/world.rs`](src/world.rs)).
- **Interactive Coastal City**: Central `RK` monument roundabout, 6 glowing drive-in districts (4 featured projects + About + Contact), 18 knockable physics traffic cones, and 10 collectible boost crystals.
- **Mobile Optimized + Fullscreen**: Adaptive DPR governor (`0.75x`–`1.5x` on touch devices, `2.0x` cap on desktop), multi-touch thumb-slide controls with `BOOST` & `DRIFT`, `100dvh` safe-area layout for portrait/landscape, fullscreen toggle (`F`), and a PWA fullscreen manifest (`www/manifest.webmanifest`).
- **Recruiter-Friendly Navigation**: GTA-style circular radar minimap (click a district dot to teleport), live case-study/About/Contact slide-out drawers powered by [`www/data.js`](www/data.js), and direct deep links (`/work`, `/work/<slug>`, `/about`, `/contact`).
- **Zero-Dependency Audio & Server**: Optional procedural Web Audio synth (engine hum, drift hiss, pickup chime, bump thud) and a zero-dependency Node.js static server ([`server.js`](server.js)) with security headers and `application/wasm` MIME handling.

## Controls

| Action | Desktop | Mobile |
| --- | --- | --- |
| Drive / Steer | `WASD` or `Arrow Keys` | `GAS` / `REV` / `◀` / `▶` |
| Drift | `Space` | `DRIFT` |
| Boost | `Shift` | `BOOST` |
| Enter district | `E` | Tap glowing prompt |
| Camera view | `C` | Camera icon |
| Toggle audio | `M` | Audio icon |
| Fullscreen | `F` | Fullscreen icon |
| Reset car | `R` | Reset icon |

## Build & Run Locally

Prerequisites: Rust (`wasm32-unknown-unknown` target), `wasm-bindgen-cli`, and Node.js 22+.

```bash
# Compile Rust -> WebAssembly into www/pkg/
./build.sh

# Start the zero-dependency static server on http://localhost:8080
npm start
```

Note: Compiled `www/pkg/` output is included in the repository so you can also run `npm start` or deploy directly without rebuilding Rust.
