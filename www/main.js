import init, { GameEngine } from '/pkg/portfolio_wasm.js?v=17';
import {
  SITE,
  PROJECTS,
  MORE_PROJECTS,
  CAPABILITIES,
  TIMELINE,
  SKILL_GROUPS,
  PRINCIPLES,
} from '/data.js?v=12';

const DISTRICT_META = [
  {
    id: 0,
    label: PROJECTS[0].zoneTitle,
    area: 'Telco',
    title: PROJECTS[0].title,
    kicker: `Telco · ${PROJECTS[0].category}`,
    accent: PROJECTS[0].accent,
    px: 4782.0,
    pz: 3462.1,
    kind: 'project',
    slug: PROJECTS[0].slug,
  },
  {
    id: 1,
    label: PROJECTS[1].zoneTitle,
    area: 'Bistupur',
    title: PROJECTS[1].title,
    kicker: `Bistupur · ${PROJECTS[1].category}`,
    accent: PROJECTS[1].accent,
    px: -1919.0,
    pz: 1347.0,
    kind: 'project',
    slug: PROJECTS[1].slug,
  },
  {
    id: 2,
    label: PROJECTS[2].zoneTitle,
    area: 'Dimna Lake',
    title: PROJECTS[2].title,
    kicker: `Dimna Lake · ${PROJECTS[2].category}`,
    accent: PROJECTS[2].accent,
    px: 4371.5,
    pz: -6111.5,
    kind: 'project',
    slug: PROJECTS[2].slug,
  },
  {
    id: 3,
    label: PROJECTS[3].zoneTitle,
    area: 'Sakchi',
    title: PROJECTS[3].title,
    kicker: `Sakchi · ${PROJECTS[3].category}`,
    accent: PROJECTS[3].accent,
    px: 0.0,
    pz: 0.0,
    kind: 'project',
    slug: PROJECTS[3].slug,
  },
  {
    id: 4,
    label: 'About Ritesh',
    area: 'Jubilee Park',
    title: 'About & Stack',
    kicker: 'Jubilee Park · Night Garage',
    accent: '#ec8f52',
    px: -1221.2,
    pz: -545.5,
    kind: 'about',
  },
  {
    id: 5,
    label: 'Contact Beacon',
    area: 'Adityapur',
    title: 'Contact & Links',
    kicker: 'Adityapur · Radio Tower',
    accent: '#38bdf8',
    px: -5069.3,
    pz: 2181.9,
    kind: 'contact',
  },
];

const MOOD_NAMES = ['Day', 'Dusk', 'Sunset', 'Night'];
const QUALITY_NAMES = ['Balanced', 'High', 'Ultra'];
const TILE_SIZE = 512;

// Escape helper so dynamic strings stay safe in HTML templates
const esc = (s) =>
  String(s ?? '').replace(
    /[&<>"']/g,
    (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c])
  );

// DOM refs
const canvas = document.getElementById('gl-canvas');
const bootScreen = document.getElementById('boot-screen');
const bootFill = document.getElementById('boot-fill');
const bootLabel = document.getElementById('boot-label');
const webglError = document.getElementById('webgl-error');
const titleOverlay = document.getElementById('title-overlay');
const pinLayer = document.getElementById('pin-layer');
const padPrompt = document.getElementById('pad-prompt');
const padDot = document.getElementById('pad-dot');
const padKicker = document.getElementById('pad-kicker');
const padTitle = document.getElementById('pad-title');
const btnEnterPad = document.getElementById('btn-enter-pad');
const btnAudio = document.getElementById('btn-audio');
const audioLabel = document.getElementById('audio-label');
const moodLabel = document.getElementById('mood-label');
const btnFullscreen = document.getElementById('btn-fullscreen');
const fsLabel = document.getElementById('fs-label');
const btnTitleFs = document.getElementById('btn-title-fs');
const titleFsLabel = document.getElementById('title-fs-label');
const minimap = document.getElementById('minimap');
const mmCtx = minimap.getContext('2d');
const mapModal = document.getElementById('map-modal');
const mapClose = document.getElementById('map-close');
const fullMap = document.getElementById('full-map');
const fmCtx = fullMap ? fullMap.getContext('2d') : null;
const mapDistrictsEl = document.getElementById('map-districts');
const mapAreasEl = document.getElementById('map-areas');
const mapPoisEl = document.getElementById('map-pois');
const zoneLabel = document.getElementById('zone-label');
const headingLabel = document.getElementById('heading-label');
const speedVal = document.getElementById('speed-val');
const gearVal = document.getElementById('gear-val');
const boostFill = document.getElementById('boost-fill');
const flagDrift = document.getElementById('flag-drift');
const flagBoost = document.getElementById('flag-boost');
const hudTokens = document.getElementById('hud-tokens');
const hudCones = document.getElementById('hud-cones');
const telTris = document.getElementById('tel-tris');
const telDraws = document.getElementById('tel-draws');
const telDpr = document.getElementById('tel-dpr');
const drawer = document.getElementById('drawer');
const drawerBody = document.getElementById('drawer-body');
const drawerClose = document.getElementById('drawer-close');
const toastEl = document.getElementById('toast');

let radarData = null;
const validTiles = new Set();
const chunkCache = new Map(); // "tx,tz" -> Uint8Array (LRU capped at 120)
const inflightChunks = new Set();
let currentQuality = 1;
let lastCarX = 0;
let lastCarZ = 24;
let lastCarYaw = 0;
let lastGps = null;

const isCoarsePointer = window.matchMedia('(pointer: coarse)').matches;
const maxDeviceDpr = Math.min(window.devicePixelRatio || 1, isCoarsePointer ? 1.5 : 2.0);
let renderDpr = maxDeviceDpr;
let engine = null;
let started = false;
let activeDistrictId = -1;
let toastTimer = null;
let clockInterval = null;
let contextLost = false;
let pageHidden = document.hidden;
let rafId = 0;
let lastEvToken = 0;
let lastEvCone = 0;
let lastEvWall = 0;

// Input state
const keys = new Set();
const touch = { left: false, right: false, gas: false, brake: false, drift: false, boost: false };

function haptic(ms = 10) {
  if (isCoarsePointer && typeof navigator.vibrate === 'function') {
    try {
      navigator.vibrate(ms);
    } catch {
      // ignore if browser blocks vibration
    }
  }
}

function getFullscreenEl() {
  return document.fullscreenElement || document.webkitFullscreenElement || null;
}

function syncFullscreenUi() {
  const active = Boolean(getFullscreenEl());
  if (btnFullscreen) {
    btnFullscreen.setAttribute('aria-pressed', String(active));
    btnFullscreen.title = active ? 'Exit fullscreen (F)' : 'Enter fullscreen (F)';
  }
  if (fsLabel) fsLabel.textContent = active ? 'Exit' : 'Full';
  if (titleFsLabel) titleFsLabel.textContent = active ? 'Exit Fullscreen' : 'Fullscreen';
  // Re-measure canvas once browser chrome finishes animating out/in
  setTimeout(resizeCanvas, 120);
}

async function toggleFullscreen() {
  const el = document.documentElement;
  const req = el.requestFullscreen || el.webkitRequestFullscreen;
  const exit = document.exitFullscreen || document.webkitExitFullscreen;
  try {
    if (getFullscreenEl()) {
      if (exit) await exit.call(document);
      if (screen.orientation && screen.orientation.unlock) {
        try { screen.orientation.unlock(); } catch { /* ignore */ }
      }
      showToast('Exited fullscreen');
    } else if (req) {
      await req.call(el);
      if (isCoarsePointer && screen.orientation && screen.orientation.lock) {
        screen.orientation.lock('landscape').catch(() => {});
      }
      showToast('Fullscreen active');
    } else {
      showToast('Tip: Add to Home Screen for full screen');
    }
  } catch {
    showToast('Tip: Add to Home Screen for full screen');
  }
}

document.addEventListener('fullscreenchange', syncFullscreenUi);
document.addEventListener('webkitfullscreenchange', syncFullscreenUi);

