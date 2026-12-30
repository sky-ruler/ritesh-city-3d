import init, { GameEngine } from '/pkg/portfolio_wasm.js?v=23';
import {
  SITE,
  PROJECTS,
  MORE_PROJECTS,
  CAPABILITIES,
  TIMELINE,
  SKILL_GROUPS,
  PRINCIPLES,
} from '/data.js?v=12';

const ZONE_DISTRICTS_META = {
  0: [
    { id: 0, label: PROJECTS[0].zoneTitle, area: 'DAV Gate', title: PROJECTS[0].title, kicker: `DAV Bistupur Gate · ${PROJECTS[0].category}`, accent: PROJECTS[0].accent, px: -2693.2, pz: 751.6, kind: 'project', slug: PROJECTS[0].slug },
    { id: 1, label: PROJECTS[1].zoneTitle, area: 'DAV Heritage', title: PROJECTS[1].title, kicker: `Heritage Rotunda · ${PROJECTS[1].category}`, accent: PROJECTS[1].accent, px: -2668.0, pz: 824.0, kind: 'project', slug: PROJECTS[1].slug },
    { id: 2, label: PROJECTS[2].zoneTitle, area: 'Inner Circle', title: PROJECTS[2].title, kicker: `Inner Circle Rd · ${PROJECTS[2].category}`, accent: PROJECTS[2].accent, px: -2507.2, pz: 614.4, kind: 'project', slug: PROJECTS[2].slug },
    { id: 3, label: PROJECTS[3].zoneTitle, area: 'Kharkai Link', title: PROJECTS[3].title, kicker: `Kharkai Link Rd · ${PROJECTS[3].category}`, accent: PROJECTS[3].accent, px: -2927.8, pz: 570.9, kind: 'project', slug: PROJECTS[3].slug },
    { id: 4, label: 'About Ritesh', area: 'P&M Mall Rd', title: 'About & Stack', kicker: 'P&M Hi-Tech · Bistupur', accent: '#ec8f52', px: -2751.8, pz: 1214.6, kind: 'about' },
    { id: 5, label: 'Contact Beacon', area: 'TMH North', title: 'Contact & Links', kicker: 'Outer Circle · Bistupur', accent: '#38bdf8', px: -2427.9, pz: 538.2, kind: 'contact' },
  ],
  1: [
    { id: 0, label: PROJECTS[0].zoneTitle, area: 'RVS Gate', title: PROJECTS[0].title, kicker: `RVS Academy · Dimna Rd`, accent: PROJECTS[0].accent, px: 3022.7, pz: -4326.9, kind: 'project', slug: PROJECTS[0].slug },
    { id: 1, label: PROJECTS[1].zoneTitle, area: 'RVS Courtyard', title: PROJECTS[1].title, kicker: `Ran Vijay Singh Academy`, accent: PROJECTS[1].accent, px: 3048.4, pz: -4403.7, kind: 'project', slug: PROJECTS[1].slug },
    { id: 2, label: PROJECTS[2].zoneTitle, area: 'Mango Bridge', title: PROJECTS[2].title, kicker: `Subarnarekha Twin Bridge`, accent: PROJECTS[2].accent, px: 894.9, pz: -1568.2, kind: 'project', slug: PROJECTS[2].slug },
    { id: 3, label: PROJECTS[3].zoneTitle, area: 'Mango Chowk', title: PROJECTS[3].title, kicker: `Mango Market · Temples & Shops`, accent: PROJECTS[3].accent, px: 916.9, pz: -2638.7, kind: 'project', slug: PROJECTS[3].slug },
    { id: 4, label: 'About Ritesh', area: 'Dimna Rd / MGM', title: 'About & Stack', kicker: 'MGM Hospital · NH-33', accent: '#ec8f52', px: 2873.8, pz: -3713.6, kind: 'about' },
    { id: 5, label: 'Contact Beacon', area: 'Dimna Lake', title: 'Contact & Links', kicker: 'Dimna Lake & Dam', accent: '#38bdf8', px: 4758.6, pz: -5814.7, kind: 'contact' },
  ],
};

let DISTRICT_META = ZONE_DISTRICTS_META[0].map((d) => ({ ...d }));
let currentZoneId = 0;
const zoneCache = new Map();
let cityMapData = null;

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
  const d = DISTRICT_META[id];
  if (currentZoneId === 1 && d && mangoManifest) {
    const sp = (mangoManifest.spawns || []).find((s) => s.id === id);
    switchZone(1, d.px, d.pz, sp ? sp.yaw : null);
    return;
  }
  if (engine) engine.teleport_to_district(id);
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
// =========================================================================
// Google-Maps-Style Interactive Jamshedpur Map + Seamless DAV/RVS Switcher
// =========================================================================
const LAT0 = 22.8046;
const LON0 = 86.2029;
const MLAT = 111320.0;
const MLON = MLAT * Math.cos((LAT0 * Math.PI) / 180);

function worldToLatLon(x, z) {
  return [LAT0 - z / MLAT, LON0 + x / MLON];
}

function fmtDist(m) {
  return m >= 1000 ? `${(m / 1000).toFixed(2)} km` : `${Math.round(m)} m`;
}

// Live camera state in world (x, z) meters + pixels-per-meter zoom
let mapView = { cx: 0, cz: -800, ppm: 0.068, minPpm: 0.045, maxPpm: 4.5 };
let mapFilter = 'all';
let mapSearchQuery = '';
let selectedPlace = null;
let mapDrag = null;
let mapPinch = null;
let mapRafPending = false;
let cityLocalGrid = null;
const CITY_CELL = 1024;
const zoneRadars = new Map(); // 0 -> radar_dav, 1 -> radar_rvs

const mapSearchEl = document.getElementById('map-search');
const mapZonesEl = document.getElementById('map-zones');
const mapInfoCard = document.getElementById('map-info-card');
const mapInfoBadge = document.getElementById('map-info-badge');
const mapInfoTitle = document.getElementById('map-info-title');
const mapInfoDesc = document.getElementById('map-info-desc');
const mapInfoMeta = document.getElementById('map-info-meta');
const mapInfoDrive = document.getElementById('map-info-drive');
const mapInfoGps = document.getElementById('map-info-gps');
const mapInfoZoom = document.getElementById('map-info-zoom');
const mapInfoClose = document.getElementById('map-info-close');
const mapScaleLine = document.getElementById('map-scale-line');
const mapScaleLabel = document.getElementById('map-scale-label');
const btnZoneDav = document.getElementById('btn-zone-dav');
const btnZoneRvs = document.getElementById('btn-zone-rvs');

function scheduleMapRender() {
  if (mapRafPending) return;
  mapRafPending = true;
  requestAnimationFrame(() => {
    mapRafPending = false;
    renderFullMap();
  });
}

function sizeFullMapCanvas() {
  if (!fullMap) return;
  const rect = fullMap.getBoundingClientRect();
  const dpr = Math.min(window.devicePixelRatio || 1, 2);
  const w = Math.max(300, Math.round(rect.width * dpr));
  const h = Math.max(240, Math.round(rect.height * dpr));
  if (fullMap.width !== w || fullMap.height !== h) {
    fullMap.width = w;
    fullMap.height = h;
  }
}

