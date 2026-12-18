import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import './styles.css';

interface AudioDeviceInfo {
  name: string;
  isDefault: boolean;
  isVirtual: boolean;
}

interface DeviceList {
  inputs: AudioDeviceInfo[];
  outputs: AudioDeviceInfo[];
}

interface DspParams {
  muted: boolean;
  mono: boolean;
  lowCut: boolean;
  gainDb: number;
  gateEnabled: boolean;
  gateThresholdDb: number;
  toneX: number;
  toneY: number;
  eqBassDb: number;
  eqMidDb: number;
  eqHighDb: number;
  compAmount: number;
  driveAmount: number;
  bassBody: number;
  radioMode: boolean;
  limiterEnabled: boolean;
  busBEnabled: boolean;
  busAGainDb: number;
  busBGainDb: number;
}

interface AppSettings {
  inputDevice: string;
  mainOutputDevice: string;
  monitorOutputDevice: string;
  monitorEnabled: boolean;
  activePreset: string;
  iconOption: string;
  dsp: DspParams;
}

interface PresetDef {
  id: string;
  name: string;
  subtitle: string;
  dsp: DspParams;
}

interface IconOptionInfo {
  id: string;
  name: string;
  subtitle: string;
}

interface InitialStatePayload {
  devices: DeviceList;
  settings: AppSettings;
  presets: PresetDef[];
  iconOptions: IconOptionInfo[];
  statusMessage: string;
  appVersion: string;
}

interface MeterSnapshot {
  inputDb: number;
  outputDb: number;
  peakDb: number;
  gainReductionDb: number;
  gateOpen: boolean;
  clipping: boolean;
  zone: 'silent' | 'low' | 'optimal' | 'hot' | 'clip';
  sampleRate: number;
  active: boolean;
  statusMessage: string;
}

// Disable browser/Edge shortcuts and context menu so it feels 100% native
window.addEventListener('contextmenu', (e) => e.preventDefault());
window.addEventListener('keydown', (e) => {
  if (
    e.key === 'F5' ||
    e.key === 'F7' ||
    (e.ctrlKey && ['r', 'R', 'p', 'P', 'f', 'F', 'u', 'U', 'g', 'G'].includes(e.key))
  ) {
    e.preventDefault();
  }
});
window.addEventListener(
  'wheel',
  (e) => {
    if (e.ctrlKey) e.preventDefault();
  },
  { passive: false }
);

const el = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

const brandIcon = el<HTMLImageElement>('brand-icon');
const engineSpec = el<HTMLSpanElement>('engine-spec');
const masterSubline = el<HTMLSpanElement>('master-subline');
const presetsContainer = el<HTMLDivElement>('presets-container');
const iconPicker = el<HTMLDivElement>('icon-picker');

const selInput = el<HTMLSelectElement>('sel-input');
const selMainOut = el<HTMLSelectElement>('sel-main-out');
const selMonOut = el<HTMLSelectElement>('sel-mon-out');
const btnRefreshDev = el<HTMLButtonElement>('btn-refresh-dev');
const btnSoundPanel = el<HTMLButtonElement>('btn-sound-panel');

const btnBusA = el<HTMLButtonElement>('btn-bus-a');
const btnBusB = el<HTMLButtonElement>('btn-bus-b');
const btnMono = el<HTMLButtonElement>('btn-mono');
const btnLowcut = el<HTMLButtonElement>('btn-lowcut');
const btnMute = el<HTMLButtonElement>('btn-mute');
const btnGateToggle = el<HTMLButtonElement>('btn-gate-toggle');
const btnLimiterToggle = el<HTMLButtonElement>('btn-limiter-toggle');
const btnRadioToggle = el<HTMLButtonElement>('btn-radio-toggle');

const tonePad = el<HTMLDivElement>('tone-pad');
const toneKnob = el<HTMLDivElement>('tone-knob');
const toneReadout = el<HTMLSpanElement>('tone-readout');