// Optional procedural Web Audio synthesizer
const audio = {
  ctx: null,
  enabled: false,
  master: null,
  osc1: null,
  osc2: null,
  engGain: null,
  engFilter: null,
  noiseGain: null,
  noiseFilter: null,
  init() {
    if (this.ctx) return;
    const AudioCtx = window.AudioContext || window.webkitAudioContext;
    if (!AudioCtx) return;
    const ctx = new AudioCtx();
    const master = ctx.createGain();
    master.gain.value = 0.0;
    master.connect(ctx.destination);

    // Dual detuned oscillator engine hum
    const engFilter = ctx.createBiquadFilter();
    engFilter.type = 'lowpass';
    engFilter.frequency.value = 180;
    const engGain = ctx.createGain();
    engGain.gain.value = 0.08;

    const osc1 = ctx.createOscillator();
    osc1.type = 'sawtooth';
    osc1.frequency.value = 54;
    const osc2 = ctx.createOscillator();
    osc2.type = 'triangle';
    osc2.frequency.value = 108;

    osc1.connect(engFilter);
    osc2.connect(engFilter);
    engFilter.connect(engGain);
    engGain.connect(master);
    osc1.start();
    osc2.start();

    // Filtered white noise for tire drift hiss
    const bufSize = ctx.sampleRate * 1.5;
    const noiseBuf = ctx.createBuffer(1, bufSize, ctx.sampleRate);
    const data = noiseBuf.getChannelData(0);
    for (let i = 0; i < bufSize; i++) data[i] = Math.random() * 2 - 1;
    const noiseSrc = ctx.createBufferSource();
    noiseSrc.buffer = noiseBuf;
    noiseSrc.loop = true;
    const noiseFilter = ctx.createBiquadFilter();
    noiseFilter.type = 'bandpass';
    noiseFilter.frequency.value = 1200;
    noiseFilter.Q.value = 2.4;
    const noiseGain = ctx.createGain();
    noiseGain.gain.value = 0;
    noiseSrc.connect(noiseFilter);
    noiseFilter.connect(noiseGain);
    noiseGain.connect(master);
    noiseSrc.start();

    this.ctx = ctx;
    this.master = master;
    this.osc1 = osc1;
    this.osc2 = osc2;
    this.engGain = engGain;
    this.engFilter = engFilter;
    this.noiseGain = noiseGain;
    this.noiseFilter = noiseFilter;
  },
  setEnabled(on) {
    this.enabled = on;
    if (on) {
      this.init();
      if (this.ctx && this.ctx.state === 'suspended') {
        this.ctx.resume().catch(() => {});
      }
      if (this.master && this.ctx) {
        this.master.gain.setTargetAtTime(0.32, this.ctx.currentTime, 0.08);
      }
    } else if (this.master && this.ctx) {
      this.master.gain.setTargetAtTime(0.0, this.ctx.currentTime, 0.06);
    }
    audioLabel.textContent = on ? 'Audio' : 'Muted';
    btnAudio.setAttribute('aria-pressed', String(on));
  },
  update(kmh, throttle, drifting, boostActive) {
    if (!this.enabled || !this.ctx || !this.osc1) return;
    const t = this.ctx.currentTime;
    const norm = Math.min(kmh / 125, 1.3);
    const freq = 50 + norm * 88 + throttle * 16 + (boostActive ? 22 : 0);
    this.osc1.frequency.setTargetAtTime(freq, t, 0.06);
    this.osc2.frequency.setTargetAtTime(freq * 1.98, t, 0.06);
    this.engFilter.frequency.setTargetAtTime(160 + norm * 520 + throttle * 180, t, 0.08);
    this.engGain.gain.setTargetAtTime(0.045 + norm * 0.065, t, 0.08);
    this.noiseGain.gain.setTargetAtTime(drifting && kmh > 16 ? 0.065 : 0.0, t, 0.05);
  },
  chime() {
    if (!this.enabled || !this.ctx) return;
    const t = this.ctx.currentTime;
    const osc = this.ctx.createOscillator();
    const g = this.ctx.createGain();
    osc.type = 'sine';
    osc.frequency.setValueAtTime(523.25, t);
    osc.frequency.exponentialRampToValueAtTime(880, t + 0.14);
    g.gain.setValueAtTime(0.16, t);
    g.gain.exponentialRampToValueAtTime(0.001, t + 0.36);
    osc.connect(g);
    g.connect(this.master);
    osc.start(t);
    osc.stop(t + 0.38);
  },
  bump(heavy = false) {
    if (!this.enabled || !this.ctx) return;
    const t = this.ctx.currentTime;
    const osc = this.ctx.createOscillator();
    const g = this.ctx.createGain();
    osc.type = 'triangle';
    osc.frequency.setValueAtTime(heavy ? 125 : 210, t);
    osc.frequency.exponentialRampToValueAtTime(42, t + (heavy ? 0.18 : 0.11));
    g.gain.setValueAtTime(heavy ? 0.24 : 0.13, t);
    g.gain.exponentialRampToValueAtTime(0.001, t + (heavy ? 0.2 : 0.12));
    osc.connect(g);
    g.connect(this.master);
    osc.start(t);
    osc.stop(t + 0.22);
  },
};

function showToast(msg) {
  toastEl.textContent = msg;
  toastEl.classList.add('show');
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => toastEl.classList.remove('show'), 2200);
}

// Create 3D projected world pin elements
const pinEls = DISTRICT_META.map((d) => {
  const btn = document.createElement('button');
  btn.type = 'button';
  btn.className = 'world-pin';
  btn.style.setProperty('--pin-accent', d.accent);
  btn.innerHTML = `<span class="world-pin-dot"></span><span>${esc(d.label)}</span><span class="world-pin-dist"></span>`;
  btn.addEventListener('click', () => {
    if (!started) enterDriveMode();
    if (activeDistrictId === d.id) {
      openDistrict(d.id);
    } else if (engine) {
      engine.teleport_to_district(d.id);
      showToast(`Auto-drive to ${d.title}`);
    }
  });
  pinLayer.appendChild(btn);
  return { btn, distEl: btn.querySelector('.world-pin-dist') };
});

function setMode(mode) {
  document.body.classList.toggle('mode-title', mode === 'title');
  document.body.classList.toggle('mode-drive', mode === 'drive');
  titleOverlay.classList.toggle('hidden', mode === 'drive');
  started = mode === 'drive';
}

function enterDriveMode(enableAudio = false) {
  setMode('drive');
  if (engine) engine.start_game();
  if (enableAudio) audio.setEnabled(true);
  updateNavHighlight('drive');
}

function updateNavHighlight(activeKey) {
  document.querySelectorAll('.hud-nav .nav-pill[data-action]').forEach((el) => {
    const k = el.dataset.action;
    if (['drive', 'work', 'about', 'contact'].includes(k)) {
      el.classList.toggle('active', k === activeKey);
    }
  });
}

function openDistrict(id) {
  const d = DISTRICT_META[id];
  if (!d) return;
  if (d.kind === 'project') {
    openDrawer('project', d.slug);
  } else {
    openDrawer(d.kind);
  }
}

function driveToDistrict(id) {
  if (drawer.open) drawer.close();
  if (mapModal && mapModal.open) mapModal.close();
  if (document.activeElement instanceof HTMLElement) {
    document.activeElement.blur();
  }
  enterDriveMode();
  if (engine) engine.teleport_to_district(id);
  const d = DISTRICT_META[id];
  if (d) {
    pumpChunkStream(d.px, d.pz, 9);
    showToast(`Arriving at ${d.area} · ${d.title}`);
  }
}

function openDrawer(view, slug = null, pushUrl = true) {
  clearInterval(clockInterval);
  if (view === 'work') {
    renderWorkDrawer();
    if (pushUrl) history.replaceState({}, '', '/work');
    setActiveDrawerTab('work');
    updateNavHighlight('work');
  } else if (view === 'project') {
    const proj = PROJECTS.find((p) => p.slug === slug) || PROJECTS[0];
    renderProjectDrawer(proj);
    if (pushUrl) history.replaceState({}, '', `/work/${proj.slug}`);
    setActiveDrawerTab('work');
    updateNavHighlight('work');
  } else if (view === 'about') {
    renderAboutDrawer();
    if (pushUrl) history.replaceState({}, '', '/about');
    setActiveDrawerTab('about');
    updateNavHighlight('about');
  } else if (view === 'contact') {
    renderContactDrawer();
    if (pushUrl) history.replaceState({}, '', '/contact');
    setActiveDrawerTab('contact');
    updateNavHighlight('contact');
  }
  if (!drawer.open) drawer.showModal();
  if (engine) engine.set_paused(false);
}

function setActiveDrawerTab(tab) {
  document.querySelectorAll('.drawer-tab').forEach((el) => {
    el.classList.toggle('active', el.dataset.drawer === tab);
  });
}

function renderWorkDrawer() {
  const cards = PROJECTS.map((p) => {
    const distId = p.index;
    return `
      <article class="district-card" style="--card-accent:${esc(p.accent)}">
        <div class="card-top">
          <span class="card-badge">District ${esc(p.num)} · ${esc(p.category)}</span>
          <span class="mono" style="font-size:0.72rem;color:var(--text-muted)">${esc(p.deployment)}</span>
        </div>
        <h3 class="card-title">${esc(p.title)}</h3>
        <p class="card-desc">${esc(p.summary)}</p>
        <div class="chip-row">
          ${p.stack.map((s) => `<span class="chip">${esc(s)}</span>`).join('')}
        </div>
        <div class="card-actions">
          <button type="button" class="btn btn-primary btn-sm" data-open-project="${esc(p.slug)}">Open Case Study</button>
          <button type="button" class="btn btn-ghost btn-sm" data-drive-district="${distId}">Drive Here</button>
          ${p.liveUrl ? `<a class="btn btn-ghost btn-sm" href="${esc(p.liveUrl)}" target="_blank" rel="noopener noreferrer">Live ↗</a>` : ''}
        </div>
      </article>
    `;
  }).join('');

  const moreCards = MORE_PROJECTS.map((m) => `
    <article class="district-card" style="--card-accent:${esc(m.accent)}">
      <div class="card-top">
        <span class="card-badge">${esc(m.category)}</span>
      </div>
      <h3 class="card-title">${esc(m.name)}</h3>
      <p class="card-desc">${esc(m.summary)}</p>
      <div class="chip-row">
        ${m.stack.map((s) => `<span class="chip">${esc(s)}</span>`).join('')}
      </div>
      <div class="card-actions">
        <a class="btn btn-ghost btn-sm" href="${esc(m.url)}" target="_blank" rel="noopener noreferrer">GitHub ↗</a>
        ${m.liveUrl ? `<a class="btn btn-ghost btn-sm" href="${esc(m.liveUrl)}" target="_blank" rel="noopener noreferrer">Live Demo ↗</a>` : ''}
      </div>
    </article>
  `).join('');

  drawerBody.innerHTML = `
    <p class="drawer-eyebrow">Verified from github.com/sky-ruler</p>
    <h2 class="drawer-title">Four flagship districts, six more repos.</h2>
    <p class="drawer-sub">Every project, stack, and metric below is audited directly from public GitHub source code. Drive to any arch in 3D or inspect the full archive.</p>
    <div class="district-grid">
      ${cards}
      <article class="district-card" style="--card-accent:#ec8f52">
        <div class="card-top"><span class="card-badge">Northwest · Night Garage</span></div>
        <h3 class="card-title">About Ritesh Kumar</h3>
        <p class="card-desc">B.Tech CSE at ITER (SOA), systems/full-stack/ML focus, verified timeline, and stack.</p>
        <div class="card-actions">
          <button type="button" class="btn btn-ghost btn-sm" data-open-view="about">Read Bio</button>
          <button type="button" class="btn btn-ghost btn-sm" data-drive-district="4">Drive Here</button>
        </div>
      </article>
      <article class="district-card" style="--card-accent:#38bdf8">
        <div class="card-top"><span class="card-badge">Northeast · Harbor Tower</span></div>
        <h3 class="card-title">Contact & Links</h3>
        <p class="card-desc">${esc(SITE.availability)}</p>
        <div class="card-actions">
          <button type="button" class="btn btn-ghost btn-sm" data-open-view="contact">Send Inquiry</button>
          <button type="button" class="btn btn-ghost btn-sm" data-drive-district="5">Drive Here</button>
        </div>
      </article>
    </div>

    <div class="drawer-section" style="margin-top:28px">
      <h3>More Verified Repositories</h3>
      <div class="district-grid">
        ${moreCards}
      </div>
    </div>
  `;
}

