// Single source of truth for Ritesh Kumar's RITESH.CITY portfolio.
// Keep district order synchronized with `DISTRICTS` in `src/world.rs`.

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
    'Open to software engineering roles, open-source collaborations, and select full-stack freelance builds.',
};

export const PROJECTS = [
  {
    index: 0,
    num: '01',
    slug: 'electricity-forecasting',
    shortTitle: 'Power Forecast',
    title: 'Household Electricity Forecasting',
    category: 'ML & Data',
    accent: '#22d3ee',
    motifLabel: 'Waveform FFT shader',
    role: 'ML & Web Developer',
    scope: 'Time-Series Pipeline & Web UI',
    deployment: 'Vercel',
    summary:
      'Time-series forecasting pipeline predicting residential power consumption patterns. Turns raw meter readings into short-horizon load curves inside a lightweight web interface.',
    metrics: [
      { label: 'Problem type', value: 'Time-Series' },
      { label: 'Domain', value: 'Energy' },
      { label: 'Deployment', value: 'Vercel' },
    ],
    context:
      'Residential electricity usage swings sharply across hours and seasons. Raw meter logs are hard to read directly when evaluating peak demand or planning short-term load.',
    approach:
      'I cleaned and structured sequential household consumption readings to isolate daily and seasonal demand spikes, trained regression and time-series forecasting models for short-horizon prediction, and exposed the resulting forecast curves through a fast browser interface.',
    decisions: [
      'Kept preprocessing reproducible so daily and seasonal features stay aligned across training and evaluation splits.',
      'Compared baseline regression outputs against time-series forecasting behavior to check short-horizon stability.',
      'Built a thin JavaScript presentation layer on Vercel so forecast charts load quickly without heavy server overhead.',
    ],
    highlights: [
      'Preprocessed sequential household load data to isolate daily and seasonal demand spikes.',
      'Trained and evaluated regression and forecasting models for short-horizon consumption prediction.',
      'Surfaced forecast curves in a lightweight web interface for quick visual inspection.',
    ],
    stack: ['Python', 'Time-Series ML', 'JavaScript', 'Vercel'],
    url: 'https://github.com/sky-ruler/household-electricity-forecasting',
    ctaLabel: 'View on GitHub',
  },
  {
    index: 1,
    num: '02',
    slug: 'iter-wallah',
    title: 'Iter Wallah',
    shortTitle: 'Iter Wallah',
    category: 'Web Platform',
    accent: '#e5894d',
    motifLabel: 'Geometric reticle shader',
    role: 'Full-Stack Web Developer',
    scope: 'Student Utility Platform',
    deployment: 'Vercel',
    summary:
      'Student-focused utility platform built for the ITER academic community. Brings coursework resources and everyday campus workflows into one fast, mobile-first interface.',
    metrics: [
      { label: 'Audience', value: 'ITER Campus' },
      { label: 'Frontend', value: 'React' },
      { label: 'Hosting', value: 'Vercel' },
    ],
    context:
      'Course notes, academic guides, and semester references often scatter across chat threads and drives. Students waste time searching right when exam prep peaks.',
    approach:
      'I organized campus materials into a predictable navigation tree, engineered responsive React layouts tuned for slower mobile networks, and wired automated deployment previews so updates ship safely during high-traffic exam cycles.',
    decisions: [
      'Prioritized direct hierarchy and minimal visual chrome so students reach notes in two taps on a phone.',
      'Kept bundle weight low and layouts fluid across common Android viewport sizes used on campus.',
      'Adopted automated CI/CD preview deployments on Vercel to verify changes before merging updates.',
    ],
    highlights: [
      'Structured resource navigation for quick access to notes, guides, and academic materials.',
      'Built responsive layouts optimized for low-latency mobile browsing on campus networks.',
      'Deployed with automated CI/CD previews for rapid iteration during exam cycles.',
    ],
    stack: ['JavaScript', 'React', 'CSS', 'Vercel'],
    url: 'https://github.com/sky-ruler',
    ctaLabel: 'View on GitHub',
  },
  {
    index: 2,
    num: '03',
    slug: 'iter-social-connect',
    title: 'Iter Social Connect',
    shortTitle: 'Social Connect',
    category: 'Social App',
    accent: '#10b981',
    motifLabel: 'Radial caustics shader',
    role: 'Frontend Developer',
    scope: 'Campus Social Network',
    deployment: 'Netlify',
    summary:
      'Campus social networking app connecting students, peers, and interest groups. Built for straightforward discovery, feed updates, and peer-to-peer interaction.',
    metrics: [
      { label: 'Domain', value: 'Social' },
      { label: 'Scope', value: 'Campus' },
      { label: 'Hosting', value: 'Netlify' },
    ],
    context:
      'Students entering a large campus want simple ways to find peers with overlapping interests without wading through noisy, ad-heavy global feeds.',
    approach:
      'I designed and built the core feed and connection workflows with native Web APIs and clean HTML/CSS, focusing on fast rendering and thumb-friendly mobile ergonomics. Front-end releases deploy continuously through Netlify.',
    decisions: [
      'Kept the UI focused on core reading, posting, and peer discovery instead of extra notification clutter.',
      'Relied on standard browser APIs and lean stylesheets for reliable performance across mid-range phones.',
      'Configured continuous Netlify deploys for zero-downtime front-end updates.',
    ],
    highlights: [
      'Engineered core feed and user-connection flows for straightforward peer discovery.',
      'Designed a clean, distraction-free UI focused on fast rendering and mobile ergonomics.',
      'Shipped continuous front-end deployments via Netlify with zero-downtime updates.',
    ],
    stack: ['JavaScript', 'Web APIs', 'HTML/CSS', 'Netlify'],
    url: 'https://github.com/sky-ruler',
    ctaLabel: 'View on GitHub',
  },
  {
    index: 3,
    num: '04',
    slug: 'ritesh-one-oss',
    title: 'Ritesh.one & OSS',
    shortTitle: 'Ritesh.one & OSS',
    category: 'OSS',
    accent: '#cbd5e1',
    motifLabel: 'Topographic contours shader',
    role: 'Contributor & Builder',
    scope: 'Personal Hub & Open Source',
    deployment: 'Vercel / Netlify',
    summary:
      'Personal engineering hub at ritesh.one alongside open-source contributions through GirlScript Summer of Code and problem-solving tracking on Codolio.',
    metrics: [
      { label: 'Domain', value: 'ritesh.one' },
      { label: 'Program', value: 'GSSoC' },
      { label: 'Profile', value: 'Codolio' },
    ],
    context:
      'Long-term growth as an engineer shows up in shipped experiments, collaborative pull requests, and consistent fundamentals outside single coursework projects.',
    approach:
      'I maintain ritesh.one as a minimalist index for active web builds, contribute pull requests and fixes across collaborative GSSoC repositories, and track algorithmic practice across coding platforms.',
    decisions: [
      'Kept the personal domain intentionally small and easy to update as new builds ship.',
      'Followed repository contribution norms, issue scoping, and PR review loops during GSSoC.',
      'Consolidated developer activity across GitHub, Codolio, and ritesh.one for transparent proof of work.',
    ],
    highlights: [
      'Maintained a minimalist personal domain showcasing active web builds and experiments.',
      'Contributed pull requests, fixes, and features across collaborative GSSoC repositories.',
      'Tracked problem-solving consistency and coding milestones across developer platforms.',
    ],
    stack: ['Git', 'GitHub', 'Web', 'Vercel', 'Netlify'],
    url: 'https://ritesh.one',
    ctaLabel: 'Visit ritesh.one',
  },
];