const vuStrip = el<HTMLDivElement>('vu-strip');
const zoneBadge = el<HTMLSpanElement>('zone-badge');
const dbReadout = el<HTMLSpanElement>('db-readout');
const btnResetClip = el<HTMLButtonElement>('btn-reset-clip');
const lcdInFill = el<HTMLDivElement>('lcd-in-fill');
const lcdOutFill = el<HTMLDivElement>('lcd-out-fill');
const lcdPeakMark = el<HTMLDivElement>('lcd-peak-mark');
const gateStatusText = el<HTMLSpanElement>('gate-status-text');
const grStatusText = el<HTMLSpanElement>('gr-status-text');

const outGain = el<HTMLDivElement>('out-gain');
const outBusA = el<HTMLDivElement>('out-bus-a');
const outBusB = el<HTMLDivElement>('out-bus-b');

const VU_SEGMENTS = 24;
const vuSegEls: HTMLDivElement[] = [];

let currentSettings: AppSettings;
let presetsList: PresetDef[] = [];
let iconsList: IconOptionInfo[] = [];

const ZONE_LABELS: Record<MeterSnapshot['zone'], string> = {
  silent: 'SILENCIO',
  low: 'BAJO',
  optimal: 'ÓPTIMO',
  hot: 'FUERTE',
  clip: '¡CLIP!',
};

function buildVuLeds() {
  vuStrip.innerHTML = '';
  vuSegEls.length = 0;
  for (let i = 0; i < VU_SEGMENTS; i++) {
    const seg = document.createElement('div');
    seg.className = 'vu-seg';
    vuStrip.appendChild(seg);
    vuSegEls.push(seg);
  }
}

function dbToPct(db: number): number {
  return ((Math.max(-60, Math.min(0, db)) + 60) / 60) * 100;
}

function updateVuLeds(db: number) {
  const pct = dbToPct(db);
  const litCount = Math.round((pct / 100) * VU_SEGMENTS);
  for (let i = 0; i < VU_SEGMENTS; i++) {
    const seg = vuSegEls[i];
    if (i < litCount) {
      if (i >= VU_SEGMENTS - 3) seg.className = 'vu-seg lit-red';
      else if (i >= VU_SEGMENTS - 7) seg.className = 'vu-seg lit-amber';
      else seg.className = 'vu-seg lit-green';
    } else {
      seg.className = 'vu-seg';
    }
  }
}

// Rotary knob rendering (270 deg sweep, arc length 150.8 out of 201.1)
function setKnobVisual(id: string, value: number, min: number, max: number, labelText: string) {
  const norm = Math.max(0, Math.min(1, (value - min) / (max - min)));
  const arc = document.getElementById(`arc-${id}`);
  const cap = document.getElementById(`cap-${id}`);
  const valEl = document.getElementById(`val-${id}`);
  if (arc) {
    arc.setAttribute('stroke-dasharray', `${(norm * 150.8).toFixed(1)} 201.1`);
  }
  if (cap) {
    const angle = -135 + norm * 270;
    cap.style.transform = `rotate(${angle.toFixed(1)}deg)`;
  }
  if (valEl) {
    valEl.textContent = labelText;
  }
}

function setFaderVisual(
  id: 'gain' | 'bus-a' | 'bus-b',
  value: number,
  min: number,
  max: number,
  readoutEl: HTMLElement
) {
  const norm = Math.max(0, Math.min(1, (value - min) / (max - min)));
  const pct = norm * 100;
  const fill = el<HTMLDivElement>(`fill-${id}`);
  const thumb = el<HTMLDivElement>(`thumb-${id}`);
  fill.style.height = `${pct}%`;
  thumb.style.bottom = `${pct}%`;
  const sign = value > 0.05 ? '+' : '';
  readoutEl.innerHTML = `${sign}${value.toFixed(1)}<span>dB</span>`;
  if (id === 'gain') {
    const hot = value > 0.5;
    fill.classList.toggle('hot', hot);
    readoutEl.classList.toggle('hot', hot);
  }
}

function updateToneVisual(x: number, y: number) {
  toneKnob.style.left = `${((x + 1) / 2) * 100}%`;
  toneKnob.style.top = `${((1 - y) / 2) * 100}%`;
  toneReadout.textContent = `${x >= 0 ? '+' : ''}${x.toFixed(2)} / ${y >= 0 ? '+' : ''}${y.toFixed(2)}`;
}