function renderProjectDrawer(p) {
  const prev = PROJECTS[(p.index + PROJECTS.length - 1) % PROJECTS.length];
  const next = PROJECTS[(p.index + 1) % PROJECTS.length];
  drawerBody.innerHTML = `
    <p class="drawer-eyebrow" style="color:${esc(p.accent)}">District ${esc(p.num)} · ${esc(p.category)} · ${esc(p.role)}</p>
    <h2 class="drawer-title">${esc(p.title)}</h2>
    <p class="drawer-sub">${esc(p.summary)}</p>
    <div class="card-actions" style="margin-bottom:14px">
      ${p.liveUrl ? `<a class="btn btn-primary btn-sm" href="${esc(p.liveUrl)}" target="_blank" rel="noopener noreferrer">${esc(p.liveLabel || 'Live Site')} ↗</a>` : ''}
      <a class="btn ${p.liveUrl ? 'btn-ghost' : 'btn-primary'} btn-sm" href="${esc(p.url)}" target="_blank" rel="noopener noreferrer">${esc(p.ctaLabel)}</a>
      <button type="button" class="btn btn-ghost btn-sm" data-drive-district="${p.index}">Drive to Arch</button>
      <button type="button" class="btn btn-ghost btn-sm" data-open-view="work">All Districts</button>
    </div>
    <div class="metrics-grid">
      ${p.metrics
        .map(
          (m) => `
          <div class="metric-box">
            <span class="metric-label">${esc(m.label)}</span>
            <span class="metric-val">${esc(m.value)}</span>
          </div>`
        )
        .join('')}
    </div>
    <div class="drawer-section">
      <h3>Context</h3>
      <p>${esc(p.context)}</p>
    </div>
    <div class="drawer-section">
      <h3>Approach</h3>
      <p>${esc(p.approach)}</p>
    </div>
    <div class="drawer-section">
      <h3>Key Technical Decisions</h3>
      <ul>${p.decisions.map((d) => `<li>${esc(d)}</li>`).join('')}</ul>
    </div>
    <div class="drawer-section">
      <h3>Highlights</h3>
      <ul>${p.highlights.map((h) => `<li>${esc(h)}</li>`).join('')}</ul>
    </div>
    <div class="drawer-section">
      <h3>Stack</h3>
      <div class="chip-row">${p.stack.map((s) => `<span class="chip">${esc(s)}</span>`).join('')}</div>
    </div>
    <div class="drawer-pager">
      <button type="button" class="btn btn-ghost btn-sm" data-open-project="${esc(prev.slug)}">← ${esc(prev.shortTitle)}</button>
      <button type="button" class="btn btn-ghost btn-sm" data-open-project="${esc(next.slug)}">${esc(next.shortTitle)} →</button>
    </div>
  `;
}

function renderAboutDrawer() {
  drawerBody.innerHTML = `
    <p class="drawer-eyebrow" style="color:var(--copper-bright)">Northwest District · Night Garage</p>
    <h2 class="drawer-title">${esc(SITE.name)}</h2>
    <p class="drawer-sub">B.Tech CSE student at ITER, Siksha "O" Anusandhan (SOA), based in ${esc(SITE.location)}. I build Linux systems tooling (C11, C++20, Rust), single-binary Go services, full-stack web platforms (React 19, Next.js 16, Express 5), and reproducible ML pipelines. This portfolio itself runs as pure Rust + WebGL2 + WebAssembly.</p>
    <div class="card-actions" style="margin-bottom:20px">
      <button type="button" class="btn btn-primary btn-sm" data-open-view="work">Explore Projects</button>
      <a class="btn btn-ghost btn-sm" href="https://github.com/sky-ruler/ritesh-city-3d" target="_blank" rel="noopener noreferrer">Portfolio Source ↗</a>
      <button type="button" class="btn btn-ghost btn-sm" data-drive-district="4">Drive to Garage</button>
    </div>

    <div class="drawer-section">
      <h3>Focus Areas</h3>
      <div class="info-list">
        ${CAPABILITIES.map(
          (c) => `
          <div class="info-item">
            <h4>${esc(c.title)}</h4>
            <p>${esc(c.description)}</p>
            <div class="chip-row" style="margin-top:10px">
              ${c.items.map((i) => `<span class="chip">${esc(i)}</span>`).join('')}
            </div>
          </div>`
        ).join('')}
      </div>
    </div>

    <div class="drawer-section">
      <h3>Timeline</h3>
      <div class="info-list">
        ${TIMELINE.map(
          (t) => `
          <div class="info-item">
            <span class="mono" style="font-size:0.7rem;color:var(--cyan)">${esc(t.period)} · ${esc(t.org)}</span>
            <h4>${esc(t.title)}</h4>
            <p>${esc(t.description)}</p>
          </div>`
        ).join('')}
      </div>
    </div>

    <div class="drawer-section">
      <h3>Stack</h3>
      <div class="info-list">
        ${SKILL_GROUPS.map(
          (g) => `
          <div class="info-item">
            <h4>${esc(g.group)}</h4>
            <div class="chip-row" style="margin-top:6px">
              ${g.skills.map((s) => `<span class="chip">${esc(s)}</span>`).join('')}
            </div>
          </div>`
        ).join('')}
      </div>
    </div>

    <div class="drawer-section">
      <h3>Engineering Principles</h3>
      <div class="info-list">
        ${PRINCIPLES.map(
          (pr) => `
          <div class="info-item">
            <h4>${esc(pr.title)}</h4>
            <p>${esc(pr.text)}</p>
          </div>`
        ).join('')}
      </div>
    </div>
  `;
}

function formatIST() {
  try {
    return new Intl.DateTimeFormat('en-IN', {
      timeZone: 'Asia/Kolkata',
      hour: '2-digit',
      minute: '2-digit',
      second: '2-digit',
      hour12: true,
    }).format(new Date());
  } catch {
    return 'IST';
  }
}

function renderContactDrawer() {
  drawerBody.innerHTML = `
    <p class="drawer-eyebrow" style="color:#38bdf8">Northeast District · Harbor Tower</p>
    <h2 class="drawer-title">Let's build something sharp.</h2>
    <p class="drawer-sub">${esc(SITE.availability)}</p>
    <div class="contact-grid">
      <div class="contact-row">
        <div>
          <span class="metric-label">Email</span>
          <a href="mailto:${esc(SITE.email)}">${esc(SITE.email)}</a>
        </div>
        <button type="button" id="btn-copy-email" class="btn btn-ghost btn-sm">Copy</button>
      </div>
      <div class="contact-row">
        <div>
          <span class="metric-label">Local time (${esc(SITE.location)})</span>
          <span id="ist-clock" class="mono" style="font-size:0.9rem">${esc(formatIST())}</span>
        </div>
        <span class="chip">IST</span>
      </div>
      <div class="contact-row">
        <div>
          <span class="metric-label">Profiles</span>
          <div style="display:flex;gap:14px;margin-top:2px;font-size:0.9rem">
            <a href="${esc(SITE.github)}" target="_blank" rel="noopener noreferrer">GitHub</a>
            <a href="${esc(SITE.linkedin)}" target="_blank" rel="noopener noreferrer">LinkedIn</a>
            <a href="${esc(SITE.website)}" target="_blank" rel="noopener noreferrer">ritesh.one</a>
          </div>
        </div>
      </div>
    </div>

    <div class="drawer-section">
      <h3>Send a quick message</h3>
      <form id="contact-form" class="contact-form" novalidate>
        <div class="field">
          <label for="f-name">Name</label>
          <input id="f-name" name="name" type="text" placeholder="Your name" required />
        </div>
        <div class="field">
          <label for="f-email">Email</label>
          <input id="f-email" name="email" type="email" placeholder="you@company.com" required />
        </div>
        <div class="field">
          <label for="f-msg">Project or role</label>
          <textarea id="f-msg" name="message" rows="4" placeholder="Tell me what you are building..." required></textarea>
        </div>
        <button type="submit" class="btn btn-primary">Open Email Draft</button>
      </form>
    </div>
  `;

  clockInterval = setInterval(() => {
    const el = document.getElementById('ist-clock');
    if (el) el.textContent = formatIST();
  }, 1000);

  const copyBtn = document.getElementById('btn-copy-email');
  if (copyBtn) {
    copyBtn.addEventListener('click', () => {
      if (navigator.clipboard) {
        navigator.clipboard.writeText(SITE.email).then(
          () => showToast(`Copied ${SITE.email}`),
          () => showToast(SITE.email)
        );
      } else {
        showToast(SITE.email);
      }
    });
  }

  const form = document.getElementById('contact-form');
  if (form) {
    form.addEventListener('submit', (e) => {
      e.preventDefault();
      const name = form.name.value.trim();
      const email = form.email.value.trim();
      const msg = form.message.value.trim();
      if (!name || !email.includes('@') || !msg) {
        showToast('Fill name, valid email, and message');
        return;
      }
      const subject = encodeURIComponent(`Portfolio Inquiry from ${name}`);
      const body = encodeURIComponent(`Name: ${name}\nEmail: ${email}\n\n${msg}`);
      window.location.href = `mailto:${SITE.email}?subject=${subject}&body=${body}`;
      showToast('Opening email client');
    });
  }
}

