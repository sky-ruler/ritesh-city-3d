import init, { GameEngine } from '/pkg/portfolio_wasm.js';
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
    title: PROJECTS[0].title,
    kicker: PROJECTS[0].category,
    accent: PROJECTS[0].accent,
    px: 0,
    pz: -28,
    kind: 'project',
    slug: PROJECTS[0].slug,
  },
  {
    id: 1,
    label: PROJECTS[1].zoneTitle,
    title: PROJECTS[1].title,
    kicker: PROJECTS[1].category,
    accent: PROJECTS[1].accent,
    px: 28,
    pz: 0,
    kind: 'project',
    slug: PROJECTS[1].slug,
  },
  {
    id: 2,
    label: PROJECTS[2].zoneTitle,
    title: PROJECTS[2].title,
    kicker: PROJECTS[2].category,
    accent: PROJECTS[2].accent,
    px: 0,
    pz: 28,
    kind: 'project',
    slug: PROJECTS[2].slug,
  },
  {
    id: 3,
    label: PROJECTS[3].zoneTitle,
    title: PROJECTS[3].title,
    kicker: PROJECTS[3].category,
    accent: PROJECTS[3].accent,
    px: -28,
    pz: 0,
    kind: 'project',
    slug: PROJECTS[3].slug,
  },
  {
    id: 4,
    label: 'About Ritesh',
    title: 'About & Stack',
    kicker: 'Night Garage',
    accent: '#ec8f52',
    px: -20.5,
    pz: -20.5,
    kind: 'about',
  },
  {
    id: 5,
    label: 'Contact Beacon',
    title: 'Contact & Links',
    kicker: 'Harbor Tower',
    accent: '#38bdf8',
    px: 20.5,
    pz: -20.5,
    kind: 'contact',
  },
];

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
const btnFullscreen = document.getElementById('btn-fullscreen');
const fsLabel = document.getElementById('fs-label');
const btnTitleFs = document.getElementById('btn-title-fs');
const titleFsLabel = document.getElementById('title-fs-label');
const minimap = document.getElementById('minimap');
const mmCtx = minimap.getContext('2d');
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
  if (document.activeElement instanceof HTMLElement) {
    document.activeElement.blur();
  }
  enterDriveMode();
  if (engine) engine.teleport_to_district(id);
  const d = DISTRICT_META[id];
  if (d) showToast(`Arriving at ${d.title}`);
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
  if (!started) enterDriveMode();
  if (engine) engine.reset_car();
  showToast('Back at Central Plaza');
});

document.getElementById('btn-drive').addEventListener('click', () => enterDriveMode(true));
document.getElementById('btn-browse').addEventListener('click', () => openDrawer('work'));
if (btnTitleFs) btnTitleFs.addEventListener('click', toggleFullscreen);
document.getElementById('fallback-browse').addEventListener('click', () => openDrawer('work'));
btnEnterPad.addEventListener('click', () => {
  haptic(12);
  if (activeDistrictId >= 0) openDistrict(activeDistrictId);
});