function fitMapToCity() {
  if (!fullMap || !cityMapData) return;
  sizeFullMapCanvas();
  const [minX, maxX, minZ, maxZ] = cityMapData.bounds || [-6400, 6600, -7000, 6000];
  const cw = fullMap.width;
  const ch = fullMap.height;
  const pad = Math.min(cw, ch) * 0.06;
  const spanX = Math.max(100, maxX - minX);
  const spanZ = Math.max(100, maxZ - minZ);
  const ppm = Math.min((cw - pad * 2) / spanX, (ch - pad * 2) / spanZ);
  mapView.minPpm = ppm * 0.85;
  mapView.cx = (minX + maxX) * 0.5;
  mapView.cz = (minZ + maxZ) * 0.5;
  mapView.ppm = ppm;
  scheduleMapRender();
}

function clampMapView() {
  mapView.ppm = Math.max(mapView.minPpm, Math.min(mapView.maxPpm, mapView.ppm));
  mapView.cx = Math.max(-6800, Math.min(7000, mapView.cx));
  mapView.cz = Math.max(-7400, Math.min(6400, mapView.cz));
}

function zoomMapAround(screenX, screenY, factor) {
  if (!fullMap) return;
  const cw = fullMap.width;
  const ch = fullMap.height;
  const wx = mapView.cx + (screenX - cw * 0.5) / mapView.ppm;
  const wz = mapView.cz + (screenY - ch * 0.5) / mapView.ppm;
  mapView.ppm *= factor;
  clampMapView();
  mapView.cx = wx - (screenX - cw * 0.5) / mapView.ppm;
  mapView.cz = wz - (screenY - ch * 0.5) / mapView.ppm;
  clampMapView();
  scheduleMapRender();
}

function panMapTo(x, z, targetPpm = null) {
  mapView.cx = x;
  mapView.cz = z;
  if (targetPpm !== null) mapView.ppm = targetPpm;
  clampMapView();
  scheduleMapRender();
}

function initCityMapStructures(data) {
  cityMapData = data;
  if (!data) return;
  const grid = new Map();
  for (const pts of data.local || []) {
    if (!pts || pts.length < 2) continue;
    let x0 = Infinity, x1 = -Infinity, z0 = Infinity, z1 = -Infinity;
    for (const p of pts) {
      if (p[0] < x0) x0 = p[0];
      if (p[0] > x1) x1 = p[0];
      if (p[1] < z0) z0 = p[1];
      if (p[1] > z1) z1 = p[1];
    }
    const cx0 = Math.floor(x0 / CITY_CELL);
    const cx1 = Math.floor(x1 / CITY_CELL);
    const cz0 = Math.floor(z0 / CITY_CELL);
    const cz1 = Math.floor(z1 / CITY_CELL);
    for (let gx = cx0; gx <= cx1; gx++) {
      for (let gz = cz0; gz <= cz1; gz++) {
        const k = `${gx},${gz}`;
        let arr = grid.get(k);
        if (!arr) { arr = []; grid.set(k, arr); }
        arr.push(pts);
      }
    }
  }
  cityLocalGrid = grid;
  updateZonePillUI();
  populateMapSidebar();
  if (mapModal && mapModal.open) fitMapToCity();
}

function initRadarStructures(data) {
  if (!data) return;
  zoneRadars.set(currentZoneId, data);
  populateMapSidebar();
  scheduleMapRender();
}

function updateZonePillUI() {
  if (btnZoneDav) btnZoneDav.classList.toggle('active', currentZoneId === 0);
  if (btnZoneRvs) btnZoneRvs.classList.toggle('active', currentZoneId === 1);
}

let mangoManifest = null;
const mangoValidTiles = new Set();

async function fetchZoneAssets(zoneId) {
  if (zoneCache.has(zoneId)) return zoneCache.get(zoneId);
  if (zoneId === 1) {
    showToast('Loading full Mango & Dimna rebuild…');
    const [tr, mr, rr] = await Promise.all([
      fetch('/terrain_mango.bin?v=23'),
      fetch('/mango_tiles/manifest.json?v=23'),
      fetch('/radar_mango.json?v=23'),
    ]);
    if (!tr.ok || !mr.ok || !rr.ok) throw new Error('Mango+Dimna asset fetch failed');
    const [tb, mj, rj] = await Promise.all([tr.arrayBuffer(), mr.json(), rr.json()]);
    mangoManifest = mj;
    mangoValidTiles.clear();
    for (const [tx, tz] of mj.tiles || []) mangoValidTiles.add(`${tx},${tz}`);
    const pack = { stream: true, terr: new Uint8Array(tb), manifest: mj, radar: rj };
    zoneCache.set(1, pack);
    zoneRadars.set(1, rj);
    return pack;
  }
  showToast('Loading DAV Bistupur…');
  const [tr, fr, rr] = await Promise.all([
    fetch('/terrain.bin?v=23'),
    fetch('/focus.bin?v=23'),
    fetch('/radar_dav.json?v=23'),
  ]);
  if (!tr.ok || !fr.ok || !rr.ok) throw new Error('DAV Bistupur asset fetch failed');
  const [tb, fb, rj] = await Promise.all([tr.arrayBuffer(), fr.arrayBuffer(), rr.json()]);
  const pack = { stream: false, terr: new Uint8Array(tb), focus: new Uint8Array(fb), radar: rj };
  zoneCache.set(0, pack);
  zoneRadars.set(0, rj);
  return pack;
}

async function fetchAndIngestMangoTile(tx, tz) {
  const key = `${tx},${tz}`;
  if (!engine || currentZoneId !== 1) return;
  if (engine.has_chunk(tx, tz) || !mangoValidTiles.has(key)) return;
  let bytes = chunkCache.get(key);
  if (!bytes) {
    if (inflightChunks.has(key)) return;
    inflightChunks.add(key);
    try {
      const resp = await fetch(`/mango_tiles/t_${tx}_${tz}.bin?v=23`);
      if (!resp.ok) return;
      bytes = new Uint8Array(await resp.arrayBuffer());
      chunkCache.set(key, bytes);
    } finally {
      inflightChunks.delete(key);
    }
  }
  if (engine && currentZoneId === 1 && !engine.has_chunk(tx, tz)) {
    engine.ingest_chunk(tx, tz, bytes);
  }
}