// Drawer delegated clicks
drawerBody.addEventListener('click', (e) => {
  const projBtn = e.target.closest('[data-open-project]');
  if (projBtn) {
    openDrawer('project', projBtn.dataset.openProject);
    return;
  }
  const viewBtn = e.target.closest('[data-open-view]');
  if (viewBtn) {
    openDrawer(viewBtn.dataset.openView);
    return;
  }
  const driveBtn = e.target.closest('[data-drive-district]');
  if (driveBtn) {
    driveToDistrict(Number(driveBtn.dataset.driveDistrict));
  }
});

document.querySelectorAll('.drawer-tab').forEach((tab) => {
  tab.addEventListener('click', () => openDrawer(tab.dataset.drawer));
});

drawerClose.addEventListener('click', () => drawer.close());
drawer.addEventListener('close', () => {
  clearInterval(clockInterval);
  history.replaceState({}, '', '/');
  updateNavHighlight('drive');
  queueMicrotask(() => {
    if (document.activeElement instanceof HTMLElement && document.activeElement.classList.contains('nav-pill')) {
      document.activeElement.blur();
    }
  });
});
drawer.addEventListener('click', (e) => {
  if (e.target === drawer) drawer.close();
});

// Top HUD buttons
document.getElementById('btn-home').addEventListener('click', () => {
  if (drawer.open) drawer.close();
  if (mapModal && mapModal.open) mapModal.close();
  if (!started) enterDriveMode();
  if (engine) engine.reset_car();
  showToast('Back at Sakchi Golchakkar');
});

document.getElementById('btn-drive').addEventListener('click', () => enterDriveMode(true));
document.getElementById('btn-browse').addEventListener('click', () => openDrawer('work'));
if (btnTitleFs) btnTitleFs.addEventListener('click', toggleFullscreen);
document.getElementById('fallback-browse').addEventListener('click', () => openDrawer('work'));
btnEnterPad.addEventListener('click', () => {
  haptic(12);
  if (activeDistrictId >= 0) openDistrict(activeDistrictId);
});

function cycleSkyMood() {
  if (!engine) return;
  const idx = engine.cycle_mood();
  const name = MOOD_NAMES[idx] || 'Dusk';
  if (moodLabel) moodLabel.textContent = name;
  showToast(`Sky mood: ${name}`);
}

document.querySelectorAll('.hud-nav [data-action]').forEach((btn) => {
  btn.addEventListener('click', () => {
    const a = btn.dataset.action;
    if (a === 'drive') {
      if (drawer.open) drawer.close();
      if (mapModal && mapModal.open) mapModal.close();
      enterDriveMode();
    } else if (a === 'map') {
      if (drawer.open) drawer.close();
      openMapModal();
    } else if (a === 'work' || a === 'about' || a === 'contact') {
      if (mapModal && mapModal.open) mapModal.close();
      openDrawer(a);
    } else if (a === 'mood') {
      cycleSkyMood();
    } else if (a === 'cam') {
      if (!started) enterDriveMode();
      if (engine) {
        engine.cycle_camera();
        showToast('Camera view switched');
      }
    } else if (a === 'audio') {
      audio.setEnabled(!audio.enabled);
      showToast(audio.enabled ? 'Synth audio on' : 'Audio muted');
    } else if (a === 'fullscreen') {
      toggleFullscreen();
    } else if (a === 'reset') {
      if (engine) engine.reset_car();
      showToast('Back at Sakchi · props reset');
    }
  });
});

// Keyboard handling
const DRIVE_KEYS = new Set([
  'ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight',
  'KeyW', 'KeyA', 'KeyS', 'KeyD', 'Space', 'ShiftLeft', 'ShiftRight',
]);

window.addEventListener('keydown', (e) => {
  const tag = e.target && e.target.tagName;
  if (tag === 'INPUT' || tag === 'TEXTAREA') return;

  const modalOpen = Boolean(drawer.open || (mapModal && mapModal.open));

  if (e.code === 'Tab' && !drawer.open) {
    e.preventDefault();
    if (mapModal) {
      if (mapModal.open) {
        mapModal.close();
      } else {
        openMapModal();
      }
    }
    return;
  }

  if (DRIVE_KEYS.has(e.code) && !modalOpen) {
    e.preventDefault();
    if (!started && (e.code === 'KeyW' || e.code === 'ArrowUp' || e.code === 'KeyS' || e.code === 'ArrowDown')) {
      enterDriveMode(false);
    }
  }
  keys.add(e.code);

  if (!modalOpen) {
    if (e.code === 'KeyE' && activeDistrictId >= 0) {
      openDistrict(activeDistrictId);
    } else if (e.code === 'KeyT') {
      cycleSkyMood();
    } else if (e.code === 'KeyQ') {
      if (engine) {
        currentQuality = engine.cycle_quality();
        showToast(`Quality: ${QUALITY_NAMES[currentQuality] || 'High'}`);
        pumpChunkStream(lastCarX, lastCarZ, 8);
      }
    } else if (e.code === 'KeyL') {
      if (engine) {
        const on = engine.toggle_headlights();
        showToast(on ? 'Headlights on' : 'Headlights off');
      }
    } else if (e.code === 'KeyC') {
      if (!started) enterDriveMode();
      if (engine) engine.cycle_camera();
      showToast('Camera switched');
    } else if (e.code === 'KeyM') {
      audio.setEnabled(!audio.enabled);
      showToast(audio.enabled ? 'Synth audio on' : 'Audio muted');
    } else if (e.code === 'KeyF') {
      toggleFullscreen();
    } else if (e.code === 'KeyR') {
      if (engine) engine.reset_car();
      showToast('Back at Sakchi · props reset');
    }
  }
});

window.addEventListener('keyup', (e) => {
  keys.delete(e.code);
});

const touchBtnMap = new Map();
document.querySelectorAll('.touch-btn[data-touch]').forEach((btn) => {
  touchBtnMap.set(btn.dataset.touch, btn);
});

function clearAllTouch() {
  for (const k of Object.keys(touch)) {
    touch[k] = false;
    const btn = touchBtnMap.get(k);
    if (btn) btn.classList.remove('pressed');
  }
}

function syncTouchList(touchList) {
  const next = { left: false, right: false, gas: false, brake: false, drift: false, boost: false };
  for (let i = 0; i < touchList.length; i++) {
    const t = touchList[i];
    const el = document.elementFromPoint(t.clientX, t.clientY);
    const btn = el && el.closest ? el.closest('.touch-btn[data-touch]') : null;
    if (btn && btn.dataset.touch in next) {
      next[btn.dataset.touch] = true;
    }
  }
  let anyNew = false;
  for (const k of Object.keys(next)) {
    if (next[k] && !touch[k]) anyNew = true;
    touch[k] = next[k];
    const btn = touchBtnMap.get(k);
    if (btn) btn.classList.toggle('pressed', next[k]);
  }
  if (anyNew) {
    haptic(8);
    if (!started) enterDriveMode(false);
  }
}

const touchControlsEl = document.getElementById('touch-controls');
if (touchControlsEl) {
  touchControlsEl.addEventListener('touchstart', (e) => {
    e.preventDefault();
    syncTouchList(e.touches);
  }, { passive: false });
  touchControlsEl.addEventListener('touchmove', (e) => {
    e.preventDefault();
    syncTouchList(e.touches);
  }, { passive: false });
  touchControlsEl.addEventListener('touchend', (e) => {
    e.preventDefault();
    syncTouchList(e.touches);
  }, { passive: false });
  touchControlsEl.addEventListener('touchcancel', clearAllTouch);
}

// Mouse/pointer fallback for desktop testing of touch buttons
touchBtnMap.forEach((btn, k) => {
  btn.addEventListener('pointerdown', (e) => {
    if (e.pointerType === 'touch') return;
    e.preventDefault();
    touch[k] = true;
    btn.classList.add('pressed');
    if (!started) enterDriveMode(false);
  });
  const release = (e) => {
    if (e.pointerType === 'touch') return;
    touch[k] = false;
    btn.classList.remove('pressed');
  };
  btn.addEventListener('pointerup', release);
  btn.addEventListener('pointercancel', release);
  btn.addEventListener('pointerleave', release);
});

window.addEventListener('blur', () => {
  keys.clear();
  clearAllTouch();
});

// Spatial index for fast 60fps local street culling on the zoomed radar minimap
let localGrid = null;
const RADAR_CELL = 512;
let fullMapBase = null;
let fullMapProj = { scale: 1, ox: 0, oy: 0, minX: -6400, maxX: 6600, minZ: -7000, maxZ: 6000 };

function initRadarStructures(data) {
  if (!data) return;
  const [minX, maxX, minZ, maxZ] = data.bounds || [-6400, 6600, -7000, 6000];
  const grid = new Map();
  const addLine = (mapKey, line) => {
    let arr = grid.get(mapKey);
    if (!arr) {
      arr = [];
      grid.set(mapKey, arr);
    }
    arr.push(line);
  };
  for (let i = 0; i < (data.local || []).length; i++) {
    const pts = data.local[i];
    if (!pts || pts.length < 2) continue;
    let x0 = Infinity, x1 = -Infinity, z0 = Infinity, z1 = -Infinity;
    for (let j = 0; j < pts.length; j++) {
      const px = pts[j][0];
      const pz = pts[j][1];
      if (px < x0) x0 = px;
      if (px > x1) x1 = px;
      if (pz < z0) z0 = pz;
      if (pz > z1) z1 = pz;
    }
    const cx0 = Math.floor(x0 / RADAR_CELL);
    const cx1 = Math.floor(x1 / RADAR_CELL);
    const cz0 = Math.floor(z0 / RADAR_CELL);
    const cz1 = Math.floor(z1 / RADAR_CELL);
    for (let gx = cx0; gx <= cx1; gx++) {
      for (let gz = cz0; gz <= cz1; gz++) {
        addLine(`${gx},${gz}`, pts);
      }
    }
  }
  localGrid = grid;

  // Compute aspect-preserving projection for full-city GPS map canvas
  const cw = fullMap ? fullMap.width : 900;
  const ch = fullMap ? fullMap.height : 700;
  const pad = 28;
  const spanX = Math.max(1, maxX - minX);
  const spanZ = Math.max(1, maxZ - minZ);
  const scale = Math.min((cw - pad * 2) / spanX, (ch - pad * 2) / spanZ);
  const ox = (cw - spanX * scale) * 0.5 - minX * scale;
  const oy = (ch - spanZ * scale) * 0.5 - minZ * scale;
  fullMapProj = { scale, ox, oy, minX, maxX, minZ, maxZ };

  buildFullMapBase(cw, ch);
  populateMapSidebar();
}

