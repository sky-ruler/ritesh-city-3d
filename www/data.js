// Single source of truth for Ritesh Kumar's RITESH.CITY portfolio.
// Every project, metric, stack entry, and link is verified directly from https://github.com/sky-ruler.
// Keep district order (index 0..3) synchronized with `DISTRICTS` in `src/world.rs`.

export const SITE = {
  baseUrl: 'https://ritesh-kumar-3d.cloud.run',
  name: 'Ritesh Kumar',
  monogram: 'RK',
  role: 'Software Engineer',
  location: 'Bhubaneswar, Odisha, India',
  timezone: 'IST (UTC+5:30)',
  email: 'skyruler3281@gmail.com',
  github: 'https://github.com/sky-ruler',
  linkedin: 'https://linkedin.com/in/ritesh-kumar',
  website: 'https://ritesh.one',
  availability:
    'Open to software engineering roles, systems/full-stack collaborations, and select freelance builds.',
};

export const PROJECTS = [
  {
    index: 0,
    num: '01',
    slug: 'precislide',
    shortTitle: 'Precislide',
    zoneTitle: '01 Precislide',
    title: 'precislide',
    category: 'Linux Systems',
    accent: '#22d3ee',
    role: 'Author (Solo)',
    scope: 'Daemon + Rust/Slint Studio (v0.9.1)',
    deployment: 'GitHub Releases',
    summary:
      'Precision touchpad and macOS-style velocity-accelerated continuous sliders for Linux across Wayland and X11, pairing a multi-threaded C11 daemon with a Rust + Slint configuration studio.',
    metrics: [
      { label: 'Version', value: 'v0.9.1 (15 releases)' },
      { label: 'Core engine', value: 'C11 + Rust/Slint' },
      { label: 'Commits / Lic', value: '32 · MIT' },
    ],
    context:
      'Linux touchpads often lack smooth, velocity-sensitive continuous sliders for volume, brightness, per-app audio, and DDC monitors that work consistently across Hyprland, Sway, Niri, KDE, GNOME, and X11.',
    approach:
      'I built precislided in strict C11 (-D_FORTIFY_SOURCE=3 -Werror) polling raw evdev multi-touch events through a One-Euro smoothing filter, gesture classifier, and perceptual gamma curve dispatcher. Fast actions go straight to uinput/PipeWire/Pulse/ALSA while slow DDC/MPRIS writes coalesce on an eventfd worker thread, controlled over two chmod 0600 Unix sockets by a Rust + Slint desktop studio.',
    decisions: [
      'Loaded libddcutil lazily via dlopen()/dlsym() with ABI-mirrored structs so zero hard dependency exists, verified by readelf in CI.',
      'Used an 8-slot coalesce-latest eventfd worker so slow monitor I2C writes never stall the touchpad input loop.',
      'Built a 15-second auto-revert config guard and automatic winit-software fallback in Studio, gated on glibc 2.35 symbols inside Ubuntu 22.04 CI.',
    ],
    highlights: [
      'CI builds under GCC and Clang with ASan/UBSan/LSan, live SIGHUP/SIGTERM reload tests, and 3 clang libFuzzer harnesses (config, evdev, IPC).',
      'Includes hardware replay tests, --doctor diagnostics, and --bench latency verification (enforcing p99 < 350 us in code).',
      'Ships Nix flake, Arch PKGBUILD, Alpine APKBUILD, .deb/.rpm, systemd/OpenRC/runit units, manpages, and shell completions.',
    ],
    stack: ['C11', 'Rust', 'Slint', 'evdev', 'PipeWire', 'Wayland/X11', 'libFuzzer'],
    url: 'https://github.com/sky-ruler/precislide',
    ctaLabel: 'View on GitHub',
    liveUrl: null,
    liveLabel: null,
  },
  {
    index: 1,
    num: '02',
    slug: 'algorithm-arena-v2',
    shortTitle: 'Algo Arena V2',
    zoneTitle: '02 Algo Arena',
    title: 'Algorithm Arena V2',
    category: 'Full-Stack (Team)',
    accent: '#d97736',
    role: '#2 Contributor (127/706 commits)',
    scope: 'Team Monorepo & PR Maintainer',
    deployment: 'Vercel + Render',
    summary:
      'Production DSA and interview-prep platform built with the GDGoC ITER team: clan-based challenges, in-browser Monaco coding with Judge0 batch execution, spaced-repetition domain quizzes, and a separate admin control plane.',
    metrics: [
      { label: 'Team commits', value: '706 (127 by me)' },
      { label: 'Architecture', value: '3 Apps + Shared' },
      { label: 'Hosting', value: 'Vercel + Render' },
    ],
    context:
      'Running a campus-wide competitive coding program requires structured problem tracks, safe remote code execution, fair scoring across clans, and review queues that isolate organizer tooling from participants.',
    approach:
      'The monorepo splits participant UI (React 19, Vite 7, Monaco, Socket.IO, Firebase), admin SPA (CodeMirror 6 + review tooling), Express 5 + MongoDB API, and shared driver helpers. I contributed 127 commits as the #2 contributor and actively reviewed/merged team pull requests across core platform flows.',
    decisions: [
      'Isolated participant and organizer bundles completely with Firebase Admin + live MongoDB JWT verification on both HTTP and Socket.IO.',
      'Documented MCQ decay scoring via ADR-0001 and a pure unit-tested module (halving awards down to a floor of 5 with escalating cooldowns).',
      'Shared typed LeetCode stdin/driver normalization in shared/lib/ across JavaScript, Python, Java, and C++ backed by Judge0 batch execution.',
    ],
    highlights: [
      '706 commits across 10+ contributors (12 forks), deployed live on algorithm-arena.in with automated Render keepalive workflows.',
      'Supports both algorithmic DSA challenges (Judge0 rate-limited batching, review queues) and two-tier Interview Prep (MCQs + written review).',
      'Automated server integration and unit test suites using Node built-in test runner, Supertest, and mongodb-memory-server.',
    ],
    stack: ['React 19', 'Express 5', 'MongoDB', 'Socket.IO', 'Judge0', 'Firebase', 'Tailwind'],
    url: 'https://github.com/sky-ruler/Algorithm-Arena-V2',
    ctaLabel: 'View on GitHub',
    liveUrl: 'https://www.algorithm-arena.in/',
    liveLabel: 'Open Live Site',
  },
  {
    index: 2,
    num: '03',
    slug: 'household-electricity-forecasting',
    shortTitle: 'Power Forecast',
    zoneTitle: '03 Power ML',
    title: 'Household Electricity Forecasting',
    category: 'ML & Full-Stack',
    accent: '#10b981',
    role: 'ML & Full-Stack Developer',
    scope: 'Time-Series Pipeline + Live Web App',
    deployment: 'Vercel (Split FE/BE)',
    summary:
      'End-to-end electricity demand forecasting on 2,075,259 UCI meter readings with strict target-leakage isolation, a live FastAPI inference server, and a Next.js 16 + Three.js interactive showcase.',
    metrics: [
      { label: 'Same-hour R²', value: '0.8813 (RMSE 0.25)' },
      { label: '1h-ahead R²', value: '0.6087 (n=4,558)' },
      { label: 'Commits / Live', value: '64 · Vercel' },
    ],
    context:
      'Naive models on the UCI Household Power dataset often cheat using Global_intensity, which trivially reconstructs power at r = 0.9989 via AC physics. Real deployment needs honest temporal splits, outage-safe lags, and strict feature guards.',
    approach:
      'I split the data chronologically 70/15/15 before cleaning or resampling, reindexed onto contiguous hourly grids so lags never bridge the 71 meter outages, benchmarked 5 model families across 120 validation runs, and served two models via FastAPI alongside a 5-route Next.js 16 + Three.js frontend.',
    decisions: [
      'Excluded Global_intensity from production features and enforced it in pytest alongside a separate documented leakage proof.',
      'Wrapped a weighted ensemble (0.50 HGB, 0.20 ExtraTrees, 0.20 RandomForest, 0.10 MLP) in log1p/expm1 TransformedTargetRegressor for 30-feature any-day/time inference.',
      'Verified exact single-hour vs 24-hour /predict-day curve parity within 1e-12 in CI with GitHub Actions covering both Python and Next.js.',
    ],
    highlights: [
      'Any-day/time 30-feature ensemble reaches R² = 0.8813, RMSE = 0.2454 kW, MAE = 0.1522 kW (93.90% within ±0.50 kW) on test_same_hour (n = 4,981).',
      'Honest 1-hour-ahead HistGradientBoosting model reaches R² = 0.6087 (RMSE = 0.4441 kW, MAE = 0.3058 kW) ahead of RandomForest, DecisionTree, and Ridge.',
      'Split-hosted live Vercel frontend (/predict, /data, /models, /viva) talking to a live FastAPI /health & /predict-day inference API.',
    ],
    stack: ['Python', 'scikit-learn', 'FastAPI', 'Next.js 16', 'TypeScript', 'Three.js', 'Vercel'],
    url: 'https://github.com/sky-ruler/household-electricity-forecasting',
    ctaLabel: 'View on GitHub',
    liveUrl: 'https://household-electricity-forecasting-wine.vercel.app',
    liveLabel: 'Open Live App',
  },
  {
    index: 3,
    num: '04',
    slug: 'botkeep',
    shortTitle: 'BotKeep',
    zoneTitle: '04 BotKeep',
    title: 'BotKeep',
    category: 'DevOps & Go',
    accent: '#cbd5e1',
    role: 'Author (Solo)',
    scope: 'Single-Binary Monitoring (v2.1.1)',
    deployment: 'Docker / 6-Target Binaries',
    summary:
      'Self-contained, zero-CGO Go dashboard for uptime probing, public status pages, Prometheus metrics, GitOps fleet reconciliation, incident postmortems, and webhook remediation backed by embedded SQLite.',
    metrics: [
      { label: 'Version', value: 'v2.1.1 (MIT)' },
      { label: 'Binary targets', value: '6 OS/Arch builds' },
      { label: 'Storage', value: 'SQLite WAL (9 tables)' },
    ],
    context:
      'Monitoring small fleets often means running heavy Node/SPA stacks or paying for status-page SaaS. BotKeep consolidates probing, status pages, metrics, and alerting inside one portable Go executable.',
    approach:
      'Built with Go 1.23, Chi v5, templ server-rendered partials, vendored HTMX, Tailwind CSS, and pure-Go modernc.org/sqlite embedded via //go:embed. A background engine probes HTTP/HTTPS (with TLS cert expiry checks), TCP, gRPC, and DNS targets, writes history to SQLite, exports OpenMetrics, and fires Discord/Slack/Telegram/ntfy/webhook alerts.',
    decisions: [
      'Packaged the entire stack with CGO_ENABLED=0, pure-Go SQLite (WAL + busy_timeout), and //go:embed static assets + schema migrations.',
      'Hand-rolled the 5-byte gRPC wire frame and protobuf health probe over HTTP/2 TLS to avoid pulling in the heavy google.golang.org/grpc dependency.',
      'Secured management routes with subtle.ConstantTimeCompare (Bearer/API key & Basic Auth) while keeping /status, /healthz, and /metrics/prometheus public.',
    ],
    highlights: [
      'Supports HTTP/HTTPS TLS expiry inspection, TCP, gRPC, DNS, and cookie-jar multi-step synthetic scenarios plus fleet.yaml GitOps hot-reload.',
      'Generates Markdown incident postmortems (/status/incidents/{id}/postmortem) and exposes OpenMetrics gauges for uptime, latency, SLA, and Go runtime stats.',
      '9 Go test files run under go test -v -race ./... in GitHub Actions, publishing SHA256-checksummed binaries (~11.8–12.8 MB) for Linux, macOS, and Windows.',
    ],
    stack: ['Go 1.23', 'HTMX', 'templ', 'SQLite', 'Tailwind CSS', 'Docker', 'Chi'],
    url: 'https://github.com/sky-ruler/botkeep',
    ctaLabel: 'View on GitHub',
    liveUrl: null,
    liveLabel: null,
  },
];