function renderAllControls() {
  const d = currentSettings.dsp;
  btnBusA.setAttribute('aria-pressed', String(currentSettings.monitorEnabled));
  btnBusB.setAttribute('aria-pressed', String(d.busBEnabled));
  btnMono.setAttribute('aria-pressed', String(d.mono));
  btnLowcut.setAttribute('aria-pressed', String(d.lowCut));
  btnMute.setAttribute('aria-pressed', String(d.muted));
  btnGateToggle.setAttribute('aria-pressed', String(d.gateEnabled));
  btnLimiterToggle.setAttribute('aria-pressed', String(d.limiterEnabled));
  btnRadioToggle.setAttribute('aria-pressed', String(d.radioMode));

  updateToneVisual(d.toneX, d.toneY);

  setFaderVisual('gain', d.gainDb, -24, 24, outGain);
  setFaderVisual('bus-a', d.busAGainDb, -24, 12, outBusA);
  setFaderVisual('bus-b', d.busBGainDb, -24, 12, outBusB);

  const compPct = `${Math.round(d.compAmount * 100)}%`;
  setKnobVisual('comp', d.compAmount, 0, 1, compPct);
  setKnobVisual('compLab', d.compAmount, 0, 1, compPct);
  setKnobVisual('eqBass', d.eqBassDb, -12, 12, `${d.eqBassDb >= 0 ? '+' : ''}${d.eqBassDb.toFixed(1)} dB`);
  setKnobVisual('eqMid', d.eqMidDb, -12, 12, `${d.eqMidDb >= 0 ? '+' : ''}${d.eqMidDb.toFixed(1)} dB`);
  setKnobVisual('eqHigh', d.eqHighDb, -12, 12, `${d.eqHighDb >= 0 ? '+' : ''}${d.eqHighDb.toFixed(1)} dB`);
  setKnobVisual('gateThresh', d.gateThresholdDb, -70, -18, `${Math.round(d.gateThresholdDb)} dB`);
  setKnobVisual('drive', d.driveAmount, 0, 1, `${Math.round(d.driveAmount * 100)}%`);
  setKnobVisual('bassBody', d.bassBody, 0, 1, `${Math.round(d.bassBody * 100)}%`);

  renderPresets();
  renderIconPicker();
}

function renderPresets() {
  presetsContainer.innerHTML = '';
  for (const p of presetsList) {
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = `preset-btn ${currentSettings.activePreset === p.id ? 'active' : ''}`;
    btn.textContent = p.name;
    btn.title = p.subtitle;
    btn.addEventListener('click', async () => {
      const updated = await invoke<DspParams>('apply_preset', { presetId: p.id });
      currentSettings.dsp = updated;
      currentSettings.activePreset = p.id;
      renderAllControls();
    });
    presetsContainer.appendChild(btn);
  }
}

function renderIconPicker() {
  brandIcon.src = `/icons/${currentSettings.iconOption}.png`;
  iconPicker.innerHTML = '';
  for (const opt of iconsList) {
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = `k-icon-row ${currentSettings.iconOption === opt.id ? 'active' : ''}`;
    btn.innerHTML = `
      <img src="/icons/${opt.id}.png" alt="${opt.name}" />
      <span>
        <span class="k-icon-name">${opt.name}</span>
        <span class="k-icon-sub">${opt.subtitle}</span>
      </span>
    `;
    btn.addEventListener('click', async () => {
      await invoke('set_app_icon', { optionId: opt.id });
      currentSettings.iconOption = opt.id;
      renderIconPicker();
    });
    iconPicker.appendChild(btn);
  }
}