function buildFullMapBase(cw, ch) {
  if (!radarData) return;
  const off = document.createElement('canvas');
  off.width = cw;
  off.height = ch;
  const ctx = off.getContext('2d');
  const { scale, ox, oy } = fullMapProj;
  const sx = (x) => ox + x * scale;
  const sy = (z) => oy + z * scale;

  ctx.fillStyle = '#07111b';
  ctx.fillRect(0, 0, cw, ch);

  // Subtle 1 km grid lines
  ctx.strokeStyle = 'rgba(148,163,184,0.06)';
  ctx.lineWidth = 1;
  for (let gx = -6000; gx <= 6000; gx += 1000) {
    const px = sx(gx);
    ctx.beginPath(); ctx.moveTo(px, 0); ctx.lineTo(px, ch); ctx.stroke();
  }
  for (let gz = -7000; gz <= 6000; gz += 1000) {
    const py = sy(gz);
    ctx.beginPath(); ctx.moveTo(0, py); ctx.lineTo(cw, py); ctx.stroke();
  }

  // Parks
  ctx.fillStyle = '#133128';
  for (const poly of radarData.parks || []) {
    if (poly.length < 3) continue;
    ctx.beginPath();
    ctx.moveTo(sx(poly[0][0]), sy(poly[0][1]));
    for (let i = 1; i < poly.length; i++) ctx.lineTo(sx(poly[i][0]), sy(poly[i][1]));
    ctx.closePath();
    ctx.fill();
  }

  // Lakes & reservoirs
  ctx.fillStyle = '#124e6e';
  for (const w of radarData.waters || []) {
    if (w[0] !== 1) continue;
    const pts = w[2];
    if (!pts || pts.length < 3) continue;
    ctx.beginPath();
    ctx.moveTo(sx(pts[0][0]), sy(pts[0][1]));
    for (let i = 1; i < pts.length; i++) ctx.lineTo(sx(pts[i][0]), sy(pts[i][1]));
    ctx.closePath();
    ctx.fill();
  }

  // Rivers & streams (Subarnarekha, Kharkai, Dimna Jhor)
  ctx.lineCap = 'round';
  ctx.lineJoin = 'round';
  ctx.strokeStyle = '#17628a';
  for (const w of radarData.waters || []) {
    if (w[0] !== 0) continue;
    const pts = w[2];
    if (!pts || pts.length < 2) continue;
    ctx.lineWidth = Math.max(1.2, w[1] * 2.2 * scale);
    ctx.beginPath();
    ctx.moveTo(sx(pts[0][0]), sy(pts[0][1]));
    for (let i = 1; i < pts.length; i++) ctx.lineTo(sx(pts[i][0]), sy(pts[i][1]));
    ctx.stroke();
  }

  // All real residential galis & local streets
  ctx.strokeStyle = 'rgba(100,116,139,0.28)';
  ctx.lineWidth = 0.7;
  ctx.beginPath();
  for (const pts of radarData.local || []) {
    if (pts.length < 2) continue;
    ctx.moveTo(sx(pts[0][0]), sy(pts[0][1]));
    for (let i = 1; i < pts.length; i++) ctx.lineTo(sx(pts[i][0]), sy(pts[i][1]));
  }
  ctx.stroke();

  // Main arterial roads (tertiary -> trunk)
  const clsStyle = [
    ['#64748b', 2.4], // trunk/motorway
    ['#4f647d', 2.0], // primary
    ['#3b4e65', 1.4], // secondary
    ['#2c3c50', 1.0], // tertiary
  ];
  for (let c = 3; c >= 0; c--) {
    const [col, lw] = clsStyle[c];
    ctx.strokeStyle = col;
    ctx.lineWidth = lw;
    ctx.beginPath();
    for (const r of radarData.roads || []) {
      if (r[0] !== c) continue;
      const pts = r[2];
      if (!pts || pts.length < 2) continue;
      ctx.moveTo(sx(pts[0][0]), sy(pts[0][1]));
      for (let i = 1; i < pts.length; i++) ctx.lineTo(sx(pts[i][0]), sy(pts[i][1]));
    }
    ctx.stroke();
  }

  // Bridge highlights (Mango Bridge, Adityapur Toll Bridge, etc.)
  ctx.strokeStyle = 'rgba(217,119,54,0.65)';
  ctx.lineWidth = 2.6;
  ctx.beginPath();
  for (const r of radarData.roads || []) {
    if ((r[1] & 1) === 0) continue;
    const pts = r[2];
    if (!pts || pts.length < 2) continue;
    ctx.moveTo(sx(pts[0][0]), sy(pts[0][1]));
    for (let i = 1; i < pts.length; i++) ctx.lineTo(sx(pts[i][0]), sy(pts[i][1]));
  }
  ctx.stroke();

  // Real dam walls (Dimna Dam & weirs)
  ctx.fillStyle = '#d4cbb8';
  for (const dm of radarData.dams || []) {
    if (dm.length < 3) continue;
    ctx.beginPath();
    ctx.moveTo(sx(dm[0][0]), sy(dm[0][1]));
    for (let i = 1; i < dm.length; i++) ctx.lineTo(sx(dm[i][0]), sy(dm[i][1]));
    ctx.closePath();
    ctx.fill();
  }

  // Real Overture Jamshedpur POIs (schools, colleges, hospitals, malls, stadiums, stations)
  const poiColor = {
    school: '#fbbf24',
    college: '#f59e0b',
    hospital: '#ef4444',
    mall: '#a855f7',
    stadium: '#10b981',
    station: '#38bdf8',
    market: '#fb923c',
  };
  for (const p of radarData.pois || []) {
    ctx.fillStyle = poiColor[p.cat] || '#94a3b8';
    ctx.beginPath();
    ctx.arc(sx(p.x), sy(p.z), 2.5, 0, Math.PI * 2);
    ctx.fill();
  }

  // Jamshedpur neighborhood & landmark labels
  ctx.font = '600 11px "Space Grotesk", system-ui, sans-serif';
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  for (const a of radarData.anchors || []) {
    const px = sx(a.x);
    const py = sy(a.z);
    ctx.lineWidth = 3;
    ctx.strokeStyle = 'rgba(7,17,27,0.88)';
    ctx.strokeText(a.name, px, py - 10);
    ctx.fillStyle = 'rgba(226,232,240,0.86)';
    ctx.fillText(a.name, px, py - 10);
  }

  fullMapBase = off;
}

function populateMapSidebar() {
  if (mapDistrictsEl) {
    mapDistrictsEl.innerHTML = DISTRICT_META.map(
      (d) =>
        `<button type="button" class="map-chip" data-map-dist="${d.id}" style="--chip-accent:${esc(d.accent)}">
          <span class="map-chip-dot"></span>
          <span><strong>${esc(d.area)}</strong> · ${esc(d.title)}</span>
        </button>`
    ).join('');
    mapDistrictsEl.querySelectorAll('[data-map-dist]').forEach((btn) => {
      btn.addEventListener('click', () => driveToDistrict(Number(btn.dataset.mapDist)));
    });
  }
  if (mapAreasEl && radarData) {
    mapAreasEl.innerHTML = (radarData.anchors || [])
      .map(
        (a, i) =>
          `<button type="button" class="map-chip" data-map-anchor="${i}">
            <span>${esc(a.name)}</span>
          </button>`
      )
      .join('');
    mapAreasEl.querySelectorAll('[data-map-anchor]').forEach((btn) => {
      btn.addEventListener('click', () => {
        const a = radarData.anchors[Number(btn.dataset.mapAnchor)];
        if (!a) return;
        if (mapModal && mapModal.open) mapModal.close();
        enterDriveMode();
        const heroOffsets = {
          'Tata Steel Works': [-120, -165, 2.95],
          'Dimna Dam': [-28, 130, -0.28],
          'Mango Bridge': [22, -135, 3.0],
          'Adityapur Toll Bridge': [-10, 135, -0.15],
          'Jubilee Park': [16, 36, 0.42],
          'Tatanagar Jn': [0, -82, Math.PI],
          'JRD Sports Complex': [0, 118, 0],
          'RVS Academy': [15.0, 52.0, -0.18],
          'DAV Bistupur': [-14.0, -96.0, -2.74],
          'DAV Patel Nagar': [0.5, -59.0, -2.72],
          'RVS Courtyard': [0, 11.5, -3.00],
          'DAV Heritage': [0, 0, 1.736],
        };
        const off = heroOffsets[a.name] || [0, 22, 0];
        const tx = a.x + off[0];
        const tz = a.z + off[1];
        if (engine) engine.teleport_to_xz(tx, tz, off[2]);
        pumpChunkStream(tx, tz, 9);
        showToast(`Fast-traveled to ${a.name}`);
      });
    });
  }
  if (mapPoisEl && radarData) {
    const catCol = {
      school: '#fbbf24',
      college: '#f59e0b',
      hospital: '#ef4444',
      mall: '#a855f7',
      stadium: '#10b981',
      station: '#38bdf8',
      market: '#fb923c',
    };
    mapPoisEl.innerHTML = (radarData.pois || [])
      .map(
        (p, i) =>
          `<button type="button" class="map-chip" data-map-poi="${i}" style="--chip-accent:${catCol[p.cat] || '#94a3b8'}">
            <span class="map-chip-dot"></span>
            <span>${esc(p.name)}</span>
          </button>`
      )
      .join('');
    mapPoisEl.querySelectorAll('[data-map-poi]').forEach((btn) => {
      btn.addEventListener('click', () => {
        const p = radarData.pois[Number(btn.dataset.mapPoi)];
        if (!p) return;
        if (mapModal && mapModal.open) mapModal.close();
        enterDriveMode();
        if (engine) engine.teleport_to_xz(p.x, p.z + 24, 0);
        pumpChunkStream(p.x, p.z + 24, 9);
        showToast(`Fast-traveled to ${p.name}`);
      });
    });
  }
}