// Additional verified repositories displayed cleanly inside the Work drawer archive.
export const MORE_PROJECTS = [
  {
    name: 'Navya-SIH',
    category: 'Full-Stack + AI/IoT',
    accent: '#22d3ee',
    summary:
      'Smart India Hackathon post-harvest intelligence platform combining Next.js 16, Prisma/SQLite, NextAuth (bcrypt Aadhaar hashing), an MQTT-to-Prisma telemetry bridge, and a Python FastAPI ML fusion microservice (synthetic sensor data).',
    stack: ['Next.js 16', 'Prisma', 'FastAPI', 'MQTT', 'Docker'],
    url: 'https://github.com/sky-ruler/Navya-SIH',
    liveUrl: null,
  },
  {
    name: 'KernelVault',
    category: 'C++20 / Kernel Module',
    accent: '#d97736',
    summary:
      'Linux file/directory vault pairing a C++20 CLI + Qt6 Widgets GUI with an optional out-of-tree /dev/kvault kernel Crypto API module (AES-256-CBC, PBKDF2, HMAC-SHA256, atomic renameat2/fsync, ASan/UBSan CI). Learning systems project.',
    stack: ['C++20', 'C Kernel API', 'Qt6', 'CMake', 'GoogleTest'],
    url: 'https://github.com/sky-ruler/KernelVault',
    liveUrl: null,
  },
  {
    name: 'gdgoc-algo-arena',
    category: 'Curriculum Portal',
    accent: '#10b981',
    summary:
      'Zero-dependency 6-week concept-first DSA portal for GDGoC ITER, SOA with 108 GraphQL-audited free-tier LeetCode problems, 340 unique resource URLs, localStorage tracking, and a machine-importable JSON bundle.',
    stack: ['JavaScript', 'HTML/CSS', 'GitHub Pages', 'JSON Schema'],
    url: 'https://github.com/sky-ruler/gdgoc-algo-arena',
    liveUrl: 'https://sky-ruler.github.io/gdgoc-algo-arena/',
  },
  {
    name: 'navya-dispute-protocol',
    category: 'Frontend SPA',
    accent: '#cbd5e1',
    summary:
      'Client-side React 19 + Vite dispute redressal demo for farmer/mandi quality claims with camera/canvas simulated QR scanning, report parsing, and a 10-language switcher (English + 9 Indian languages). Uses localStorage mock fixtures.',
    stack: ['React 19', 'Vite 8', 'CSS', 'GitHub Pages'],
    url: 'https://github.com/sky-ruler/navya-dispute-protocol',
    liveUrl: 'https://sky-ruler.github.io/navya-dispute-protocol/',
  },
  {
    name: 'UISPHERE2.0',
    category: 'Event Portal UI',
    accent: '#ec8f52',
    summary:
      'Themed React 18 + TypeScript portal concept for Tekno Krraft 2026 (GDG @ SOA ITER) featuring GPU-friendly 3D tilt cards, XML-escaped downloadable SVG delegate passes, .ics export, Vitest unit tests, and GitHub Pages CI.',
    stack: ['TypeScript', 'React 18', 'Vite 6', 'Tailwind', 'Vitest'],
    url: 'https://github.com/sky-ruler/UISPHERE2.0',
    liveUrl: 'https://sky-ruler.github.io/UISPHERE2.0/',
  },
  {
    name: 'cyberjapan-cachyos',
    category: 'Linux Rice / Dotfiles',
    accent: '#38bdf8',
    summary:
      'Reversible Neo-Tokyo system theme across KDE Plasma 6, Konsole, Alacritty, Fish 4.x, Fastfetch (PNG/ANSI fallback), and btop with idempotent backups and full uninstall rollback.',
    stack: ['Shell', 'KDE Plasma 6', 'Fish', 'TOML/JSONC'],
    url: 'https://github.com/sky-ruler/cyberjapan-cachyos',
    liveUrl: null,
  },
];