function populateDeviceSelects(devices: DeviceList) {
  selInput.innerHTML = '';
  const defIn = document.createElement('option');
  defIn.value = 'default';
  defIn.textContent = 'Predeterminado Windows';
  selInput.appendChild(defIn);
  for (const d of devices.inputs) {
    const opt = document.createElement('option');
    opt.value = d.name;
    opt.textContent = d.name;
    selInput.appendChild(opt);
  }
  selInput.value = currentSettings.inputDevice;

  const fillOut = (sel: HTMLSelectElement, allowNone: boolean, current: string) => {
    sel.innerHTML = '';
    if (allowNone) {
      const n = document.createElement('option');
      n.value = 'none';
      n.textContent = 'KoraBus (Sin cable virtual asignado)';
      sel.appendChild(n);
    }
    const def = document.createElement('option');
    def.value = 'default';
    def.textContent = 'Predeterminado Windows';
    sel.appendChild(def);
    for (const d of devices.outputs) {
      const opt = document.createElement('option');
      opt.value = d.name;
      opt.textContent = d.isVirtual ? `${d.name} [Virtual]` : d.name;
      sel.appendChild(opt);
    }
    sel.value = current;
  };

  fillOut(selMainOut, true, currentSettings.mainOutputDevice);
  fillOut(selMonOut, false, currentSettings.monitorOutputDevice);
}

let pushTimer: number | null = null;
function pushDsp(presetId?: string) {
  if (presetId !== undefined) {
    currentSettings.activePreset = presetId;
  } else {
    currentSettings.activePreset = 'custom';
  }
  renderPresets();
  if (pushTimer) window.clearTimeout(pushTimer);
  pushTimer = window.setTimeout(() => {
    void invoke('update_dsp', {
      dsp: currentSettings.dsp,
      activePreset: currentSettings.activePreset === 'custom' ? null : currentSettings.activePreset,
    });
  }, 16);
}

async function applyDeviceRouting() {
  try {
    const status = await invoke<string>('set_devices', {
      inputDevice: selInput.value,
      mainOutputDevice: selMainOut.value,
      monitorOutputDevice: selMonOut.value,
      monitorEnabled: currentSettings.monitorEnabled,
    });
    currentSettings.inputDevice = selInput.value;
    currentSettings.mainOutputDevice = selMainOut.value;
    currentSettings.monitorOutputDevice = selMonOut.value;
    masterSubline.textContent = status;
  } catch (err) {
    masterSubline.textContent = `Error: ${String(err)}`;
  }
}

function wireRotaryKnobs() {
  const getters: Record<string, () => number> = {
    comp: () => currentSettings.dsp.compAmount,
    compLab: () => currentSettings.dsp.compAmount,
    eqBass: () => currentSettings.dsp.eqBassDb,
    eqMid: () => currentSettings.dsp.eqMidDb,
    eqHigh: () => currentSettings.dsp.eqHighDb,
    gateThresh: () => currentSettings.dsp.gateThresholdDb,
    drive: () => currentSettings.dsp.driveAmount,
    bassBody: () => currentSettings.dsp.bassBody,
  };

  const setters: Record<string, (v: number) => void> = {
    comp: (v) => { currentSettings.dsp.compAmount = v; },
    compLab: (v) => { currentSettings.dsp.compAmount = v; },
    eqBass: (v) => { currentSettings.dsp.eqBassDb = v; },
    eqMid: (v) => { currentSettings.dsp.eqMidDb = v; },
    eqHigh: (v) => { currentSettings.dsp.eqHighDb = v; },
    gateThresh: (v) => { currentSettings.dsp.gateThresholdDb = v; },
    drive: (v) => { currentSettings.dsp.driveAmount = v; },
    bassBody: (v) => { currentSettings.dsp.bassBody = v; },
  };

  document.querySelectorAll<HTMLElement>('.rotary-wrap').forEach((wrap) => {
    const key = wrap.dataset.knob!;
    const min = parseFloat(wrap.dataset.min!);
    const max = parseFloat(wrap.dataset.max!);
    const defVal = parseFloat(wrap.dataset.default!);

    let startY = 0;
    let startVal = 0;
    let dragging = false;

    wrap.addEventListener('pointerdown', (ev) => {
      dragging = true;
      startY = ev.clientY;
      startVal = getters[key]();
      wrap.setPointerCapture(ev.pointerId);
    });

    wrap.addEventListener('pointermove', (ev) => {
      if (!dragging) return;
      const dy = startY - ev.clientY;
      const delta = (dy / 140) * (max - min);
      const next = Math.max(min, Math.min(max, startVal + delta));
      setters[key](next);
      renderAllControls();
      pushDsp();
    });

    wrap.addEventListener('pointerup', () => {
      dragging = false;
    });

    wrap.addEventListener('wheel', (ev) => {
      ev.preventDefault();
      const step = (max - min) * 0.03 * (ev.deltaY < 0 ? 1 : -1);
      const next = Math.max(min, Math.min(max, getters[key]() + step));
      setters[key](next);
      renderAllControls();
      pushDsp();
    }, { passive: false });

    wrap.addEventListener('dblclick', () => {
      setters[key](defVal);
      renderAllControls();
      pushDsp();
    });
  });
}