async function switchZone(zoneId, targetX = null, targetZ = null, targetYaw = null) {
  if (!engine) return;
  const zid = zoneId === 1 ? 1 : 0;
  try {
    if (zid !== currentZoneId) {
      const pack = await fetchZoneAssets(zid);
      currentZoneId = zid;
      DISTRICT_META = ZONE_DISTRICTS_META[zid].map((d) => ({ ...d }));
      radarData = pack.radar;
      if (pack.stream) {
        engine.load_stream_zone(1, pack.terr);
      } else {
        engine.load_zone(0, pack.terr, pack.focus);
      }
      updateZonePillUI();
      populateMapSidebar();
    }
    if (mapModal && mapModal.open) mapModal.close();
    enterDriveMode();
    const sx = targetX !== null ? targetX : (zid === 1 ? 3022.66 : -2693.24);
    const sz = targetZ !== null ? targetZ : (zid === 1 ? -4326.93 : 751.58);
    const sy = targetYaw !== null ? targetYaw : (zid === 1 ? -0.262 : 3.3066);
    if (targetX !== null && targetZ !== null) {
      engine.teleport_to_xz(sx, sz, sy);
    } else {
      engine.teleport_to_district(0);
    }
    if (zid === 1 && mangoManifest) {
      const [minX, , minZ] = mangoManifest.bounds;
      const ts = mangoManifest.tileSize;
      const cx = Math.floor((sx - minX) / ts);
      const cz = Math.floor((sz - minZ) / ts);
      const jobs = [];
      for (let dz = -1; dz <= 1; dz++) {
        for (let dx = -1; dx <= 1; dx++) {
          jobs.push(fetchAndIngestMangoTile(cx + dx, cz + dz));
        }
      }
      await Promise.all(jobs);
      engine.evict_distant_chunks(2);
      engine.teleport_to_xz(sx, sz, sy);
    }
    const zname = zid === 1 ? 'Mango & Dimna · 21,305 rebuilt buildings' : 'DAV Bistupur · Contractors Area';
    showToast(`Now driving: ${zname}`);
    scheduleMapRender();
  } catch (err) {
    console.error(err);
    showToast('Could not load district assets');
  }
}

function getZoneForCoords(x, z) {
  const zones = (cityMapData && cityMapData.zones) || [];
  for (const zn of zones) {
    const [x0, x1, z0, z1] = zn.bounds;
    if (x >= x0 && x <= x1 && z >= z0 && z <= z1) return zn;
  }
  return null;
}

function showPlaceInfo(place) {
  selectedPlace = place;
  if (!mapInfoCard || !place) {
    if (mapInfoCard) mapInfoCard.hidden = true;
    return;
  }
  const [lat, lon] = worldToLatLon(place.x, place.z);
  const dist = Math.hypot(place.x - lastCarX, place.z - lastCarZ);
  const insideZone = place.zone !== undefined ? place.zone : getZoneForCoords(place.x, place.z)?.id ?? null;

  mapInfoBadge.textContent = insideZone !== null ? `PLAYABLE · ${insideZone === 1 ? 'MANGO & DIMNA' : 'DAV ZONE'}` : (place.cat || 'PLACE').toUpperCase();
  mapInfoBadge.style.color = place.accent || (insideZone === 1 ? '#fdba74' : '#67e8f9');
  mapInfoTitle.textContent = place.name;
  mapInfoDesc.textContent = place.desc || (insideZone !== null ? 'Inside a 100%-solid playable district — click Drive Here to jump straight onto this street.' : 'Reference landmark on the full Jamshedpur map. Set a GPS marker or click DAV Bistupur / Mango & Dimna to drive.');
  mapInfoMeta.textContent = `${lat.toFixed(5)}°N, ${lon.toFixed(5)}°E · ${fmtDist(dist)} from car`;

  if (insideZone !== null) {
    mapInfoDrive.hidden = false;
    mapInfoDrive.textContent = insideZone !== currentZoneId ? `Load ${insideZone === 1 ? 'Mango & Dimna' : 'DAV'} & Drive` : 'Drive Here';
  } else {
    mapInfoDrive.hidden = true;
  }
  mapInfoCard.hidden = false;
  scheduleMapRender();
}

function getPoiColor(cat) {
  return ({
    school: '#fbbf24',
    college: '#f59e0b',
    hospital: '#ef4444',
    mall: '#a855f7',
    stadium: '#10b981',
    station: '#38bdf8',
    market: '#fb923c',
    playable: '#22d3ee',
  })[cat] || '#94a3b8';
}

function populateMapSidebar() {
  const q = mapSearchQuery.trim().toLowerCase();
  const matches = (txt) => !q || String(txt || '').toLowerCase().includes(q);

  if (mapZonesEl) {
    const zones = (cityMapData && cityMapData.zones) || [];
    const list = zones.filter((z) => matches(z.name) || matches(z.subtitle) || matches(z.desc));
    mapZonesEl.innerHTML = list.map((z) => `
      <button type="button" class="map-chip" data-pick-zone="${z.id}" style="--chip-accent:${esc(z.accent)}">
        <span class="map-chip-dot"></span>
        <span><strong>${esc(z.name)}</strong>${z.id === currentZoneId ? ' · Active' : ''}<br><small style="opacity:.7">${esc(z.subtitle)}</small></span>
      </button>
    `).join('') || '<span style="font-size:.74rem;color:#64748b">No zone match</span>';
    mapZonesEl.querySelectorAll('[data-pick-zone]').forEach((btn) => {
      btn.addEventListener('click', () => {
        const z = zones.find((zz) => zz.id === Number(btn.dataset.pickZone));
        if (!z) return;
        panMapTo(z.center[0], z.center[1], 0.42);
        showPlaceInfo({
          name: z.name,
          cat: 'playable',
          zone: z.id,
          x: z.spawn[0],
          z: z.spawn[1],
          yaw: z.spawn[2],
          desc: z.desc,
          accent: z.accent,
        });
      });
    });
  }

  if (mapDistrictsEl) {
    const list = DISTRICT_META.filter((d) => matches(d.area) || matches(d.title) || matches(d.kicker));
    mapDistrictsEl.innerHTML = list.map((d) => `
      <button type="button" class="map-chip" data-map-dist="${d.id}" style="--chip-accent:${esc(d.accent)}">
        <span class="map-chip-dot"></span>
        <span><strong>${esc(d.area)}</strong> · ${esc(d.title)}</span>
      </button>
    `).join('');
    mapDistrictsEl.querySelectorAll('[data-map-dist]').forEach((btn) => {
      btn.addEventListener('click', () => driveToDistrict(Number(btn.dataset.mapDist)));
    });
  }

  if (mapAreasEl) {
    const anchors = (cityMapData && cityMapData.anchors) || [];
    const rLabels = q ? ((cityMapData && cityMapData.roadLabels) || []).filter((r) => matches(r.name)).slice(0, 8) : [];
    const aList = anchors.filter((a) => matches(a.name));
    mapAreasEl.innerHTML = [
      ...aList.map((a) => `<button type="button" class="map-chip" data-pick-area="${esc(a.name)}" data-px="${a.x}" data-pz="${a.z}"><span>${esc(a.name)}</span></button>`),
      ...rLabels.map((r) => `<button type="button" class="map-chip" data-pick-area="${esc(r.name)}" data-px="${r.x}" data-pz="${r.z}" style="--chip-accent:#64748b"><span class="map-chip-dot"></span><span>${esc(r.name)}</span></button>`),
    ].join('');
    mapAreasEl.querySelectorAll('[data-pick-area]').forEach((btn) => {
      btn.addEventListener('click', () => {
        const px = Number(btn.dataset.px);
        const pz = Number(btn.dataset.pz);
        panMapTo(px, pz, Math.max(mapView.ppm, 0.35));
        showPlaceInfo({ name: btn.dataset.pickArea, cat: 'area', x: px, z: pz });
      });
    });
  }

  if (mapPoisEl) {
    const pois = ((cityMapData && cityMapData.pois) || []).filter((p) => {
      if (!matches(p.name) && !matches(p.cat)) return false;
      if (mapFilter === 'all' || mapFilter === 'park') return true;
      if (mapFilter === 'playable') return p.zone !== undefined;
      return p.cat === mapFilter;
    });
    mapPoisEl.innerHTML = pois.slice(0, q ? 40 : 24).map((p, i) => `
      <button type="button" class="map-chip" data-pick-poi="${i}" style="--chip-accent:${getPoiColor(p.cat)}">
        <span class="map-chip-dot"></span>
        <span>${esc(p.name)}</span>
      </button>
    `).join('');
    mapPoisEl.querySelectorAll('[data-pick-poi]').forEach((btn) => {
      btn.addEventListener('click', () => {
        const p = pois[Number(btn.dataset.pickPoi)];
        if (!p) return;
        panMapTo(p.x, p.z, Math.max(mapView.ppm, 0.55));
        showPlaceInfo({ ...p, accent: getPoiColor(p.cat) });
      });
    });
  }
}