async function fetchAndIngestChunk(tx, tz) {
  const key = `${tx},${tz}`;
  if (!engine || !validTiles.has(key) || engine.has_chunk(tx, tz)) return;
  if (chunkCache.has(key)) {
    const cached = chunkCache.get(key);
    chunkCache.delete(key);
    chunkCache.set(key, cached);
    engine.ingest_chunk(tx, tz, cached);
    return;
  }
  if (inflightChunks.has(key)) return;
  inflightChunks.add(key);
  try {
    const res = await fetch(`/chunks/t_${tx}_${tz}.bin?v=15`);
    if (res.ok) {
      const bytes = new Uint8Array(await res.arrayBuffer());
      chunkCache.set(key, bytes);
      if (chunkCache.size > 120) {
        const oldest = chunkCache.keys().next().value;
        chunkCache.delete(oldest);
      }
      if (engine && !engine.has_chunk(tx, tz)) {
        engine.ingest_chunk(tx, tz, bytes);
      }
    }
  } catch {
    // ignore transient offline fetch glitch; retries next pass
  } finally {
    inflightChunks.delete(key);
  }
}

function pumpChunkStream(wx, wz, maxStarts = 4) {
  if (!engine || validTiles.size === 0) return;
  const ctx = Math.floor(wx / TILE_SIZE);
  const ctz = Math.floor(wz / TILE_SIZE);
  const radius = currentQuality === 2 ? 3 : currentQuality === 1 ? 2 : 1;
  engine.evict_distant_chunks(radius + 1);

  const wanted = [];
  for (let dx = -radius; dx <= radius; dx++) {
    for (let dz = -radius; dz <= radius; dz++) {
      const tx = ctx + dx;
      const tz = ctz + dz;
      const key = `${tx},${tz}`;
      if (validTiles.has(key) && !engine.has_chunk(tx, tz) && !inflightChunks.has(key)) {
        wanted.push([dx * dx + dz * dz, tx, tz]);
      }
    }
  }
  wanted.sort((a, b) => a[0] - b[0]);
  const limit = Math.min(maxStarts, Math.max(0, 6 - inflightChunks.size));
  for (let i = 0; i < wanted.length && i < limit; i++) {
    fetchAndIngestChunk(wanted[i][1], wanted[i][2]);
  }
}

function renderFullMap() {
  if (!fmCtx || !fullMap) return;
  const cw = fullMap.width;
  const ch = fullMap.height;
  fmCtx.clearRect(0, 0, cw, ch);
  if (fullMapBase) {
    fmCtx.drawImage(fullMapBase, 0, 0);
  } else {
    fmCtx.fillStyle = '#07111b';
    fmCtx.fillRect(0, 0, cw, ch);
    fmCtx.fillStyle = '#94a3b8';
    fmCtx.font = '500 14px system-ui, sans-serif';
    fmCtx.textAlign = 'center';
    fmCtx.fillText('Loading Jamshedpur map data...', cw / 2, ch / 2);
    return;
  }

  const { scale, ox, oy } = fullMapProj;
  const sx = (x) => ox + x * scale;
  const sy = (z) => oy + z * scale;

  // GPS route dashed line + target beacon
  if (lastGps) {
    fmCtx.save();
    fmCtx.setLineDash([7, 6]);
    fmCtx.strokeStyle = 'rgba(34,211,238,0.82)';
    fmCtx.lineWidth = 2.2;
    fmCtx.beginPath();
    fmCtx.moveTo(sx(lastCarX), sy(lastCarZ));
    fmCtx.lineTo(sx(lastGps.x), sy(lastGps.z));
    fmCtx.stroke();
    fmCtx.restore();

    fmCtx.strokeStyle = '#22d3ee';
    fmCtx.lineWidth = 2.5;
    fmCtx.beginPath();
    fmCtx.arc(sx(lastGps.x), sy(lastGps.z), 10, 0, Math.PI * 2);
    fmCtx.stroke();
    fmCtx.fillStyle = 'rgba(34,211,238,0.22)';
    fmCtx.fill();
  }

  // 6 Portfolio district pins
  for (const d of DISTRICT_META) {
    const px = sx(d.px);
    const py = sy(d.pz);
    fmCtx.fillStyle = d.accent;
    fmCtx.beginPath();
    fmCtx.arc(px, py, 6.2, 0, Math.PI * 2);
    fmCtx.fill();
    fmCtx.strokeStyle = '#07111b';
    fmCtx.lineWidth = 2;
    fmCtx.stroke();
  }

  // Player chevron
  fmCtx.save();
  fmCtx.translate(sx(lastCarX), sy(lastCarZ));
  fmCtx.rotate(-lastCarYaw);
  fmCtx.fillStyle = '#ffffff';
  fmCtx.strokeStyle = '#07111b';
  fmCtx.lineWidth = 2;
  fmCtx.beginPath();
  fmCtx.moveTo(0, -10);
  fmCtx.lineTo(7, 7);
  fmCtx.lineTo(0, 3.5);
  fmCtx.lineTo(-7, 7);
  fmCtx.closePath();
  fmCtx.fill();
  fmCtx.stroke();
  fmCtx.restore();
}

function openMapModal() {
  if (!mapModal) return;
  if (!mapModal.open) mapModal.showModal();
  renderFullMap();
}

const minimapOpenBtn = document.getElementById('minimap-open');
if (minimapOpenBtn) {
  minimapOpenBtn.addEventListener('click', () => openMapModal());
}
if (mapClose) {
  mapClose.addEventListener('click', () => mapModal.close());
}
if (mapModal) {
  mapModal.addEventListener('click', (e) => {
    if (e.target === mapModal) mapModal.close();
  });
}
if (fullMap) {
  fullMap.addEventListener('click', (e) => {
    if (!radarData) return;
    const rect = fullMap.getBoundingClientRect();
    const cx = ((e.clientX - rect.left) / rect.width) * fullMap.width;
    const cy = ((e.clientY - rect.top) / rect.height) * fullMap.height;
    const { scale, ox, oy, minX, maxX, minZ, maxZ } = fullMapProj;
    const wx = Math.max(minX, Math.min(maxX, (cx - ox) / scale));
    const wz = Math.max(minZ, Math.min(maxZ, (cy - oy) / scale));

    if (e.shiftKey) {
      if (mapModal && mapModal.open) mapModal.close();
      enterDriveMode();
      if (engine) engine.teleport_to_xz(wx, wz, 0);
      showToast(`Fast-traveled to ${zoneName(wx, wz, -1)}`);
      return;
    }

    lastGps = { x: wx, z: wz };
    if (engine) engine.set_gps_target(wx, wz);
    renderFullMap();
    const distKm = (Math.hypot(wx - lastCarX, wz - lastCarZ) / 1000).toFixed(1);
    showToast(`GPS set · ${zoneName(wx, wz, -1)} (${distKm} km)`);
  });
}