document.querySelectorAll('.hud-nav [data-action]').forEach((btn) => {
  btn.addEventListener('click', () => {
    const a = btn.dataset.action;
    if (a === 'drive') {
      if (drawer.open) drawer.close();
      enterDriveMode();
    } else if (a === 'work' || a === 'about' || a === 'contact') {
      openDrawer(a);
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
      showToast('Car & props reset');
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

  if (DRIVE_KEYS.has(e.code) && !drawer.open) {
    e.preventDefault();
    if (!started && (e.code === 'KeyW' || e.code === 'ArrowUp' || e.code === 'KeyS' || e.code === 'ArrowDown')) {
      enterDriveMode(false);
    }
  }
  keys.add(e.code);

  if (!drawer.open) {
    if (e.code === 'KeyE' && activeDistrictId >= 0) {
      openDistrict(activeDistrictId);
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
      showToast('Car & props reset');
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

// Click minimap district pins to teleport directly!
minimap.addEventListener('click', (e) => {
  const rect = minimap.getBoundingClientRect();
  const nx = ((e.clientX - rect.left) / rect.width) * 2 - 1;
  const nz = ((e.clientY - rect.top) / rect.height) * 2 - 1;
  const wx = nx * 64;
  const wz = nz * 64;
  let best = null;
  let bestD = 18;
  for (const d of DISTRICT_META) {
    const dist = Math.hypot(wx - d.px, wz - d.pz);
    if (dist < bestD) {
      bestD = dist;
      best = d;
    }
  }
  if (best) {
    driveToDistrict(best.id);
  }
});

function renderMinimap(carX, carZ, carYaw, activeId, dyn) {
  const w = minimap.width;
  const h = minimap.height;
  const cx = w * 0.5;
  const cy = h * 0.5;
  const scale = w / 138; // island maps cleanly inside circle

  mmCtx.clearRect(0, 0, w, h);

  // Coastal water backdrop
  mmCtx.fillStyle = '#071420';
  mmCtx.fillRect(0, 0, w, h);

  // Island slab
  const half = 68 * scale;
  mmCtx.fillStyle = '#111b29';
  mmCtx.fillRect(cx - half, cy - half, half * 2, half * 2);

  // Perimeter ring road
  const ring = 48.5 * scale;
  mmCtx.strokeStyle = '#253244';
  mmCtx.lineWidth = 10.4 * scale;
  mmCtx.strokeRect(cx - ring, cy - ring, ring * 2, ring * 2);

  // Main N-S and E-W boulevards
  mmCtx.fillStyle = '#253244';
  mmCtx.fillRect(cx - 5.8 * scale, cy - 53 * scale, 11.6 * scale, 106 * scale);
  mmCtx.fillRect(cx - 53 * scale, cy - 5.8 * scale, 106 * scale, 11.6 * scale);

  // Roundabout
  mmCtx.beginPath();
  mmCtx.arc(cx, cy, 15 * scale, 0, Math.PI * 2);
  mmCtx.fill();

  mmCtx.fillStyle = '#14332a';
  mmCtx.beginPath();
  mmCtx.arc(cx, cy, 5.8 * scale, 0, Math.PI * 2);
  mmCtx.fill();

  // Subtle radar ring outline
  mmCtx.strokeStyle = 'rgba(34,211,238,0.22)';
  mmCtx.lineWidth = 2;
  mmCtx.beginPath();
  mmCtx.arc(cx, cy, 15 * scale, 0, Math.PI * 2);
  mmCtx.stroke();

  // Diagonal spurs
  mmCtx.strokeStyle = '#253244';
  mmCtx.lineWidth = 9 * scale;
  mmCtx.beginPath();
  mmCtx.moveTo(cx, cy);
  mmCtx.lineTo(cx - 23 * scale, cy - 23 * scale);
  mmCtx.moveTo(cx, cy);
  mmCtx.lineTo(cx + 23 * scale, cy - 23 * scale);
  mmCtx.stroke();

  // Dynamic knockable cones (first 18 * 2 floats)
  if (dyn && dyn.length >= 36) {
    mmCtx.fillStyle = '#f97316';
    for (let i = 0; i < 18; i++) {
      const px = cx + dyn[i * 2] * scale;
      const py = cy + dyn[i * 2 + 1] * scale;
      mmCtx.fillRect(px - 2, py - 2, 4, 4);
    }
    // Uncollected boost crystals (next 10 * 3 floats)
    for (let i = 0; i < 10; i++) {
      const base = 36 + i * 3;
      if (dyn[base + 2] > 0.5) continue;
      const px = cx + dyn[base] * scale;
      const py = cy + dyn[base + 1] * scale;
      mmCtx.fillStyle = '#22d3ee';
      mmCtx.beginPath();
      mmCtx.arc(px, py, 3.8, 0, Math.PI * 2);
      mmCtx.fill();
    }
  }

  // 6 District pins
  for (const d of DISTRICT_META) {
    const px = cx + d.px * scale;
    const py = cy + d.pz * scale;
    if (activeId === d.id) {
      mmCtx.strokeStyle = d.accent;
      mmCtx.lineWidth = 3;
      mmCtx.beginPath();
      mmCtx.arc(px, py, 11, 0, Math.PI * 2);
      mmCtx.stroke();
    }
    mmCtx.fillStyle = d.accent;
    mmCtx.beginPath();
    mmCtx.arc(px, py, 6.2, 0, Math.PI * 2);
    mmCtx.fill();
    mmCtx.strokeStyle = '#071019';
    mmCtx.lineWidth = 2;
    mmCtx.stroke();
  }

  // Player sports coupe arrow
  const px = cx + carX * scale;
  const py = cy + carZ * scale;
  mmCtx.save();
  mmCtx.translate(px, py);
  mmCtx.rotate(-carYaw);
  mmCtx.fillStyle = '#ffffff';
  mmCtx.beginPath();
  mmCtx.moveTo(0, -11);
  mmCtx.lineTo(8, 8);
  mmCtx.lineTo(0, 4);
  mmCtx.lineTo(-8, 8);
  mmCtx.closePath();
  mmCtx.fill();
  mmCtx.restore();
}

function zoneName(x, z, activeId) {
  if (activeId >= 0) return DISTRICT_META[activeId].label;
  if (Math.hypot(x, z) < 16) return 'Central Plaza';
  if (Math.abs(x) > 41 || Math.abs(z) > 41) return 'Coastal Ring';
  if (z < -16) return 'North Grid';
  if (z > 16) return 'South Commons';
  if (x > 16) return 'East Campus';
  if (x < -16) return 'West Harbor';
  return 'Downtown';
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
    bootFill.style.width = '42%';
    bootLabel.textContent = 'Loading WebAssembly binary';
    await init('/pkg/portfolio_wasm_bg.wasm?v=10');

    bootFill.style.width = '76%';
    bootLabel.textContent = 'Building coastal island geometry';
    engine = new GameEngine('gl-canvas');
    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    engine.set_reduced_motion(reduced);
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
    bootLabel.textContent = 'Ready to drive';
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

      if (!drawer.open) {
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
      }

      // Active drive-in pad prompt
      activeDistrictId = activeId;
      const showPad = started && activeId >= 0 && !drawer.open;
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

      // 3D world-projected district pin tags (skip work on title screen / open drawer)
      if (started && !drawer.open) {
        const pins = engine.get_world_pins();
        const vw = window.innerWidth;
        const vh = window.innerHeight;
        const topClamp = vw <= 860 && vh > 520 ? 238 : vw <= 860 ? 136 : 88;
        const botClamp = vw <= 860 ? 118 : 96;
        for (let i = 0; i < DISTRICT_META.length; i++) {
          const sx = pins[i * 4];
          const sy = pins[i * 4 + 1];
          const dist = Math.round(pins[i * 4 + 3]);
          const vis = pins[i * 4 + 2] > 0.5 && activeId !== i && dist < 85;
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
          renderMinimap(carX, carZ, carYaw, activeId, dyn);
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