function pumpChunkStream(carX, carZ, maxLoad = 4) {
  if (!engine || currentZoneId !== 1 || !mangoManifest) return;
  const [minX, , minZ] = mangoManifest.bounds;
  const ts = mangoManifest.tileSize;
  const cx = Math.floor((carX - minX) / ts);
  const cz = Math.floor((carZ - minZ) / ts);
  const candidates = [];
  for (let dz = -1; dz <= 1; dz++) {
    for (let dx = -1; dx <= 1; dx++) {
      const tx = cx + dx;
      const tz = cz + dz;
      const k = `${tx},${tz}`;
      if (!mangoValidTiles.has(k) || engine.has_chunk(tx, tz) || inflightChunks.has(k)) continue;
      candidates.push([dx * dx + dz * dz, tx, tz]);
    }
  }
  candidates.sort((a, b) => a[0] - b[0]);
  for (let i = 0; i < Math.min(maxLoad, candidates.length); i++) {
    fetchAndIngestMangoTile(candidates[i][1], candidates[i][2]);
  }
  engine.evict_distant_chunks(2);
}

function updateScaleBar() {
  if (!mapScaleLine || !mapScaleLabel || !fullMap) return;
  const dpr = fullMap.width / Math.max(1, fullMap.getBoundingClientRect().width);
  const targetPxCss = 84;
  const targetMeters = targetPxCss * dpr / Math.max(1e-4, mapView.ppm);
  const steps = [25, 50, 100, 200, 250, 500, 1000, 2000, 5000];
  let chosen = steps[steps.length - 1];
  for (const s of steps) {
    if (s >= targetMeters * 0.65) { chosen = s; break; }
  }
  const barCss = Math.round((chosen * mapView.ppm) / dpr);
  mapScaleLine.style.width = `${Math.max(28, Math.min(130, barCss))}px`;
  mapScaleLabel.textContent = chosen >= 1000 ? `${chosen / 1000} km` : `${chosen} m`;
}