function renderMinimap(carX, carZ, carYaw, activeId, dyn, gps) {
  const w = minimap.width;
  const h = minimap.height;
  const cx = w * 0.5;
  const cy = h * 0.5;
  const halfView = 620; // ±620m zoomed city radar
  const scale = cx / halfView;

  mmCtx.clearRect(0, 0, w, h);
  mmCtx.fillStyle = '#09131e';
  mmCtx.fillRect(0, 0, w, h);

  if (radarData) {
    const minVx = carX - halfView - 80;
    const maxVx = carX + halfView + 80;
    const minVz = carZ - halfView - 80;
    const maxVz = carZ + halfView + 80;
    const sx = (x) => cx + (x - carX) * scale;
    const sy = (z) => cy + (z - carZ) * scale;

    // Parks
    mmCtx.fillStyle = '#133128';
    for (const poly of radarData.parks || []) {
      if (poly.length < 3) continue;
      mmCtx.beginPath();
      mmCtx.moveTo(sx(poly[0][0]), sy(poly[0][1]));
      for (let i = 1; i < poly.length; i++) mmCtx.lineTo(sx(poly[i][0]), sy(poly[i][1]));
      mmCtx.closePath();
      mmCtx.fill();
    }

    // Lakes
    mmCtx.fillStyle = '#124e6e';
    for (const wt of radarData.waters || []) {
      if (wt[0] !== 1) continue;
      const pts = wt[2];
      if (!pts || pts.length < 3) continue;
      mmCtx.beginPath();
      mmCtx.moveTo(sx(pts[0][0]), sy(pts[0][1]));
      for (let i = 1; i < pts.length; i++) mmCtx.lineTo(sx(pts[i][0]), sy(pts[i][1]));
      mmCtx.closePath();
      mmCtx.fill();
    }

    // Rivers
    mmCtx.lineCap = 'round';
    mmCtx.lineJoin = 'round';
    mmCtx.strokeStyle = '#17628a';
    for (const wt of radarData.waters || []) {
      if (wt[0] !== 0) continue;
      const pts = wt[2];
      if (!pts || pts.length < 2) continue;
      mmCtx.lineWidth = Math.max(2, wt[1] * 2.0 * scale);
      mmCtx.beginPath();
      mmCtx.moveTo(sx(pts[0][0]), sy(pts[0][1]));
      for (let i = 1; i < pts.length; i++) mmCtx.lineTo(sx(pts[i][0]), sy(pts[i][1]));
      mmCtx.stroke();
    }

    // Local galis culled via 512m spatial buckets
    if (localGrid) {
      const gx0 = Math.floor(minVx / RADAR_CELL);
      const gx1 = Math.floor(maxVx / RADAR_CELL);
      const gz0 = Math.floor(minVz / RADAR_CELL);
      const gz1 = Math.floor(maxVz / RADAR_CELL);
      mmCtx.strokeStyle = '#253447';
      mmCtx.lineWidth = Math.max(1.2, 5.2 * scale);
      mmCtx.beginPath();
      for (let gx = gx0; gx <= gx1; gx++) {
        for (let gz = gz0; gz <= gz1; gz++) {
          const list = localGrid.get(`${gx},${gz}`);
          if (!list) continue;
          for (let i = 0; i < list.length; i++) {
            const pts = list[i];
            mmCtx.moveTo(sx(pts[0][0]), sy(pts[0][1]));
            for (let j = 1; j < pts.length; j++) {
              mmCtx.lineTo(sx(pts[j][0]), sy(pts[j][1]));
            }
          }
        }
      }
      mmCtx.stroke();
    }

    // Main arterial roads
    const clsColors = ['#6b7f96', '#556a82', '#3f536a', '#314256'];
    const clsW = [14, 11.5, 9.2, 7.2];
    for (let c = 3; c >= 0; c--) {
      mmCtx.strokeStyle = clsColors[c];
      mmCtx.lineWidth = Math.max(1.8, clsW[c] * scale);
      mmCtx.beginPath();
      for (const r of radarData.roads || []) {
        if (r[0] !== c) continue;
        const pts = r[2];
        if (!pts || pts.length < 2) continue;
        mmCtx.moveTo(sx(pts[0][0]), sy(pts[0][1]));
        for (let i = 1; i < pts.length; i++) mmCtx.lineTo(sx(pts[i][0]), sy(pts[i][1]));
      }
      mmCtx.stroke();
    }
  }

  // Subtle range ring
  mmCtx.strokeStyle = 'rgba(34,211,238,0.16)';
  mmCtx.lineWidth = 1.5;
  mmCtx.beginPath();
  mmCtx.arc(cx, cy, cx * 0.52, 0, Math.PI * 2);
  mmCtx.stroke();

  // GPS route line + target marker
  if (gps) {
    const gx = cx + (gps.x - carX) * scale;
    const gy = cy + (gps.z - carZ) * scale;
    mmCtx.save();
    mmCtx.setLineDash([6, 5]);
    mmCtx.strokeStyle = 'rgba(34,211,238,0.85)';
    mmCtx.lineWidth = 2.2;
    mmCtx.beginPath();
    mmCtx.moveTo(cx, cy);
    mmCtx.lineTo(gx, gy);
    mmCtx.stroke();
    mmCtx.restore();

    const ang = Math.atan2(gy - cy, gx - cx);
    const maxR = cx - 10;
    const distPx = Math.hypot(gx - cx, gy - cy);
    const tx = distPx > maxR ? cx + Math.cos(ang) * maxR : gx;
    const ty = distPx > maxR ? cy + Math.sin(ang) * maxR : gy;
    mmCtx.fillStyle = '#22d3ee';
    mmCtx.beginPath();
    mmCtx.arc(tx, ty, 5.2, 0, Math.PI * 2);
    mmCtx.fill();
    mmCtx.strokeStyle = '#071019';
    mmCtx.lineWidth = 2;
    mmCtx.stroke();
  }

  // Dynamic knockable cones (18 * 2 floats) + uncollected boost crystals (20 * 3 floats)
  if (dyn && dyn.length >= 36) {
    mmCtx.fillStyle = '#f97316';
    for (let i = 0; i < 18; i++) {
      const dx = dyn[i * 2] - carX;
      const dz = dyn[i * 2 + 1] - carZ;
      if (Math.abs(dx) > halfView || Math.abs(dz) > halfView) continue;
      mmCtx.fillRect(cx + dx * scale - 2, cy + dz * scale - 2, 4, 4);
    }
    const maxTok = Math.min(20, Math.floor((dyn.length - 36) / 3));
    mmCtx.fillStyle = '#22d3ee';
    for (let i = 0; i < maxTok; i++) {
      const base = 36 + i * 3;
      if (dyn[base + 2] > 0.5) continue;
      const dx = dyn[base] - carX;
      const dz = dyn[base + 1] - carZ;
      if (Math.abs(dx) > halfView || Math.abs(dz) > halfView) continue;
      mmCtx.beginPath();
      mmCtx.arc(cx + dx * scale, cy + dz * scale, 3.8, 0, Math.PI * 2);
      mmCtx.fill();
    }
  }

  // 6 Portfolio district pins (clamped to radar edge when far away)
  for (const d of DISTRICT_META) {
    const dx = d.px - carX;
    const dz = d.pz - carZ;
    let px = cx + dx * scale;
    let py = cy + dz * scale;
    const distPx = Math.hypot(px - cx, py - cy);
    const maxR = cx - 9;
    const onEdge = distPx > maxR;
    if (onEdge) {
      const ang = Math.atan2(py - cy, px - cx);
      px = cx + Math.cos(ang) * maxR;
      py = cy + Math.sin(ang) * maxR;
    }
    if (activeId === d.id) {
      mmCtx.strokeStyle = d.accent;
      mmCtx.lineWidth = 3;
      mmCtx.beginPath();
      mmCtx.arc(px, py, 10, 0, Math.PI * 2);
      mmCtx.stroke();
    }
    mmCtx.fillStyle = d.accent;
    mmCtx.globalAlpha = onEdge ? 0.78 : 1;
    mmCtx.beginPath();
    mmCtx.arc(px, py, onEdge ? 4.4 : 6, 0, Math.PI * 2);
    mmCtx.fill();
    mmCtx.globalAlpha = 1;
    mmCtx.strokeStyle = '#071019';
    mmCtx.lineWidth = 1.8;
    mmCtx.stroke();
  }

  // Player sports coupe arrow centered
  mmCtx.save();
  mmCtx.translate(cx, cy);
  mmCtx.rotate(-carYaw);
  mmCtx.fillStyle = '#ffffff';
  mmCtx.strokeStyle = '#071019';
  mmCtx.lineWidth = 1.6;
  mmCtx.beginPath();
  mmCtx.moveTo(0, -10);
  mmCtx.lineTo(7, 7);
  mmCtx.lineTo(0, 3.5);
  mmCtx.lineTo(-7, 7);
  mmCtx.closePath();
  mmCtx.fill();
  mmCtx.stroke();
  mmCtx.restore();
}

function zoneName(x, z, activeId) {
  if (activeId >= 0 && DISTRICT_META[activeId]) {
    return `${DISTRICT_META[activeId].area} · ${DISTRICT_META[activeId].label}`;
  }
  if (radarData && radarData.anchors && radarData.anchors.length) {
    let bestName = 'Jamshedpur';
    let bestD = Infinity;
    for (const a of radarData.anchors) {
      const dist = Math.hypot(x - a.x, z - a.z);
      if (dist < bestD) {
        bestD = dist;
        bestName = a.name;
      }
    }
    return bestName;
  }
  return 'Sakchi';
}

function resizeCanvas() {
  if (!engine) return;
  const w = window.innerWidth;
  const h = window.innerHeight;
  const targetMm = w <= 860 || isCoarsePointer ? 192 : 320;
  if (minimap.width !== targetMm) {
    minimap.width = targetMm;
    minimap.height = targetMm;
  }
  canvas.width = Math.round(w * renderDpr);
  canvas.height = Math.round(h * renderDpr);
  engine.resize(w, h, renderDpr);
  if (telDpr) telDpr.textContent = `${renderDpr.toFixed(1)}×`;
}

function applyDeepLink() {
  const path = window.location.pathname.replace(/\/+$/, '') || '/';
  if (path === '/work') {
    openDrawer('work', null, false);
  } else if (path.startsWith('/work/')) {
    const slug = path.slice('/work/'.length);
    openDrawer('project', slug, false);
  } else if (path === '/about') {
    openDrawer('about', null, false);
  } else if (path === '/contact') {
    openDrawer('contact', null, false);
  }
}