export const CAPABILITIES = [
  {
    title: 'Linux systems & low-level engineering',
    description:
      'Daemons, device I/O, kernel boundaries, and compiled web runtimes built with strict warnings, sanitizers, fuzzers, and zero unnecessary dependencies.',
    items: ['C11 & C++20', 'Rust & WebAssembly', 'evdev / ioctl / PipeWire'],
  },
  {
    title: 'Full-stack platforms & DevOps tooling',
    description:
      'Single-binary Go services, Express/MongoDB team monorepos, Next.js 16 + React 19 frontends, Docker packaging, and automated GitHub Actions CI/CD.',
    items: ['Go 1.23 & HTMX/templ', 'Next.js 16 & React 19', 'SQLite / MongoDB / Prisma'],
  },
  {
    title: 'Applied ML & reproducible pipelines',
    description:
      'Chronological time-series splits, leakage-isolated feature engineering, ensemble modeling, FastAPI serving, and interactive browser visualizations.',
    items: ['Python & scikit-learn', 'FastAPI inference', 'Pytest parity & leakage checks'],
  },
];

export const TIMELINE = [
  {
    period: 'Dec 2026',
    title: 'precislide (v0.9.1) & GDGoC Algo Arena Portal',
    org: 'Open Source / GDGoC ITER, SOA',
    description:
      'Shipped 15 releases of the C11 + Rust/Slint Linux touchpad slider daemon alongside a zero-build 108-problem audited DSA curriculum portal.',
  },
  {
    period: 'Dec 2026',
    title: 'Household Electricity Forecasting',
    org: 'Applied ML & Split-Hosted Vercel App',
    description:
      'Built a leakage-free forecasting pipeline over 2M+ UCI meter readings paired with a live FastAPI backend and Next.js 16 + Three.js explorer.',
  },
  {
    period: 'Oct 2026',
    title: 'BotKeep (v2.1.1) & KernelVault (v3.0.1)',
    org: 'Go DevOps & C++20 / Kernel Module',
    description:
      'Published zero-CGO multi-arch Go monitoring binaries with SQLite WAL and built a Linux character-device vault learning engine with Qt6 GUI.',
  },
  {
    period: '2026',
    title: 'Algorithm Arena V2 & Navya-SIH',
    org: 'Team Engineering (GDGoC ITER & SIH)',
    description:
      'Contributed 127/706 commits (#2 contributor & PR reviewer) on Algorithm Arena V2 and built Navya\'s Next.js + MQTT + FastAPI architecture for SIH.',
  },
  {
    period: '2023 – Present',
    title: 'B.Tech in Computer Science & Engineering',
    org: 'ITER, Siksha "O" Anusandhan (SOA), Odisha',
    description:
      'Focused on systems programming, full-stack web engineering, applied machine learning, and campus developer tooling.',
  },
];