function wireVerticalFader(
  trackId: string,
  getVal: () => number,
  setVal: (v: number) => void
) {
  const track = el<HTMLDivElement>(trackId);
  const min = parseFloat(track.dataset.min!);
  const max = parseFloat(track.dataset.max!);
  const defVal = parseFloat(track.dataset.default!);
  let dragging = false;

  const updateFromClientY = (clientY: number) => {
    const rect = track.getBoundingClientRect();
    const norm = Math.max(0, Math.min(1, 1 - (clientY - rect.top) / rect.height));
    setVal(min + norm * (max - min));
    renderAllControls();
    pushDsp();
  };

  track.addEventListener('pointerdown', (ev) => {
    dragging = true;
    track.setPointerCapture(ev.pointerId);
    updateFromClientY(ev.clientY);
  });
  track.addEventListener('pointermove', (ev) => {
    if (dragging) updateFromClientY(ev.clientY);
  });
  track.addEventListener('pointerup', () => {
    dragging = false;
  });
  track.addEventListener('wheel', (ev) => {
    ev.preventDefault();
    const step = (ev.deltaY < 0 ? 0.5 : -0.5);
    setVal(Math.max(min, Math.min(max, getVal() + step)));
    renderAllControls();
    pushDsp();
  }, { passive: false });
  track.addEventListener('dblclick', () => {
    setVal(defVal);
    renderAllControls();
    pushDsp();
  });
}