function renderFullMap() {
  if (!fmCtx || !fullMap) return;
  sizeFullMapCanvas();
  const cw = fullMap.width;
  const ch = fullMap.height;
  const ctx = fmCtx;
  const { cx, cz, ppm } = mapView;
  const sx = (x) => cw * 0.5 + (x - cx) * ppm;
  const sy = (z) => ch * 0.5 + (z - cz) * ppm;
  const viewMinX = cx - cw * 0.55 / ppm;
  const viewMaxX = cx + cw * 0.55 / ppm;
  const viewMinZ = cz - ch * 0.55 / ppm;
  const viewMaxZ = cz + ch * 0.55 / ppm;
  const relZoom = ppm / Math.max(1e-4, mapView.minPpm);

  // Dark Google Maps-inspired obsidian slate canvas
  ctx.fillStyle = '#0c1622';
  ctx.fillRect(0, 0, cw, ch);

  if (!cityMapData) {
    ctx.fillStyle = '#94a3b8';
    ctx.font = '500 15px system-ui, sans-serif';
    ctx.textAlign = 'center';
    ctx.fillText('Loading interactive Jamshedpur map…', cw / 2, ch / 2);
    return;
  }

  // Adaptive metric coordinate grid
  const gridStep = relZoom > 8 ? 250 : relZoom > 3 ? 500 : 1000;
  ctx.strokeStyle = 'rgba(148,163,184,0.05)';
  ctx.lineWidth = 1;
  ctx.beginPath();
  for (let gx = Math.floor(viewMinX / gridStep) * gridStep; gx <= viewMaxX; gx += gridStep) {
    const px = sx(gx);
    ctx.moveTo(px, 0); ctx.lineTo(px, ch);
  }
  for (let gz = Math.floor(viewMinZ / gridStep) * gridStep; gz <= viewMaxZ; gz += gridStep) {
    const py = sy(gz);
    ctx.moveTo(0, py); ctx.lineTo(cw, py);
  }
  ctx.stroke();

  // Parks & lush green belts
  ctx.fillStyle = '#173828';
  for (const poly of cityMapData.parks || []) {
    if (poly.length < 3) continue;
    ctx.beginPath();
    ctx.moveTo(sx(poly[0][0]), sy(poly[0][1]));
    for (let i = 1; i < poly.length; i++) ctx.lineTo(sx(poly[i][0]), sy(poly[i][1]));
    ctx.closePath();
    ctx.fill();
  }

  // Lakes & reservoirs (Dimna Lake!)
  ctx.fillStyle = '#165273';
  for (const w of cityMapData.waters || []) {
    if (w[0] !== 1) continue;
    const pts = w[2];
    if (!pts || pts.length < 3) continue;
    ctx.beginPath();
    ctx.moveTo(sx(pts[0][0]), sy(pts[0][1]));
    for (let i = 1; i < pts.length; i++) ctx.lineTo(sx(pts[i][0]), sy(pts[i][1]));
    ctx.closePath();
    ctx.fill();
  }

  // Rivers (Subarnarekha & Kharkai)
  ctx.lineCap = 'round';
  ctx.lineJoin = 'round';
  ctx.strokeStyle = '#1b648a';
  for (const w of cityMapData.waters || []) {
    if (w[0] !== 0) continue;
    const pts = w[2];
    if (!pts || pts.length < 2) continue;
    ctx.lineWidth = Math.max(1.5, w[1] * 2.1 * ppm);
    ctx.beginPath();
    ctx.moveTo(sx(pts[0][0]), sy(pts[0][1]));
    for (let i = 1; i < pts.length; i++) ctx.lineTo(sx(pts[i][0]), sy(pts[i][1]));
    ctx.stroke();
  }

  // Playable 1.1km zone highlights (DAV Bistupur & RVS Academy)
  for (const zn of cityMapData.zones || []) {
    const [x0, x1, z0, z1] = zn.bounds;
    const rx = sx(x0), ry = sy(z0), rw = (x1 - x0) * ppm, rh = (z1 - z0) * ppm;
    ctx.fillStyle = zn.id === 1 ? 'rgba(249,115,22,0.09)' : 'rgba(34,211,238,0.09)';
    ctx.fillRect(rx, ry, rw, rh);
    ctx.save();
    ctx.setLineDash([7, 5]);
    ctx.strokeStyle = zn.accent;
    ctx.lineWidth = zn.id === currentZoneId ? 2.6 : 1.6;
    ctx.strokeRect(rx, ry, rw, rh);
    ctx.restore();
  }

  // Local residential streets (visible once zoomed in past 2.2x!)
  if (cityLocalGrid && relZoom > 2.2) {
    const gx0 = Math.floor(viewMinX / CITY_CELL);
    const gx1 = Math.floor(viewMaxX / CITY_CELL);
    const gz0 = Math.floor(viewMinZ / CITY_CELL);
    const gz1 = Math.floor(viewMaxZ / CITY_CELL);
    ctx.strokeStyle = relZoom > 6 ? 'rgba(148,163,184,0.34)' : 'rgba(100,116,139,0.22)';
    ctx.lineWidth = Math.max(0.7, Math.min(4.0, 4.2 * ppm));
    ctx.beginPath();
    for (let gx = gx0; gx <= gx1; gx++) {
      for (let gz = gz0; gz <= gz1; gz++) {
        const list = cityLocalGrid.get(`${gx},${gz}`);
        if (!list) continue;
        for (const pts of list) {
          ctx.moveTo(sx(pts[0][0]), sy(pts[0][1]));
          for (let j = 1; j < pts.length; j++) ctx.lineTo(sx(pts[j][0]), sy(pts[j][1]));
        }
      }
    }
    ctx.stroke();
  }

  // Exact building footprints inside playable zones at street zoom!
  if (relZoom > 4.2) {
    for (const zr of zoneRadars.values()) {
      const [bx0, bx1, bz0, bz1] = zr.bounds || [];
      if (bx1 < viewMinX || bx0 > viewMaxX || bz1 < viewMinZ || bz0 > viewMaxZ) continue;
      ctx.fillStyle = 'rgba(203,213,225,0.22)';
      for (const b of zr.buildings || []) {
        if (b[0] < viewMinX - 40 || b[0] > viewMaxX + 40 || b[1] < viewMinZ - 40 || b[1] > viewMaxZ + 40) continue;
        ctx.fillRect(sx(b[0] - b[2] * 0.5), sy(b[1] - b[3] * 0.5), Math.max(1.2, b[2] * ppm), Math.max(1.2, b[3] * ppm));
      }
    }
  }

  // Arterial Jamshedpur highways & main roads
  const clsStyle = [
    ['#d6dde6', 2.8, 12], // trunk / NH
    ['#94a3b8', 2.1, 9.5], // primary
    ['#6c7f96', 1.4, 7.5], // secondary
    ['#4f637a', 1.0, 6.0], // tertiary
  ];
  for (let c = 3; c >= 0; c--) {
    const [col, baseW, roadM] = clsStyle[c];
    ctx.strokeStyle = col;
    ctx.lineWidth = Math.max(baseW, roadM * ppm);
    ctx.beginPath();
    for (const r of cityMapData.roads || []) {
      if (r[0] !== c) continue;
      const pts = r[2];
      if (!pts || pts.length < 2) continue;
      ctx.moveTo(sx(pts[0][0]), sy(pts[0][1]));
      for (let i = 1; i < pts.length; i++) ctx.lineTo(sx(pts[i][0]), sy(pts[i][1]));
    }
    ctx.stroke();
  }

  // Bridge accents (Mango Bridge, Adityapur Toll Bridge)
  ctx.strokeStyle = 'rgba(249,115,22,0.72)';
  ctx.lineWidth = Math.max(2.6, 11 * ppm);
  ctx.beginPath();
  for (const r of cityMapData.roads || []) {
    if ((r[1] & 1) === 0) continue;
    const pts = r[2];
    if (!pts || pts.length < 2) continue;
    ctx.moveTo(sx(pts[0][0]), sy(pts[0][1]));
    for (let i = 1; i < pts.length; i++) ctx.lineTo(sx(pts[i][0]), sy(pts[i][1]));
  }
  ctx.stroke();

  // Dimna Dam wall
  ctx.fillStyle = '#d4cbb8';
  for (const dm of cityMapData.dams || []) {
    if (dm.length < 3) continue;
    ctx.beginPath();
    ctx.moveTo(sx(dm[0][0]), sy(dm[0][1]));
    for (let i = 1; i < dm.length; i++) ctx.lineTo(sx(dm[i][0]), sy(dm[i][1]));
    ctx.closePath();
    ctx.fill();
  }

  // Screen-space bounding-box collision table so labels never pile on top of each other
  const placedLabels = [];
  const tryReserveLabel = (cx, cy, w, h, padX = 5, padY = 3) => {
    const x0 = cx - w * 0.5 - padX;
    const x1 = cx + w * 0.5 + padX;
    const y0 = cy - h * 0.5 - padY;
    const y1 = cy + h * 0.5 + padY;
    for (const r of placedLabels) {
      if (x0 < r[2] && x1 > r[0] && y0 < r[3] && y1 > r[1]) return false;
    }
    placedLabels.push([x0, y0, x1, y1]);
    return true;
  };
  const qLower = mapSearchQuery.trim().toLowerCase();

  // Always draw POI marker dots first (underneath text labels)
  const visiblePois = [];
  for (const p of cityMapData.pois || []) {
    if (p.x < viewMinX - 30 || p.x > viewMaxX + 30 || p.z < viewMinZ - 30 || p.z > viewMaxZ + 30) continue;
    if (mapFilter !== 'all' && mapFilter !== 'park') {
      if (mapFilter === 'playable' && p.zone === undefined) continue;
      if (mapFilter !== 'playable' && p.cat !== mapFilter) continue;
    }
    const px = sx(p.x), py = sy(p.z);
    const isHero = p.zone !== undefined;
    const rad = isHero ? 6.5 : relZoom > 3.5 ? 4.5 : 3.2;
    ctx.fillStyle = getPoiColor(p.cat);
    ctx.beginPath();
    ctx.arc(px, py, rad, 0, Math.PI * 2);
    ctx.fill();
    ctx.strokeStyle = '#071019';
    ctx.lineWidth = 1.6;
    ctx.stroke();
    visiblePois.push(p);
  }

  // Priority 1: Highlighted playable zone pill badges (always shown, clamped inside canvas)
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  for (const zn of cityMapData.zones || []) {
    const rawPx = sx(zn.center[0]);
    const rawPy = sy(zn.bounds[2]);
    const label = zn.id === currentZoneId ? `★ ${zn.name} (ACTIVE)` : `★ ${zn.name} (PLAYABLE)`;
    ctx.font = '700 11px "Space Grotesk", system-ui, sans-serif';
    const tw = ctx.measureText(label).width + 14;
    const th = 20;
    const bx = relZoom <= 2.2
      ? Math.max(tw * 0.5 + 8, Math.min(cw - tw * 0.5 - 8, rawPx))
      : rawPx;
    const by = relZoom <= 2.2
      ? Math.max(th * 0.5 + 8, Math.min(ch - th * 0.5 - 8, rawPy - 14))
      : rawPy - 14;
    if (bx + tw * 0.5 < 0 || bx - tw * 0.5 > cw || by + th * 0.5 < 0 || by - th * 0.5 > ch) continue;
    ctx.fillStyle = zn.id === 1 ? 'rgba(249,115,22,0.94)' : 'rgba(34,211,238,0.94)';
    ctx.beginPath();
    ctx.roundRect(bx - tw * 0.5, by - th * 0.5, tw, th, 6);
    ctx.fill();
    ctx.fillStyle = '#061018';
    ctx.fillText(label, bx, by);
    tryReserveLabel(bx, by, tw, th, 6, 4);
  }

  // Priority 2: Neighborhood area labels (skip duplicate DAV/RVS sub-anchors at low zoom)
  const REDUNDANT_ZONE_ANCHORS = new Set(['DAV Bistupur', 'DAV Heritage', 'RVS Academy', 'RVS Courtyard']);
  if (mapFilter === 'all' || mapFilter === 'park' || mapFilter === 'playable') {
    ctx.font = '700 11.5px "Space Grotesk", system-ui, sans-serif';
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    for (const a of cityMapData.anchors || []) {
      if (a.x < viewMinX || a.x > viewMaxX || a.z < viewMinZ || a.z > viewMaxZ) continue;
      if (mapFilter === 'playable' && !a.name.includes('DAV') && !a.name.includes('RVS')) continue;
      if (relZoom < 3.5 && REDUNDANT_ZONE_ANCHORS.has(a.name)) continue;
      const px = sx(a.x);
      const py = sy(a.z) - 10;
      const tw = ctx.measureText(a.name).width;
      if (!tryReserveLabel(px, py, tw, 13, 6, 4)) continue;
      ctx.lineWidth = 3.5;
      ctx.strokeStyle = 'rgba(6,12,20,0.90)';
      ctx.strokeText(a.name, px, py);
      ctx.fillStyle = 'rgba(241,245,249,0.94)';
      ctx.fillText(a.name, px, py);
    }
  }

  // Priority 3: POI labels (hero POIs first, then matching search / zoomed-in POIs)
  visiblePois.sort((a, b) => (b.zone !== undefined ? 1 : 0) - (a.zone !== undefined ? 1 : 0));
  for (const p of visiblePois) {
    const isHero = p.zone !== undefined;
    const isMatch = qLower && p.name.toLowerCase().includes(qLower);
    if (!isMatch && !(isHero && relZoom >= 3.2) && !(relZoom > 4.2)) continue;
    const px = sx(p.x);
    const py = sy(p.z) - (isHero ? 15 : 11);
    ctx.font = isHero ? '700 12px "Space Grotesk", system-ui, sans-serif' : '500 10.5px system-ui, sans-serif';
    const tw = ctx.measureText(p.name).width;
    if (!tryReserveLabel(px, py, tw, isHero ? 14 : 12, 5, 3)) continue;
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.lineWidth = 3.2;
    ctx.strokeStyle = 'rgba(6,12,20,0.92)';
    ctx.strokeText(p.name, px, py);
    ctx.fillStyle = isHero ? '#f8fafc' : '#e2e8f0';
    ctx.fillText(p.name, px, py);
  }

  // Priority 4: Road name labels at medium/high zoom
  if (relZoom > 2.8) {
    ctx.font = '600 10.5px "Space Grotesk", system-ui, sans-serif';
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    for (const rl of cityMapData.roadLabels || []) {
      if (rl.x < viewMinX || rl.x > viewMaxX || rl.z < viewMinZ || rl.z > viewMaxZ) continue;
      if (!rl.major && relZoom < 5.5) continue;
      const px = sx(rl.x), py = sy(rl.z);
      const tw = ctx.measureText(rl.name).width;
      if (!tryReserveLabel(px, py, tw, 12, 5, 3)) continue;
      ctx.lineWidth = 3;
      ctx.strokeStyle = 'rgba(7,14,22,0.92)';
      ctx.strokeText(rl.name, px, py);
      ctx.fillStyle = '#94a3b8';
      ctx.fillText(rl.name, px, py);
    }
  }

  // GPS route dashed line + target beacon
  if (lastGps) {
    ctx.save();
    ctx.setLineDash([7, 6]);
    ctx.strokeStyle = 'rgba(34,211,238,0.90)';
    ctx.lineWidth = 2.4;
    ctx.beginPath();
    ctx.moveTo(sx(lastCarX), sy(lastCarZ));
    ctx.lineTo(sx(lastGps.x), sy(lastGps.z));
    ctx.stroke();
    ctx.restore();

    ctx.strokeStyle = '#22d3ee';
    ctx.lineWidth = 2.5;
    ctx.beginPath();
    ctx.arc(sx(lastGps.x), sy(lastGps.z), 10, 0, Math.PI * 2);
    ctx.stroke();
    ctx.fillStyle = 'rgba(34,211,238,0.22)';
    ctx.fill();
  }

  // Selected place target ring
  if (selectedPlace) {
    ctx.strokeStyle = '#f8fafc';
    ctx.lineWidth = 2.5;
    ctx.beginPath();
    ctx.arc(sx(selectedPlace.x), sy(selectedPlace.z), 11, 0, Math.PI * 2);
    ctx.stroke();
  }

  // Player live car arrow
  ctx.save();
  ctx.translate(sx(lastCarX), sy(lastCarZ));
  ctx.rotate(-lastCarYaw);
  ctx.fillStyle = '#ffffff';
  ctx.strokeStyle = '#071019';
  ctx.lineWidth = 2.2;
  ctx.beginPath();
  ctx.moveTo(0, -11);
  ctx.lineTo(8, 8);
  ctx.lineTo(0, 4);
  ctx.lineTo(-8, 8);
  ctx.closePath();
  ctx.fill();
  ctx.stroke();
  ctx.restore();

  updateScaleBar();
}