export const SKILL_GROUPS = [
  {
    group: 'Systems & Languages',
    skills: ['C11', 'C++20', 'Rust (Wasm)', 'Go 1.23', 'Python', 'TypeScript', 'JavaScript'],
  },
  {
    group: 'Web & Graphics',
    skills: ['React 19', 'Next.js 16', 'HTMX / templ', 'Tailwind CSS', 'WebGL2 & GLSL', 'Three.js'],
  },
  {
    group: 'Backend, Data & ML',
    skills: ['Express 5', 'FastAPI', 'SQLite (WAL)', 'MongoDB', 'Prisma', 'scikit-learn', 'Socket.IO'],
  },
  {
    group: 'Infra & Quality',
    skills: ['Linux / evdev', 'Docker', 'GitHub Actions CI', 'ASan / UBSan / libFuzzer', 'Vercel / Render'],
  },
];

export const PRINCIPLES = [
  {
    title: 'Verify claims with tests and code',
    text: 'Whether isolating Global_intensity leakage in pytest, fuzzing evdev frames with libFuzzer, or running Go race tests in CI, correctness beats hype.',
  },
  {
    title: 'Keep runtimes lean and self-contained',
    text: 'From single-binary Go + embedded SQLite (BotKeep) to this pure Rust + WebGL2 + WebAssembly city (~175 KiB), fewer runtime dependencies hold up better.',
  },
  {
    title: 'Be transparent about scope and trade-offs',
    text: 'Team contributions, mock datasets, synthetic training inputs, and learning prototypes are labeled honestly right beside production systems.',
  },
];