function wireEvents() {
  // Custom window controls
  el('btn-win-min').addEventListener('click', () => void invoke('window_minimize'));
  el('btn-tray').addEventListener('click', () => void invoke('minimize_to_tray'));
  el('btn-win-close').addEventListener('click', () => void invoke('minimize_to_tray'));
  btnResetClip.addEventListener('click', () => void invoke('reset_clip'));
  btnSoundPanel.addEventListener('click', () => void invoke('open_windows_sound_panel'));

  // Center Rack Tabs
  document.querySelectorAll<HTMLButtonElement>('.rack-tab').forEach((tab) => {
    tab.addEventListener('click', () => {
      const target = tab.dataset.tab!;
      document.querySelectorAll('.rack-tab').forEach((t) => {
        const active = t === tab;
        t.classList.toggle('active', active);
        t.setAttribute('aria-selected', String(active));
      });
      document.querySelectorAll('.tab-panel').forEach((panel) => {
        panel.classList.toggle('active', panel.id === `panel-${target}`);
      });
    });
  });

  // Hardware switches
  btnBusA.addEventListener('click', async () => {
    currentSettings.monitorEnabled = !currentSettings.monitorEnabled;
    renderAllControls();
    await applyDeviceRouting();
  });
  btnBusB.addEventListener('click', () => {
    currentSettings.dsp.busBEnabled = !currentSettings.dsp.busBEnabled;
    renderAllControls();
    pushDsp(currentSettings.activePreset);
  });
  btnMono.addEventListener('click', () => {
    currentSettings.dsp.mono = !currentSettings.dsp.mono;
    renderAllControls();
    pushDsp();
  });
  btnLowcut.addEventListener('click', () => {
    currentSettings.dsp.lowCut = !currentSettings.dsp.lowCut;
    renderAllControls();
    pushDsp();
  });
  btnMute.addEventListener('click', () => {
    currentSettings.dsp.muted = !currentSettings.dsp.muted;
    renderAllControls();
    pushDsp(currentSettings.activePreset);
  });
  btnGateToggle.addEventListener('click', () => {
    currentSettings.dsp.gateEnabled = !currentSettings.dsp.gateEnabled;
    renderAllControls();
    pushDsp();
  });
  btnLimiterToggle.addEventListener('click', () => {
    currentSettings.dsp.limiterEnabled = !currentSettings.dsp.limiterEnabled;
    renderAllControls();
    pushDsp();
  });
  btnRadioToggle.addEventListener('click', () => {
    currentSettings.dsp.radioMode = !currentSettings.dsp.radioMode;
    renderAllControls();
    pushDsp();
  });

  // 2D Tone Pad
  let draggingPad = false;
  const setPad = (ev: PointerEvent) => {
    const r = tonePad.getBoundingClientRect();
    currentSettings.dsp.toneX = Math.max(-1, Math.min(1, ((ev.clientX - r.left) / r.width) * 2 - 1));
    currentSettings.dsp.toneY = Math.max(-1, Math.min(1, 1 - ((ev.clientY - r.top) / r.height) * 2));
    updateToneVisual(currentSettings.dsp.toneX, currentSettings.dsp.toneY);
    pushDsp();
  };
  tonePad.addEventListener('pointerdown', (ev) => {
    draggingPad = true;
    tonePad.setPointerCapture(ev.pointerId);
    setPad(ev);
  });
  tonePad.addEventListener('pointermove', (ev) => {
    if (draggingPad) setPad(ev);
  });
  tonePad.addEventListener('pointerup', () => { draggingPad = false; });
  tonePad.addEventListener('dblclick', () => {
    currentSettings.dsp.toneX = 0;
    currentSettings.dsp.toneY = 0;
    updateToneVisual(0, 0);
    pushDsp();
  });

  // Devices
  selInput.addEventListener('change', () => void applyDeviceRouting());
  selMainOut.addEventListener('change', () => void applyDeviceRouting());
  selMonOut.addEventListener('change', () => void applyDeviceRouting());
  btnRefreshDev.addEventListener('click', async () => {
    const devices = await invoke<DeviceList>('refresh_devices');
    populateDeviceSelects(devices);
  });

  // Faders & Rotary Knobs
  wireVerticalFader(
    'fader-gain',
    () => currentSettings.dsp.gainDb,
    (v) => { currentSettings.dsp.gainDb = v; }
  );
  wireVerticalFader(
    'fader-bus-a',
    () => currentSettings.dsp.busAGainDb,
    (v) => { currentSettings.dsp.busAGainDb = v; }
  );
  wireVerticalFader(
    'fader-bus-b',
    () => currentSettings.dsp.busBGainDb,
    (v) => { currentSettings.dsp.busBGainDb = v; }
  );
  wireRotaryKnobs();
}

async function bootstrap() {
  buildVuLeds();
  const initial = await invoke<InitialStatePayload>('get_initial_state');
  currentSettings = initial.settings;
  presetsList = initial.presets;
  iconsList = initial.iconOptions;
  masterSubline.textContent = initial.statusMessage;

  populateDeviceSelects(initial.devices);
  renderAllControls();
  wireEvents();

  await listen<MeterSnapshot>('meter-update', (event) => {
    const m = event.payload;
    updateVuLeds(m.outputDb);
    lcdInFill.style.width = `${dbToPct(m.inputDb)}%`;
    lcdOutFill.style.width = `${dbToPct(m.outputDb)}%`;
    lcdPeakMark.style.left = `${dbToPct(m.peakDb)}%`;
    dbReadout.textContent = `${m.outputDb.toFixed(1)} dB`;

    zoneBadge.textContent = ZONE_LABELS[m.zone];
    zoneBadge.className = `lcd-zone zone-${m.zone}`;
    btnResetClip.hidden = !m.clipping;

    gateStatusText.textContent = m.gateOpen ? 'GATE: ABIERTO' : 'GATE: CERRADO';
    grStatusText.textContent = `GR: -${m.gainReductionDb.toFixed(1)} dB`;
    engineSpec.textContent = `${Math.round(m.sampleRate / 1000)} kHz · RUST DSP`;
    if (m.statusMessage) {
      masterSubline.textContent = m.statusMessage;
    }
  });

  await listen<AppSettings>('settings-sync', (event) => {
    currentSettings = event.payload;
    renderAllControls();
  });
}

void bootstrap();