function openMapModal() {
  if (!mapModal) return;
  if (!mapModal.open) mapModal.showModal();
  sizeFullMapCanvas();
  if (mapView.ppm <= mapView.minPpm * 1.05 || !Number.isFinite(mapView.ppm)) {
    fitMapToCity();
  }
  updateZonePillUI();
  populateMapSidebar();
  scheduleMapRender();
}

const minimapOpenBtn = document.getElementById('minimap-open');
if (minimapOpenBtn) minimapOpenBtn.addEventListener('click', () => openMapModal());
if (mapClose) mapClose.addEventListener('click', () => mapModal.close());
if (mapModal) mapModal.addEventListener('click', (e) => { if (e.target === mapModal) mapModal.close(); });
if (btnZoneDav) btnZoneDav.addEventListener('click', () => switchZone(0));
if (btnZoneRvs) btnZoneRvs.addEventListener('click', () => switchZone(1));
if (mapInfoClose) mapInfoClose.addEventListener('click', () => showPlaceInfo(null));

if (mapInfoDrive) {
  mapInfoDrive.addEventListener('click', () => {
    if (!selectedPlace) return;
    const z = selectedPlace.zone !== undefined ? selectedPlace.zone : getZoneForCoords(selectedPlace.x, selectedPlace.z)?.id;
    if (z === undefined || z === null) return;
    switchZone(z, selectedPlace.x, selectedPlace.z, selectedPlace.yaw);
  });
}
if (mapInfoGps) {
  mapInfoGps.addEventListener('click', () => {
    if (!selectedPlace) return;
    lastGps = { x: selectedPlace.x, z: selectedPlace.z };
    if (engine) engine.set_gps_target(selectedPlace.x, selectedPlace.z);
    scheduleMapRender();
    showToast(`GPS set · ${selectedPlace.name} (${fmtDist(Math.hypot(selectedPlace.x - lastCarX, selectedPlace.z - lastCarZ))})`);
  });
}
if (mapInfoZoom) {
  mapInfoZoom.addEventListener('click', () => {
    if (!selectedPlace) return;
    panMapTo(selectedPlace.x, selectedPlace.z, Math.max(mapView.ppm * 2.2, 0.9));
  });
}