async function boot() {
  try {
    bootFill.style.width = '20%';
    bootLabel.textContent = 'Loading WebAssembly, Dalma Hills terrain & skyline';
    const [, terrRes, skyRes, radarRes] = await Promise.all([
      init({ module_or_path: '/pkg/portfolio_wasm_bg.wasm?v=17' }),
      fetch('/terrain.bin?v=15'),
      fetch('/skyline.bin?v=15'),
      fetch('/radar.json?v=17'),
    ]);
    if (!terrRes.ok) throw new Error(`terrain.bin HTTP ${terrRes.status}`);
    if (!skyRes.ok) throw new Error(`skyline.bin HTTP ${skyRes.status}`);
    if (!radarRes.ok) throw new Error(`radar.json HTTP ${radarRes.status}`);

    bootFill.style.width = '52%';
    bootLabel.textContent = 'Building 20km Jamshedpur terrain & POI index';
    const [terrBuf, skyBuf, parsedRadar] = await Promise.all([
      terrRes.arrayBuffer(),
      skyRes.arrayBuffer(),
      radarRes.json(),
    ]);
    radarData = parsedRadar;
    validTiles.clear();
    for (const pair of radarData.tiles || []) {
      validTiles.add(`${pair[0]},${pair[1]}`);
    }
    initRadarStructures(radarData);

    bootFill.style.width = '72%';
    bootLabel.textContent = 'Uploading Dalma Hills, Tata Steel & skyline';
    engine = new GameEngine('gl-canvas');
    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    engine.set_reduced_motion(reduced);
    currentQuality = isCoarsePointer ? 0 : 1;
    engine.set_quality(currentQuality);
    engine.load_terrain_data(new Uint8Array(terrBuf));
    engine.load_skyline_data(new Uint8Array(skyBuf));

    bootFill.style.width = '88%';
    bootLabel.textContent = 'Streaming Sakchi & Bistupur buildings';
    // Pre-warm immediate 3x3 Sakchi tiles so title screen opens straight onto dense Jamshedpur!
    const warm = [];
    for (let dx = -1; dx <= 1; dx++) {
      for (let dz = -1; dz <= 1; dz++) {
        warm.push(fetchAndIngestChunk(dx, dz));
      }
    }
    await Promise.all(warm);
    pumpChunkStream(0, 24, 6);
    console.info(`RITESH.CITY v2 ready (${validTiles.size} JPK2 chunks, ${engine.loaded_tile_count()} loaded in Sakchi)`);

    resizeCanvas();
    window.addEventListener('resize', resizeCanvas);
    window.addEventListener('orientationchange', () => setTimeout(resizeCanvas, 180));

    // Handle mobile OS reclaiming WebGL context in background
    canvas.addEventListener('webglcontextlost', (e) => {
      e.preventDefault();
      contextLost = true;
      const t = document.getElementById('webgl-error-title');
      const d = document.getElementById('webgl-error-desc');
      if (t) t.textContent = 'Graphics context paused';
      if (d) d.textContent = 'Your browser paused the 3D view. Switch back or reload to keep driving.';
      webglError.hidden = false;
    });
    canvas.addEventListener('webglcontextrestored', () => {
      contextLost = false;
      webglError.hidden = true;
      resizeCanvas();
    });

    telTris.textContent = engine.triangle_count().toLocaleString();
    setMode('title');
    applyDeepLink();

    bootFill.style.width = '100%';
    bootLabel.textContent = 'Ready to drive Jamshedpur';
    requestAnimationFrame(() => bootScreen.classList.add('hidden'));

    let prev = performance.now();
    let frameCount = 0;
    let emaFrameMs = 16.6;
    let lastScaleAdjust = performance.now();

    // Cached DOM values to skip redundant text/style mutations
    let prevKmh = -1;
    let prevGear = '';
    let prevDrift = false;
    let prevBoost = false;
    let prevTokText = '';
    let prevCones = -1;
    let prevZone = '';
    let prevHead = '';
    let prevMood = -1;
    let prevPadId = -99;

    const tick = (now) => {
      if (pageHidden) {
        rafId = 0;
        return;
      }
      const rawMs = now - prev;
      const dt = Math.min(Math.max(rawMs, 1) / 1000, 0.05);
      prev = now;
      frameCount += 1;

      if (contextLost) {
        rafId = requestAnimationFrame(tick);
        return;
      }

      // Adaptive DPR governor: keeps framerates smooth on mid-range phones
      if (rawMs < 120) {
        emaFrameMs = emaFrameMs * 0.92 + rawMs * 0.08;
        if (now - lastScaleAdjust > 1800) {
          if (emaFrameMs > 27 && renderDpr > 0.78) {
            renderDpr = Math.max(0.75, +(renderDpr - 0.15).toFixed(2));
            resizeCanvas();
            lastScaleAdjust = now;
          } else if (emaFrameMs < 14.5 && renderDpr < maxDeviceDpr) {
            renderDpr = Math.min(maxDeviceDpr, +(renderDpr + 0.1).toFixed(2));
            resizeCanvas();
            lastScaleAdjust = now;
          }
        }
      }

      const modalOpen = Boolean(drawer.open || (mapModal && mapModal.open));
      if (!modalOpen) {
        const up = keys.has('KeyW') || keys.has('ArrowUp') || touch.gas;
        const down = keys.has('KeyS') || keys.has('ArrowDown') || touch.brake;
        const left = keys.has('KeyA') || keys.has('ArrowLeft') || touch.left;
        const right = keys.has('KeyD') || keys.has('ArrowRight') || touch.right;
        const drift = keys.has('Space') || touch.drift;
        const boost = keys.has('ShiftLeft') || keys.has('ShiftRight') || touch.boost;
        engine.set_input((up ? 1 : 0) - (down ? 1 : 0), (right ? 1 : 0) - (left ? 1 : 0), drift, boost);
      } else {
        engine.set_input(0, 0, false, false);
      }

      engine.step_and_render(dt);

      const h = engine.get_hud_state();
      const kmh = Math.round(h[0]);
      const gear = Math.round(h[1]);
      const gearStr = gear === -1 ? 'R' : gear === 0 ? 'P' : String(gear);
      const boostCharge = h[2];
      const drifting = h[3] > 0.5;
      const boostActive = h[4] > 0.5;
      const tokCol = Math.round(h[5]);
      const tokTot = Math.round(h[6]);
      const conesHit = Math.round(h[7]);
      const activeId = Math.round(h[8]);
      const carX = h[9];
      const carZ = h[10];
      const carYaw = h[11];
      const evTok = Math.round(h[13]);
      const evCone = Math.round(h[14]);
      const evWall = Math.round(h[15]);
      const thr = h[16];
      const heading = `${String(Math.round(h[18])).padStart(3, '0')}°`;
      const moodIdx = h.length > 19 ? Math.round(h[19]) : 0;
      const gpsActive = h.length > 22 && h[22] > 0.5;
      lastCarX = carX;
      lastCarZ = carZ;
      lastCarYaw = carYaw;
      lastGps = gpsActive ? { x: h[20], z: h[21] } : null;

      // Audio & haptic feedback events
      audio.update(kmh, thr, drifting, boostActive);
      if (evTok !== lastEvToken) {
        lastEvToken = evTok;
        audio.chime();
        haptic(20);
        showToast(`Boost Crystal ${tokCol}/${tokTot}`);
      }
      if (evCone !== lastEvCone) {
        lastEvCone = evCone;
        audio.bump(false);
        haptic(12);
      }
      if (evWall !== lastEvWall) {
        lastEvWall = evWall;
        audio.bump(true);
        haptic(24);
      }

      // Deduplicated telemetry DOM writes
      if (kmh !== prevKmh) {
        prevKmh = kmh;
        speedVal.textContent = String(kmh);
      }
      if (gearStr !== prevGear) {
        prevGear = gearStr;
        gearVal.textContent = gearStr;
      }
      if (drifting !== prevDrift) {
        prevDrift = drifting;
        flagDrift.classList.toggle('on', drifting);
      }
      if (boostActive !== prevBoost) {
        prevBoost = boostActive;
        flagBoost.classList.toggle('on', boostActive);
      }
      const tokText = `${tokCol}/${tokTot}`;
      if (tokText !== prevTokText) {
        prevTokText = tokText;
        hudTokens.textContent = tokText;
      }
      if (conesHit !== prevCones) {
        prevCones = conesHit;
        hudCones.textContent = String(conesHit);
      }
      if (moodIdx !== prevMood) {
        prevMood = moodIdx;
        if (moodLabel) moodLabel.textContent = MOOD_NAMES[moodIdx] || 'Day';
      }
      boostFill.style.transform = `scaleX(${Math.max(0, Math.min(1, boostCharge)).toFixed(3)})`;

      const zName = zoneName(carX, carZ, activeId);
      if (zName !== prevZone) {
        prevZone = zName;
        zoneLabel.textContent = zName;
      }
      if (heading !== prevHead) {
        prevHead = heading;
        headingLabel.textContent = heading;
      }
      if (frameCount % 8 === 0) {
        telDraws.textContent = String(engine.draw_call_count());
        telTris.textContent = engine.triangle_count().toLocaleString();
      }
      if (frameCount % 12 === 0) {
        pumpChunkStream(carX, carZ, 4);
      }

      // Active drive-in pad prompt
      activeDistrictId = activeId;
      const showPad = started && activeId >= 0 && !modalOpen;
      if (showPad && prevPadId !== activeId) {
        prevPadId = activeId;
        const d = DISTRICT_META[activeId];
        padPrompt.hidden = false;
        padDot.style.background = d.accent;
        padDot.style.color = d.accent;
        padKicker.textContent = d.kicker;
        padTitle.textContent = d.title;
        haptic(10);
      } else if (!showPad && prevPadId !== -1) {
        prevPadId = -1;
        padPrompt.hidden = true;
      }

      // 3D world-projected district pin tags (skip work on title screen / open drawer / map modal)
      if (started && !modalOpen) {
        const pins = engine.get_world_pins();
        const vw = window.innerWidth;
        const vh = window.innerHeight;
        const topClamp = vw <= 860 && vh > 520 ? 238 : vw <= 860 ? 136 : 88;
        const botClamp = vw <= 860 ? 118 : 96;
        for (let i = 0; i < DISTRICT_META.length; i++) {
          const sx = pins[i * 4];
          const sy = pins[i * 4 + 1];
          const dist = Math.round(pins[i * 4 + 3]);
          const vis = pins[i * 4 + 2] > 0.5 && activeId !== i && dist < 420;
          const pEl = pinEls[i];
          pEl.btn.classList.toggle('visible', vis);
          if (vis) {
            const px = Math.max(66, Math.min(vw - 66, sx * vw));
            const py = Math.max(topClamp, Math.min(vh - botClamp, sy * vh));
            pEl.btn.style.left = `${px.toFixed(1)}px`;
            pEl.btn.style.top = `${py.toFixed(1)}px`;
            pEl.distEl.textContent = `${dist}m`;
          }
        }

        // Throttle minimap canvas redraws to 30Hz on coarse mobile screens
        if (!isCoarsePointer || frameCount % 2 === 0) {
          const dyn = engine.get_dynamic_map_state();
          renderMinimap(carX, carZ, carYaw, activeId, dyn, lastGps);
        }
      }

      rafId = requestAnimationFrame(tick);
    };

    document.addEventListener('visibilitychange', () => {
      pageHidden = document.hidden;
      if (!pageHidden && !rafId) {
        prev = performance.now();
        rafId = requestAnimationFrame(tick);
      }
      if (pageHidden) {
        keys.clear();
        clearAllTouch();
      }
    });

    rafId = requestAnimationFrame(tick);
  } catch (err) {
    console.error('RITESH.CITY boot error:', err);
    bootScreen.classList.add('hidden');
    webglError.hidden = false;
  }
}

boot();