export const CAPABILITIES = [
  {
    title: 'Full-stack web platforms',
    description:
      'Responsive React and vanilla JavaScript applications built for clarity, low-latency mobile networks, and clean CI/CD deployment on Vercel, Netlify, or Cloud Run.',
    items: ['React & modern JS', 'Semantic HTML & CSS', 'REST APIs & deployment'],
  },
  {
    title: 'Applied ML & forecasting',
    description:
      'End-to-end data preprocessing, sequential modeling, and browser-ready visualization that turn raw operational readings into clear forecast curves.',
    items: ['Python pipelines', 'Time-series regression', 'Data visualization UI'],
  },
  {
    title: 'Performance & systems curiosity',
    description:
      'Hands-on exploration of compiled web runtimes like this portfolio itself: pure Rust math, procedural WebGL2 geometry, GLSL ES 3.00 shaders, and WebAssembly.',
    items: ['Rust & WebAssembly', 'WebGL2 & GLSL ES 3.00', 'Core Web Vitals'],
  },
];

export const TIMELINE = [
  {
    period: 'Open Source',
    title: 'GirlScript Summer of Code (GSSoC)',
    org: 'Collaborative Open-Source Ecosystem',
    description:
      'Contributed pull requests, bug fixes, and feature work across community repositories while practicing structured issue triage and code review workflows.',
  },
  {
    period: 'Campus Builds',
    title: 'ITER Student Platforms',
    org: 'Iter Wallah & Iter Social Connect',
    description:
      'Built and shipped student-facing web tools for the ITER academic community, focusing on quick resource lookup, mobile responsiveness, and continuous deployment.',
  },
  {
    period: 'ML & Data',
    title: 'Household Electricity Forecasting',
    org: 'Independent Engineering Project',
    description:
      'Designed a sequential load-forecasting pipeline in Python and surfaced short-horizon predictions inside a lightweight web viewer.',
  },
  {
    period: 'Web & Graphics',
    title: 'Ritesh.one & Rust/Wasm 3D Lab',
    org: 'Personal Engineering Sandbox',
    description:
      'Maintaining ritesh.one alongside low-level browser experiments like this zero-JS-3D-library Rust, WebGL2, and WebAssembly portfolio deployed on Cloud Run.',
  },
];

export const SKILL_GROUPS = [
  {
    group: 'Languages',
    skills: ['JavaScript', 'Python', 'HTML', 'CSS', 'Rust (Wasm)'],
  },
  {
    group: 'Frontend & Graphics',
    skills: ['React', 'Web APIs', 'Responsive Layout', 'WebGL2', 'GLSL ES 3.00'],
  },
  {
    group: 'ML & Data',
    skills: ['Time-Series Forecasting', 'Data Preprocessing', 'Regression Modeling'],
  },
  {
    group: 'Tooling & Cloud',
    skills: ['Git & GitHub', 'Vercel', 'Netlify', 'Google Cloud Run', 'CI/CD Previews'],
  },
];

export const PRINCIPLES = [
  {
    title: 'Ship the simplest thing that holds up',
    text: 'Complexity has a maintenance cost. I start with readable modules, semantic browser primitives, and zero unnecessary runtime dependencies.',
  },
  {
    title: 'Optimize for real networks and phones',
    text: 'Campus Wi-Fi and mid-range Android devices expose bloated bundles immediately. Fast load times and clean mobile touch targets come first.',
  },
  {
    title: 'Keep systems observable and honest',
    text: 'From forecast curves to this portfolio rendering telemetry, interfaces should expose real measurements instead of decorative mock numbers.',
  },
];