if (mapSearchEl) {
  mapSearchEl.addEventListener('input', () => {
    mapSearchQuery = mapSearchEl.value || '';
    populateMapSidebar();
    scheduleMapRender();
  });
}

document.querySelectorAll('[data-map-filter]').forEach((btn) => {
  btn.addEventListener('click', () => {
    mapFilter = btn.dataset.mapFilter || 'all';
    document.querySelectorAll('[data-map-filter]').forEach((b) => b.classList.toggle('active', b === btn));
    populateMapSidebar();
    scheduleMapRender();
  });
});

document.getElementById('map-zoom-in')?.addEventListener('click', () => {
  if (!fullMap) return;
  zoomMapAround(fullMap.width * 0.5, fullMap.height * 0.5, 1.55);
});
document.getElementById('map-zoom-out')?.addEventListener('click', () => {
  if (!fullMap) return;
  zoomMapAround(fullMap.width * 0.5, fullMap.height * 0.5, 1 / 1.55);
});
document.getElementById('map-locate')?.addEventListener('click', () => {
  panMapTo(lastCarX, lastCarZ, Math.max(mapView.ppm, 0.72));
});
document.getElementById('map-fit')?.addEventListener('click', () => fitMapToCity());

if (fullMap) {
  const toCanvasXY = (clientX, clientY) => {
    const rect = fullMap.getBoundingClientRect();
    return [
      ((clientX - rect.left) / Math.max(1, rect.width)) * fullMap.width,
      ((clientY - rect.top) / Math.max(1, rect.height)) * fullMap.height,
    ];
  };

  fullMap.addEventListener('wheel', (e) => {
    e.preventDefault();
    const [mx, my] = toCanvasXY(e.clientX, e.clientY);
    const factor = e.deltaY < 0 ? 1.24 : 1 / 1.24;
    zoomMapAround(mx, my, factor);
  }, { passive: false });

  fullMap.addEventListener('mousedown', (e) => {
    if (e.button !== 0) return;
    mapDrag = { x: e.clientX, y: e.clientY, cx: mapView.cx, cz: mapView.cz, moved: 0 };
    fullMap.classList.add('dragging');
  });

  window.addEventListener('mousemove', (e) => {
    if (!mapDrag || !fullMap) return;
    const dxCss = e.clientX - mapDrag.x;
    const dyCss = e.clientY - mapDrag.y;
    mapDrag.moved = Math.max(mapDrag.moved, Math.hypot(dxCss, dyCss));
    const scaleCss = fullMap.width / Math.max(1, fullMap.getBoundingClientRect().width);
    mapView.cx = mapDrag.cx - (dxCss * scaleCss) / mapView.ppm;
    mapView.cz = mapDrag.cz - (dyCss * scaleCss) / mapView.ppm;
    clampMapView();
    scheduleMapRender();
  });

  window.addEventListener('mouseup', (e) => {
    if (!mapDrag || !fullMap) return;
    const wasClick = mapDrag.moved < 5;
    mapDrag = null;
    fullMap.classList.remove('dragging');
    if (wasClick) handleMapTap(e.clientX, e.clientY);
  });

  fullMap.addEventListener('dblclick', (e) => {
    const [mx, my] = toCanvasXY(e.clientX, e.clientY);
    zoomMapAround(mx, my, 1.85);
  });

  // Mobile touch drag + two-finger pinch zoom!
  fullMap.addEventListener('touchstart', (e) => {
    if (e.touches.length === 1) {
      const t = e.touches[0];
      mapDrag = { x: t.clientX, y: t.clientY, cx: mapView.cx, cz: mapView.cz, moved: 0 };
      mapPinch = null;
    } else if (e.touches.length === 2) {
      const [a, b] = [e.touches[0], e.touches[1]];
      mapPinch = {
        dist: Math.hypot(a.clientX - b.clientX, a.clientY - b.clientY),
        ppm: mapView.ppm,
        midX: (a.clientX + b.clientX) * 0.5,
        midY: (a.clientY + b.clientY) * 0.5,
      };
      mapDrag = null;
    }
  }, { passive: true });

  fullMap.addEventListener('touchmove', (e) => {
    if (e.touches.length === 1 && mapDrag) {
      e.preventDefault();
      const t = e.touches[0];
      const dxCss = t.clientX - mapDrag.x;
      const dyCss = t.clientY - mapDrag.y;
      mapDrag.moved = Math.max(mapDrag.moved, Math.hypot(dxCss, dyCss));
      const scaleCss = fullMap.width / Math.max(1, fullMap.getBoundingClientRect().width);
      mapView.cx = mapDrag.cx - (dxCss * scaleCss) / mapView.ppm;
      mapView.cz = mapDrag.cz - (dyCss * scaleCss) / mapView.ppm;
      clampMapView();
      scheduleMapRender();
    } else if (e.touches.length === 2 && mapPinch) {
      e.preventDefault();
      const [a, b] = [e.touches[0], e.touches[1]];
      const d = Math.max(10, Math.hypot(a.clientX - b.clientX, a.clientY - b.clientY));
      const [mx, my] = toCanvasXY((a.clientX + b.clientX) * 0.5, (a.clientY + b.clientY) * 0.5);
      const nextPpm = Math.max(mapView.minPpm, Math.min(mapView.maxPpm, mapPinch.ppm * (d / mapPinch.dist)));
      zoomMapAround(mx, my, nextPpm / mapView.ppm);
    }
  }, { passive: false });

  fullMap.addEventListener('touchend', (e) => {
    if (mapDrag && mapDrag.moved < 8 && e.changedTouches.length === 1) {
      handleMapTap(e.changedTouches[0].clientX, e.changedTouches[0].clientY);
    }
    if (e.touches.length === 0) { mapDrag = null; mapPinch = null; }
  });

  function handleMapTap(clientX, clientY) {
    if (!cityMapData) return;
    const [mx, my] = toCanvasXY(clientX, clientY);
    const wx = mapView.cx + (mx - fullMap.width * 0.5) / mapView.ppm;
    const wz = mapView.cz + (my - fullMap.height * 0.5) / mapView.ppm;

    // 1. Check POIs within 18px tap radius
    let bestPoi = null, bestPx = 18;
    for (const p of cityMapData.pois || []) {
      const px = fullMap.width * 0.5 + (p.x - mapView.cx) * mapView.ppm;
      const py = fullMap.height * 0.5 + (p.z - mapView.cz) * mapView.ppm;
      const d = Math.hypot(px - mx, py - my);
      if (d < bestPx) { bestPx = d; bestPoi = p; }
    }
    if (bestPoi) {
      showPlaceInfo({ ...bestPoi, accent: getPoiColor(bestPoi.cat) });
      return;
    }

    // 2. Check Playable Zones (DAV Bistupur & RVS Academy!)
    const zn = getZoneForCoords(wx, wz);
    if (zn) {
      showPlaceInfo({
        name: zn.name,
        cat: 'playable',
        zone: zn.id,
        x: wx,
        z: wz,
        yaw: zn.spawn[2],
        desc: zn.desc,
        accent: zn.accent,
      });
      return;
    }

    // 3. Otherwise show clicked Jamshedpur location info + GPS option
    showPlaceInfo({
      name: nearestCityLabel(wx, wz),
      cat: 'pin',
      x: wx,
      z: wz,
      desc: 'Dropped map pin in Jamshedpur. Set GPS or click DAV Bistupur / RVS Academy to drive.',
      accent: '#38bdf8',
    });
  }
}

function nearestCityLabel(wx, wz) {
  let bestName = 'Jamshedpur', bestD = Infinity;
  for (const a of (cityMapData && cityMapData.anchors) || []) {
    const d = Math.hypot(a.x - wx, a.z - wz);
    if (d < bestD) { bestD = d; bestName = a.name; }
  }
  return bestName;
}

function renderMinimap(carX, carZ, carYaw, activeId, dyn, gps) {
  const w = minimap.width;
  const h = minimap.height;
  const cx = w * 0.5;
  const cy = h * 0.5;
  const halfView = 220; // ±220m crisp neighborhood radar
  const scale = cx / halfView;

  mmCtx.clearRect(0, 0, w, h);
  mmCtx.fillStyle = '#09131e';
  mmCtx.fillRect(0, 0, w, h);

  if (radarData) {
    const sx = (x) => cx + (x - carX) * scale;
    const sy = (z) => cy + (z - carZ) * scale;

    // Grass / parks / forest turf
    mmCtx.fillStyle = '#183d25';
    for (const poly of radarData.grass || radarData.parks || []) {
      if (!poly || poly.length < 3) continue;
      mmCtx.beginPath();
      mmCtx.moveTo(sx(poly[0][0]), sy(poly[0][1]));
      for (let i = 1; i < poly.length; i++) mmCtx.lineTo(sx(poly[i][0]), sy(poly[i][1]));
      mmCtx.closePath();
      mmCtx.fill();
    }

    // Water
    mmCtx.fillStyle = '#14628c';
    for (const poly of radarData.water || []) {
      if (!poly || poly.length < 3) continue;
      mmCtx.beginPath();
      mmCtx.moveTo(sx(poly[0][0]), sy(poly[0][1]));
      for (let i = 1; i < poly.length; i++) mmCtx.lineTo(sx(poly[i][0]), sy(poly[i][1]));
      mmCtx.closePath();
      mmCtx.fill();
    }

    // Exact road-cleared building footprints
    mmCtx.fillStyle = 'rgba(203,213,225,0.20)';
    for (const b of radarData.buildings || []) {
      const bx = b[0];
      const bz = b[1];
      if (Math.abs(bx - carX) > halfView + 40 || Math.abs(bz - carZ) > halfView + 40) continue;
      mmCtx.fillRect(sx(bx - b[2] * 0.5), sy(bz - b[3] * 0.5), Math.max(1.5, b[2] * scale), Math.max(1.5, b[3] * scale));
    }

    // Exact OSM streets & roads (`[cls, pts]`)
    mmCtx.lineCap = 'round';
    mmCtx.lineJoin = 'round';
    const clsColors = ['#cbd5e1', '#94a3b8', '#75879d', '#546880', '#3d4f66'];
    const clsW = [12, 10.5, 8.6, 7.0, 5.0];
    for (let c = 4; c >= 0; c--) {
      mmCtx.strokeStyle = clsColors[c];
      mmCtx.lineWidth = Math.max(1.6, clsW[c] * scale);
      mmCtx.beginPath();
      for (const r of radarData.roads || []) {
        if (r[0] !== c) continue;
        const pts = r[1];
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
  return 'Bistupur';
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
    bootFill.style.width = '24%';
    bootLabel.textContent = 'Loading WebAssembly & Bistupur terrain';
    const [, terrRes, focusRes, radarRes, cityRes] = await Promise.all([
      init({ module_or_path: '/pkg/portfolio_wasm_bg.wasm?v=23' }),
      fetch('/terrain.bin?v=23'),
      fetch('/focus.bin?v=23'),
      fetch('/radar_dav.json?v=23'),
      fetch('/city_map.json?v=23'),
    ]);
    if (!terrRes.ok) throw new Error(`terrain.bin HTTP ${terrRes.status}`);
    if (!focusRes.ok) throw new Error(`focus.bin HTTP ${focusRes.status}`);
    if (!radarRes.ok) throw new Error(`radar_dav.json HTTP ${radarRes.status}`);
    if (!cityRes.ok) throw new Error(`city_map.json HTTP ${cityRes.status}`);

    bootFill.style.width = '58%';
    bootLabel.textContent = 'Decoding road-cleared buildings, roads & city map';
    const [terrBuf, focusBuf, parsedRadar, parsedCity] = await Promise.all([
      terrRes.arrayBuffer(),
      focusRes.arrayBuffer(),
      radarRes.json(),
      cityRes.json(),
    ]);
    const terrU8 = new Uint8Array(terrBuf);
    const focusU8 = new Uint8Array(focusBuf);
    zoneCache.set(0, { stream: false, terr: terrU8, focus: focusU8, radar: parsedRadar });
    radarData = parsedRadar;
    initRadarStructures(radarData);
    initCityMapStructures(parsedCity);

    // Silently prefetch Mango+Dimna building footprints so zoomed map shows both zones instantly
    fetch('/radar_mango.json?v=23')
      .then((r) => (r.ok ? r.json() : null))
      .then((rj) => {
        if (rj && !zoneRadars.has(1)) {
          zoneRadars.set(1, rj);
          scheduleMapRender();
        }
      })
      .catch(() => {});

    bootFill.style.width = '82%';
    bootLabel.textContent = 'Building DAV Bistupur & Contractors Area';
    engine = new GameEngine('gl-canvas');
    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    engine.set_reduced_motion(reduced);
    currentQuality = 2;
    engine.set_quality(currentQuality);
    engine.load_terrain_data(terrU8);
    const focusTris = engine.load_focus_data(focusU8);
    console.info(`RITESH.CITY focus ready (${focusTris.toLocaleString()} district tris, ${engine.collider_count()} solid colliders)`);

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
