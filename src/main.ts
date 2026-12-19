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
  gateReleaseMs: number;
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
  rnnoiseEnabled: boolean;
  rnnoiseAmount: number;
  deesserAmount: number;
  pitchSemitones: number;
  reverbAmount: number;
  busBEnabled: boolean;
  busAGainDb: number;
  busBGainDb: number;
}

interface PresetDef {
  id: string;
  name: string;
  subtitle: string;
  dsp: DspParams;
}

interface AutoProfileRule {
  processName: string;
  profileId: string;
}

interface AppSettings {
  inputDevice: string;
  mainOutputDevice: string;
  monitorOutputDevice: string;
  monitorEnabled: boolean;
  activePreset: string;
  theme: 'light' | 'dark';
  guideMode: boolean;
  closeToTray: boolean;
  hotkeysEnabled: boolean;
  hotkeyMute: string;
  hotkeyProfile: string;
  autoProfileEnabled: boolean;
  autoProfileRules: AutoProfileRule[];
  onboardingCompleted: boolean;
  profiles: PresetDef[];
  dsp: DspParams;
}

interface InitialStatePayload {
  devices: DeviceList;
  settings: AppSettings;
  statusMessage: string;
  appVersion: string;
}

interface DevicesReadyPayload {
  devices: DeviceList;
  settings: AppSettings;
  statusMessage: string;
}

interface ProfilesUpdatePayload {
  profiles: PresetDef[];
  activePreset: string;
}

interface UpdateCheckResult {
  currentVersion: string;
  latestVersion: string;
  updateAvailable: boolean;
  releaseUrl: string;
  downloadUrl: string | null;
  notes: string;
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

window.addEventListener('contextmenu', (e) => e.preventDefault());
window.addEventListener('keydown', (e) => {
  if (
    e.key === 'F5' ||
    e.key === 'F7' ||
    (e.ctrlKey && ['r', 'R', 'p', 'P', 'f', 'F', 'u', 'U', 'g', 'G'].includes(e.key))
  ) {
    e.preventDefault();
  }
  if (e.key === 'Escape') {
    closeSettingsPanel();
    closeProfilesPanel();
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

const tabIndicator = el<HTMLSpanElement>('tab-indicator');

// Profile dropdown elements
const btnProfiles = el<HTMLButtonElement>('btn-profiles');
const activeProfileName = el<HTMLSpanElement>('active-profile-name');
const profilesDropdown = el<HTMLDivElement>('profiles-dropdown');
const profilesListEl = el<HTMLDivElement>('profiles-list');
const btnResetProfiles = el<HTMLButtonElement>('btn-reset-profiles');
const formNewProfile = el<HTMLFormElement>('form-new-profile');
const inputProfileName = el<HTMLInputElement>('input-profile-name');
const btnExportProfile = el<HTMLButtonElement>('btn-export-profile');
const btnImportProfile = el<HTMLButtonElement>('btn-import-profile');
const inputImportProfile = el<HTMLInputElement>('input-import-profile');

const btnGuide = el<HTMLButtonElement>('btn-guide');
const btnSettings = el<HTMLButtonElement>('btn-settings');
const settingsDropdown = el<HTMLDivElement>('settings-dropdown');
const btnThemeLight = el<HTMLButtonElement>('btn-theme-light');
const btnThemeDark = el<HTMLButtonElement>('btn-theme-dark');
const swGuide = el<HTMLButtonElement>('sw-guide');
const swCloseTray = el<HTMLButtonElement>('sw-close-tray');
const swHotkeys = el<HTMLButtonElement>('sw-hotkeys');
const swAutoProfile = el<HTMLButtonElement>('sw-auto-profile');
const inputHkMute = el<HTMLInputElement>('input-hk-mute');
const inputHkProfile = el<HTMLInputElement>('input-hk-profile');
const btnSaveAutomation = el<HTMLButtonElement>('btn-save-automation');
const btnRerunOnboarding = el<HTMLButtonElement>('btn-rerun-onboarding');
const btnRefreshDev = el<HTMLButtonElement>('btn-refresh-dev');
const btnSoundPanel = el<HTMLButtonElement>('btn-sound-panel');
const btnQuitApp = el<HTMLButtonElement>('btn-quit-app');

// Onboarding wizard elements
const onboardingOverlay = el<HTMLDivElement>('onboarding-overlay');
const btnOnbSkip = el<HTMLButtonElement>('btn-onb-skip');
const btnOnbBack = el<HTMLButtonElement>('btn-onb-back');
const btnOnbNext = el<HTMLButtonElement>('btn-onb-next');
const onbStepCaption = el<HTMLSpanElement>('onb-step-caption');
const onbInput = el<HTMLSelectElement>('onb-input');
const onbMonOut = el<HTMLSelectElement>('onb-mon-out');
const onbMainOut = el<HTMLSelectElement>('onb-main-out');
const onbBtnMon = el<HTMLButtonElement>('onb-btn-mon');
const onbLevelFill = el<HTMLDivElement>('onb-level-fill');
const onbLevelStatus = el<HTMLSpanElement>('onb-level-status');
const onbProfilesGrid = el<HTMLDivElement>('onb-profiles-grid');
let onbStep = 1;

// Updater elements
const appVersionLabel = el<HTMLSpanElement>('app-version-label');
const updateStatusInline = el<HTMLSpanElement>('update-status-inline');
const btnCheckUpdates = el<HTMLButtonElement>('btn-check-updates');
const updateSpinner = el<HTMLSpanElement>('update-spinner');
const checkUpdateLabel = el<HTMLSpanElement>('check-update-label');
const updateToast = el<HTMLElement>('update-toast');
const updateToastTitle = el<HTMLElement>('update-toast-title');
const updateToastSub = el<HTMLSpanElement>('update-toast-sub');
const btnInstallUpdate = el<HTMLButtonElement>('btn-install-update');
const btnDismissUpdate = el<HTMLButtonElement>('btn-dismiss-update');

const guideBar = el<HTMLElement>('guide-bar');
const guideTitle = el<HTMLElement>('guide-title');
const guideDesc = el<HTMLSpanElement>('guide-desc');

const selInput = el<HTMLSelectElement>('sel-input');
const selMainOut = el<HTMLSelectElement>('sel-main-out');
const selMonOut = el<HTMLSelectElement>('sel-mon-out');

const btnBusA = el<HTMLButtonElement>('btn-bus-a');
const btnBusB = el<HTMLButtonElement>('btn-bus-b');
const btnMono = el<HTMLButtonElement>('btn-mono');
const btnLowcut = el<HTMLButtonElement>('btn-lowcut');
const btnMute = el<HTMLButtonElement>('btn-mute');
const btnGateToggle = el<HTMLButtonElement>('btn-gate-toggle');
const btnLimiterToggle = el<HTMLButtonElement>('btn-limiter-toggle');
const btnRnnoiseToggle = el<HTMLButtonElement>('btn-rnnoise-toggle');
const btnRadioToggle = el<HTMLButtonElement>('btn-radio-toggle');

const tonePad = el<HTMLDivElement>('tone-pad');
const toneKnob = el<HTMLDivElement>('tone-knob');
const toneReadout = el<HTMLSpanElement>('tone-readout');

const vuStrip = el<HTMLDivElement>('vu-strip');
const engineLiveLabel = el<HTMLSpanElement>('engine-live-label');
const zoneBadge = el<HTMLSpanElement>('zone-badge');
const dbReadout = el<HTMLSpanElement>('db-readout');
const btnResetClip = el<HTMLButtonElement>('btn-reset-clip');
const lcdInFill = el<HTMLDivElement>('lcd-in-fill');
const lcdOutFill = el<HTMLDivElement>('lcd-out-fill');
const lcdPeakMark = el<HTMLDivElement>('lcd-peak-mark');
const gateDot = el<HTMLSpanElement>('gate-dot');
const gateStatusText = el<HTMLSpanElement>('gate-status-text');
const grStatusText = el<HTMLSpanElement>('gr-status-text');

const outGain = el<HTMLDivElement>('out-gain');
const outBusA = el<HTMLDivElement>('out-bus-a');
const outBusB = el<HTMLDivElement>('out-bus-b');

const VU_SEGMENTS = 24;
const vuSegEls: HTMLDivElement[] = [];

let currentSettings: AppSettings;
let pendingUpdate: UpdateCheckResult | null = null;
let toastHideTimer: number | null = null;

const ZONE_LABELS: Record<MeterSnapshot['zone'], string> = {
  silent: 'Silencio',
  low: 'Nivel bajo',
  optimal: 'Nivel óptimo',
  hot: 'Nivel fuerte',
  clip: 'Saturando',
};

function fmtSigned(v: number, digits = 1): string {
  if (Math.abs(v) < 0.05) return (0).toFixed(digits);
  return v < 0 ? `−${Math.abs(v).toFixed(digits)}` : `+${v.toFixed(digits)}`;
}

function fmtNum(v: number, digits = 1): string {
  if (Math.abs(v) < 0.05) return (0).toFixed(digits);
  return v < 0 ? `−${Math.abs(v).toFixed(digits)}` : v.toFixed(digits);
}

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
      else if (i >= VU_SEGMENTS - 6) seg.className = 'vu-seg lit-amber';
      else seg.className = 'vu-seg lit-accent';
    } else {
      seg.className = 'vu-seg';
    }
  }
}

function applyThemeAndPrefs() {
  const theme = currentSettings.theme === 'dark' ? 'dark' : 'light';
  document.documentElement.setAttribute('data-theme', theme);
  btnThemeLight.classList.toggle('active', theme === 'light');
  btnThemeDark.classList.toggle('active', theme === 'dark');

  const guide = currentSettings.guideMode;
  document.body.classList.toggle('guide-active', guide);
  btnGuide.setAttribute('aria-pressed', String(guide));
  swGuide.setAttribute('aria-checked', String(guide));
  guideBar.hidden = !guide;

  swCloseTray.setAttribute('aria-checked', String(currentSettings.closeToTray));
  swHotkeys.setAttribute('aria-checked', String(currentSettings.hotkeysEnabled ?? true));
  swAutoProfile.setAttribute('aria-checked', String(Boolean(currentSettings.autoProfileEnabled)));
  inputHkMute.value = currentSettings.hotkeyMute || 'Ctrl+Shift+M';
  inputHkProfile.value = currentSettings.hotkeyProfile || 'Ctrl+Shift+P';
}

function savePrefs() {
  applyThemeAndPrefs();
  void invoke('update_preferences', {
    theme: currentSettings.theme,
    guideMode: currentSettings.guideMode,
    closeToTray: currentSettings.closeToTray,
  });
}

function closeSettingsPanel() {
  settingsDropdown.hidden = true;
  btnSettings.setAttribute('aria-expanded', 'false');
}

function closeProfilesPanel() {
  profilesDropdown.hidden = true;
  btnProfiles.setAttribute('aria-expanded', 'false');
}

function positionTabIndicator() {
  const activeTab = document.querySelector<HTMLButtonElement>('.tab-btn.active');
  if (!activeTab) return;
  tabIndicator.style.left = `${activeTab.offsetLeft}px`;
  tabIndicator.style.width = `${activeTab.offsetWidth}px`;
}

function setKnobVisual(
  id: string,
  value: number,
  min: number,
  max: number,
  labelText: string,
  bipolar = false
) {
  const norm = Math.max(0, Math.min(1, (value - min) / (max - min)));
  const arc = document.getElementById(`arc-${id}`);
  const cap = document.getElementById(`cap-${id}`);
  const valEl = document.getElementById(`val-${id}`);
  if (arc) {
    if (bipolar) {
      const center = 0.5;
      const dist = Math.abs(norm - center);
      const arcLen = Math.max(3.5, dist * 155.5);
      const offset = norm >= center ? -(center * 155.5) : -(norm * 155.5);
      arc.setAttribute('stroke-dasharray', `${arcLen.toFixed(1)} 207.4`);
      arc.setAttribute('stroke-dashoffset', `${offset.toFixed(1)}`);
    } else {
      arc.setAttribute('stroke-dashoffset', '0');
      arc.setAttribute('stroke-dasharray', `${(norm * 155.5).toFixed(1)} 207.4`);
    }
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
  el<HTMLDivElement>(`fill-${id}`).style.height = `${pct}%`;
  el<HTMLDivElement>(`thumb-${id}`).style.bottom = `${pct}%`;
  readoutEl.innerHTML = `${fmtNum(value, 1)}<span>dB</span>`;
}

function updateToneVisual(x: number, y: number) {
  toneKnob.style.left = `${((x + 1) / 2) * 100}%`;
  toneKnob.style.top = `${((1 - y) / 2) * 100}%`;
  toneReadout.textContent = `${fmtNum(x, 2)} / ${fmtNum(y, 2)}`;
}

function renderProfilesDropdown() {
  const active = currentSettings.profiles.find((p) => p.id === currentSettings.activePreset);
  activeProfileName.textContent = active ? active.name : 'Personalizado';

  profilesListEl.innerHTML = '';
  for (const p of currentSettings.profiles) {
    const row = document.createElement('div');
    row.className = 'profile-item-row';

    const selBtn = document.createElement('button');
    selBtn.type = 'button';
    selBtn.className = `profile-select-btn ${currentSettings.activePreset === p.id ? 'active' : ''}`;
    selBtn.innerHTML = `<span>${p.name}</span>${currentSettings.activePreset === p.id ? '<span>✓</span>' : ''}`;
    selBtn.title = p.subtitle;
    selBtn.addEventListener('click', async () => {
      const updated = await invoke<DspParams>('apply_preset', { presetId: p.id });
      currentSettings.dsp = updated;
      currentSettings.activePreset = p.id;
      renderAllControls();
      closeProfilesPanel();
    });

    const delBtn = document.createElement('button');
    delBtn.type = 'button';
    delBtn.className = 'profile-del-btn';
    delBtn.textContent = '×';
    delBtn.title = `Eliminar perfil "${p.name}"`;
    delBtn.disabled = currentSettings.profiles.length <= 1;
    delBtn.addEventListener('click', async (ev) => {
      ev.stopPropagation();
      try {
        const res = await invoke<ProfilesUpdatePayload>('delete_profile', { presetId: p.id });
        currentSettings.profiles = res.profiles;
        currentSettings.activePreset = res.activePreset;
        renderProfilesDropdown();
      } catch {
        // Ignore if last profile
      }
    });

    row.appendChild(selBtn);
    row.appendChild(delBtn);
    profilesListEl.appendChild(row);
  }
}

function renderAllControls() {
  const d = currentSettings.dsp;
  btnBusA.setAttribute('aria-pressed', String(currentSettings.monitorEnabled));
  onbBtnMon.setAttribute('aria-pressed', String(currentSettings.monitorEnabled));
  btnBusB.setAttribute('aria-pressed', String(d.busBEnabled));
  btnMono.setAttribute('aria-pressed', String(d.mono));
  btnLowcut.setAttribute('aria-pressed', String(d.lowCut));
  btnMute.setAttribute('aria-pressed', String(d.muted));
  btnMute.textContent = d.muted ? 'Silenciado' : 'Silenciar';

  btnGateToggle.setAttribute('aria-checked', String(d.gateEnabled));
  btnLimiterToggle.setAttribute('aria-checked', String(d.limiterEnabled));
  btnRnnoiseToggle.setAttribute('aria-checked', String(Boolean(d.rnnoiseEnabled)));
  btnRadioToggle.setAttribute('aria-checked', String(d.radioMode));

  updateToneVisual(d.toneX, d.toneY);

  setFaderVisual('gain', d.gainDb, -24, 24, outGain);
  setFaderVisual('bus-a', d.busAGainDb, -24, 12, outBusA);
  setFaderVisual('bus-b', d.busBGainDb, -24, 12, outBusB);

  const compTxt = `${Math.round(d.compAmount * 100)} %`;
  setKnobVisual('comp', d.compAmount, 0, 1, compTxt);
  setKnobVisual('compLab', d.compAmount, 0, 1, compTxt);
  setKnobVisual('eqBass', d.eqBassDb, -18, 18, `${fmtSigned(d.eqBassDb)} dB`, true);
  setKnobVisual('eqMid', d.eqMidDb, -18, 18, `${fmtSigned(d.eqMidDb)} dB`, true);
  setKnobVisual('eqHigh', d.eqHighDb, -18, 18, `${fmtSigned(d.eqHighDb)} dB`, true);
  setKnobVisual('gateThresh', d.gateThresholdDb, -70, -18, `${fmtNum(d.gateThresholdDb, 0)} dB`);
  setKnobVisual('gateRelease', d.gateReleaseMs ?? 260, 40, 1200, `${Math.round(d.gateReleaseMs ?? 260)} ms`);
  setKnobVisual('drive', d.driveAmount, 0, 1, `${Math.round(d.driveAmount * 100)} %`);
  setKnobVisual('bassBody', d.bassBody, 0, 1, `${Math.round(d.bassBody * 100)} %`);
  setKnobVisual('deesser', d.deesserAmount ?? 0, 0, 1, `${Math.round((d.deesserAmount ?? 0) * 100)} %`);
  setKnobVisual('pitch', d.pitchSemitones ?? 0, -6, 6, `${fmtSigned(d.pitchSemitones ?? 0)} st`, true);
  setKnobVisual('reverb', d.reverbAmount ?? 0, 0, 1, `${Math.round((d.reverbAmount ?? 0) * 100)} %`);

  renderProfilesDropdown();
}

function populateDeviceSelects(devices: DeviceList) {
  selInput.innerHTML = '';
  const defIn = document.createElement('option');
  defIn.value = 'default';
  defIn.textContent = 'Micrófono predeterminado';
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
      n.textContent = 'Sin salida virtual asignada';
      sel.appendChild(n);
    }
    const def = document.createElement('option');
    def.value = 'default';
    def.textContent = 'Salida predeterminada';
    sel.appendChild(def);
    for (const d of devices.outputs) {
      const opt = document.createElement('option');
      opt.value = d.name;
      opt.textContent = d.isVirtual ? `${d.name} (Virtual)` : d.name;
      sel.appendChild(opt);
    }
    sel.value = current;
  };

  fillOut(selMainOut, true, currentSettings.mainOutputDevice);
  fillOut(selMonOut, false, currentSettings.monitorOutputDevice);

  // Keep onboarding wizard selects mirrored
  onbInput.innerHTML = selInput.innerHTML;
  onbInput.value = currentSettings.inputDevice;
  onbMonOut.innerHTML = selMonOut.innerHTML;
  onbMonOut.value = currentSettings.monitorOutputDevice;
  onbMainOut.innerHTML = selMainOut.innerHTML;
  onbMainOut.value = currentSettings.mainOutputDevice;
}

function renderOnboardingProfiles() {
  onbProfilesGrid.innerHTML = '';
  const list = currentSettings.profiles.slice(0, 4);
  for (const p of list) {
    const card = document.createElement('button');
    card.type = 'button';
    card.className = `onb-profile-card ${currentSettings.activePreset === p.id ? 'active' : ''}`;
    card.innerHTML = `<strong>${p.name}</strong><span>${p.subtitle}</span>`;
    card.addEventListener('click', async () => {
      const updated = await invoke<DspParams>('apply_preset', { presetId: p.id });
      currentSettings.dsp = updated;
      currentSettings.activePreset = p.id;
      renderAllControls();
      renderOnboardingProfiles();
    });
    onbProfilesGrid.appendChild(card);
  }
}

function setOnboardingStep(step: number) {
  onbStep = Math.max(1, Math.min(3, step));
  document.querySelectorAll<HTMLElement>('[data-onb-step]').forEach((pane) => {
    pane.classList.toggle('active', Number(pane.dataset.onbStep) === onbStep);
  });
  document.querySelectorAll<HTMLElement>('[data-step-dot]').forEach((dot) => {
    const idx = Number(dot.dataset.stepDot);
    dot.classList.toggle('active', idx === onbStep);
    dot.classList.toggle('done', idx < onbStep);
  });
  onbStepCaption.textContent = `Paso ${onbStep} de 3`;
  btnOnbBack.hidden = onbStep === 1;
  btnOnbNext.textContent = onbStep === 3 ? 'Empezar' : 'Siguiente';
  if (onbStep === 3) renderOnboardingProfiles();
}

function openOnboarding() {
  onboardingOverlay.classList.remove('closing');
  onboardingOverlay.hidden = false;
  setOnboardingStep(1);
}

function finishOnboarding() {
  currentSettings.onboardingCompleted = true;
  void invoke('complete_onboarding');
  onboardingOverlay.classList.add('closing');
  window.setTimeout(() => {
    onboardingOverlay.hidden = true;
    onboardingOverlay.classList.remove('closing');
  }, 220);
}

let persistTimer: number | null = null;
function pushDspLive(presetId?: string) {
  currentSettings.activePreset = presetId !== undefined ? presetId : 'custom';
  renderProfilesDropdown();
  void invoke('update_dsp_live', {
    dsp: currentSettings.dsp,
    activePreset: currentSettings.activePreset === 'custom' ? null : currentSettings.activePreset,
  });
  if (persistTimer) window.clearTimeout(persistTimer);
  persistTimer = window.setTimeout(() => {
    void invoke('persist_settings');
  }, 400);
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
    engineLiveLabel.textContent = status;
  } catch (err) {
    engineLiveLabel.textContent = `Aviso: ${String(err)}`;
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
    gateRelease: () => currentSettings.dsp.gateReleaseMs ?? 260,
    drive: () => currentSettings.dsp.driveAmount,
    bassBody: () => currentSettings.dsp.bassBody,
    deesser: () => currentSettings.dsp.deesserAmount ?? 0,
    pitch: () => currentSettings.dsp.pitchSemitones ?? 0,
    reverb: () => currentSettings.dsp.reverbAmount ?? 0,
  };

  const setters: Record<string, (v: number) => void> = {
    comp: (v) => { currentSettings.dsp.compAmount = v; },
    compLab: (v) => { currentSettings.dsp.compAmount = v; },
    eqBass: (v) => { currentSettings.dsp.eqBassDb = v; },
    eqMid: (v) => { currentSettings.dsp.eqMidDb = v; },
    eqHigh: (v) => { currentSettings.dsp.eqHighDb = v; },
    gateThresh: (v) => { currentSettings.dsp.gateThresholdDb = v; },
    gateRelease: (v) => { currentSettings.dsp.gateReleaseMs = v; },
    drive: (v) => { currentSettings.dsp.driveAmount = v; },
    bassBody: (v) => { currentSettings.dsp.bassBody = v; },
    deesser: (v) => { currentSettings.dsp.deesserAmount = v; },
    pitch: (v) => { currentSettings.dsp.pitchSemitones = v; },
    reverb: (v) => { currentSettings.dsp.reverbAmount = v; },
  };

  document.querySelectorAll<HTMLElement>('.rotary').forEach((wrap) => {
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
      const next = Math.max(min, Math.min(max, startVal + (dy / 135) * (max - min)));
      setters[key](next);
      renderAllControls();
      pushDspLive();
    });
    wrap.addEventListener('pointerup', () => { dragging = false; });
    wrap.addEventListener(
      'wheel',
      (ev) => {
        ev.preventDefault();
        const step = (max - min) * 0.03 * (ev.deltaY < 0 ? 1 : -1);
        setters[key](Math.max(min, Math.min(max, getters[key]() + step)));
        renderAllControls();
        pushDspLive();
      },
      { passive: false }
    );
    wrap.addEventListener('dblclick', () => {
      setters[key](defVal);
      renderAllControls();
      pushDspLive();
    });
  });
}

function wireVerticalFader(trackId: string, getVal: () => number, setVal: (v: number) => void) {
  const track = el<HTMLDivElement>(trackId);
  const min = parseFloat(track.dataset.min!);
  const max = parseFloat(track.dataset.max!);
  const defVal = parseFloat(track.dataset.default!);
  let dragging = false;

  const updateY = (clientY: number) => {
    const rect = track.getBoundingClientRect();
    const norm = Math.max(0, Math.min(1, 1 - (clientY - rect.top) / rect.height));
    setVal(min + norm * (max - min));
    renderAllControls();
    pushDspLive();
  };

  track.addEventListener('pointerdown', (ev) => {
    dragging = true;
    track.setPointerCapture(ev.pointerId);
    updateY(ev.clientY);
  });
  track.addEventListener('pointermove', (ev) => {
    if (dragging) updateY(ev.clientY);
  });
  track.addEventListener('pointerup', () => { dragging = false; });
  track.addEventListener(
    'wheel',
    (ev) => {
      ev.preventDefault();
      setVal(Math.max(min, Math.min(max, getVal() + (ev.deltaY < 0 ? 0.5 : -0.5))));
      renderAllControls();
      pushDspLive();
    },
    { passive: false }
  );
  track.addEventListener('dblclick', () => {
    setVal(defVal);
    renderAllControls();
    pushDspLive();
  });
}

function wireGuideMode() {
  document.addEventListener('pointerover', (ev) => {
    if (!currentSettings?.guideMode) return;
    const target = (ev.target as HTMLElement | null)?.closest<HTMLElement>('[data-guide-title]');
    if (!target) return;
    guideTitle.textContent = target.dataset.guideTitle ?? '';
    guideDesc.textContent = target.dataset.guideDesc ?? '';
  });
}

function hideUpdateToast() {
  if (updateToast.hidden) return;
  updateToast.classList.add('closing');
  window.setTimeout(() => {
    updateToast.hidden = true;
    updateToast.classList.remove('closing');
  }, 200);
}

function showUpdateToast(title: string, sub: string, hasUpdate: boolean, autoHideMs?: number) {
  if (toastHideTimer) {
    window.clearTimeout(toastHideTimer);
    toastHideTimer = null;
  }
  updateToastTitle.textContent = title;
  updateToastSub.textContent = sub;
  updateToast.classList.toggle('has-update', hasUpdate);
  updateToast.classList.remove('closing');
  btnInstallUpdate.hidden = !hasUpdate;
  updateToast.hidden = false;

  if (autoHideMs) {
    toastHideTimer = window.setTimeout(() => hideUpdateToast(), autoHideMs);
  }
}

async function runUpdateCheck(manual: boolean) {
  if (btnCheckUpdates.disabled) return;
  btnCheckUpdates.disabled = true;
  updateSpinner.hidden = false;
  checkUpdateLabel.textContent = 'Buscando...';
  if (manual) {
    updateStatusInline.textContent = 'Consultando repositorio...';
  }

  try {
    const res = await invoke<UpdateCheckResult>('check_for_updates');
    if (res.updateAvailable) {
      pendingUpdate = res;
      updateStatusInline.textContent = `Nueva versión v${res.latestVersion} disponible`;
      showUpdateToast(
        `Nueva versión v${res.latestVersion}`,
        'Hay mejoras listas para Kora Mic',
        true
      );
    } else {
      pendingUpdate = null;
      updateStatusInline.textContent = `Al día · v${res.currentVersion}`;
      if (manual) {
        closeSettingsPanel();
        showUpdateToast(
          'Kora Mic está al día',
          `Tienes la última versión (v${res.currentVersion})`,
          false,
          3600
        );
      }
    }
  } catch (err) {
    updateStatusInline.textContent = 'No se pudo comprobar ahora';
    if (manual) {
      showUpdateToast('Sin conexión', String(err), false, 3600);
    }
  } finally {
    btnCheckUpdates.disabled = false;
    updateSpinner.hidden = true;
    checkUpdateLabel.textContent = 'Buscar actualizaciones';
  }
}

function wireEvents() {
  el('btn-win-min').addEventListener('click', () => void invoke('window_minimize'));
  el('btn-tray').addEventListener('click', () => void invoke('minimize_to_tray'));
  el('btn-win-close').addEventListener('click', () => void invoke('handle_close_action'));
  btnResetClip.addEventListener('click', () => void invoke('reset_clip'));

  // Profile Dropdown
  btnProfiles.addEventListener('click', (ev) => {
    ev.stopPropagation();
    closeSettingsPanel();
    const opening = profilesDropdown.hidden;
    profilesDropdown.hidden = !opening;
    btnProfiles.setAttribute('aria-expanded', String(opening));
    if (opening) inputProfileName.focus();
  });

  formNewProfile.addEventListener('submit', async (ev) => {
    ev.preventDefault();
    const name = inputProfileName.value.trim();
    if (!name) return;
    const res = await invoke<ProfilesUpdatePayload>('create_profile', { name });
    currentSettings.profiles = res.profiles;
    currentSettings.activePreset = res.activePreset;
    inputProfileName.value = '';
    renderProfilesDropdown();
  });

  btnResetProfiles.addEventListener('click', async () => {
    const res = await invoke<ProfilesUpdatePayload>('reset_default_profiles');
    currentSettings.profiles = res.profiles;
    currentSettings.activePreset = res.activePreset;
    renderProfilesDropdown();
  });

  btnExportProfile.addEventListener('click', async () => {
    const json = await invoke<string>('export_profile_json');
    const safeName = (activeProfileName.textContent ?? 'perfil')
      .toLowerCase()
      .replace(/[^a-z0-9-_]+/gi, '-');
    const blob = new Blob([json], { type: 'application/json' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `koramic-${safeName}.json`;
    a.click();
    URL.revokeObjectURL(url);
  });

  btnImportProfile.addEventListener('click', () => {
    inputImportProfile.value = '';
    inputImportProfile.click();
  });

  inputImportProfile.addEventListener('change', async () => {
    const file = inputImportProfile.files?.[0];
    if (!file) return;
    try {
      const rawJson = await file.text();
      const res = await invoke<ProfilesUpdatePayload>('import_profile_json', { rawJson });
      currentSettings.profiles = res.profiles;
      currentSettings.activePreset = res.activePreset;
      const updated = await invoke<DspParams>('apply_preset', { presetId: res.activePreset });
      currentSettings.dsp = updated;
      renderAllControls();
      closeProfilesPanel();
    } catch (err) {
      showUpdateToast('Error al importar perfil', String(err), false, 3600);
    }
  });

  // Guide Mode
  btnGuide.addEventListener('click', () => {
    currentSettings.guideMode = !currentSettings.guideMode;
    savePrefs();
  });

  // Settings Dropdown
  btnSettings.addEventListener('click', (ev) => {
    ev.stopPropagation();
    closeProfilesPanel();
    const opening = settingsDropdown.hidden;
    settingsDropdown.hidden = !opening;
    btnSettings.setAttribute('aria-expanded', String(opening));
  });

  document.addEventListener('click', (ev) => {
    const target = ev.target as Node;
    if (!settingsDropdown.hidden && !settingsDropdown.contains(target) && target !== btnSettings) {
      closeSettingsPanel();
    }
    if (!profilesDropdown.hidden && !profilesDropdown.contains(target) && !btnProfiles.contains(target)) {
      closeProfilesPanel();
    }
  });

  btnThemeLight.addEventListener('click', () => { currentSettings.theme = 'light'; savePrefs(); });
  btnThemeDark.addEventListener('click', () => { currentSettings.theme = 'dark'; savePrefs(); });
  swGuide.addEventListener('click', () => { currentSettings.guideMode = !currentSettings.guideMode; savePrefs(); });
  swCloseTray.addEventListener('click', () => { currentSettings.closeToTray = !currentSettings.closeToTray; savePrefs(); });
  swHotkeys.addEventListener('click', () => {
    currentSettings.hotkeysEnabled = !(currentSettings.hotkeysEnabled ?? true);
    applyThemeAndPrefs();
  });
  swAutoProfile.addEventListener('click', () => {
    currentSettings.autoProfileEnabled = !currentSettings.autoProfileEnabled;
    applyThemeAndPrefs();
  });
  btnSaveAutomation.addEventListener('click', async () => {
    currentSettings.hotkeyMute = inputHkMute.value.trim();
    currentSettings.hotkeyProfile = inputHkProfile.value.trim();
    try {
      await invoke('update_automation_settings', {
        hotkeysEnabled: currentSettings.hotkeysEnabled ?? true,
        hotkeyMute: currentSettings.hotkeyMute,
        hotkeyProfile: currentSettings.hotkeyProfile,
        autoProfileEnabled: Boolean(currentSettings.autoProfileEnabled),
        autoProfileRules: currentSettings.autoProfileRules ?? [],
      });
      closeSettingsPanel();
      showUpdateToast('Atajos y reglas guardados', 'Cambios aplicados al instante', false, 2600);
    } catch (err) {
      showUpdateToast('Aviso en atajos', String(err), false, 4000);
    }
  });
  btnRerunOnboarding.addEventListener('click', () => {
    closeSettingsPanel();
    openOnboarding();
  });
  btnOnbSkip.addEventListener('click', () => finishOnboarding());
  btnOnbBack.addEventListener('click', () => setOnboardingStep(onbStep - 1));
  btnOnbNext.addEventListener('click', () => {
    if (onbStep < 3) setOnboardingStep(onbStep + 1);
    else finishOnboarding();
  });
  onbInput.addEventListener('change', () => {
    selInput.value = onbInput.value;
    void applyDeviceRouting();
  });
  onbMonOut.addEventListener('change', () => {
    selMonOut.value = onbMonOut.value;
    void applyDeviceRouting();
  });
  onbMainOut.addEventListener('change', () => {
    selMainOut.value = onbMainOut.value;
    void applyDeviceRouting();
  });
  onbBtnMon.addEventListener('click', async () => {
    currentSettings.monitorEnabled = !currentSettings.monitorEnabled;
    renderAllControls();
    await applyDeviceRouting();
  });

  btnRefreshDev.addEventListener('click', async () => {
    const devs = await invoke<DeviceList>('refresh_devices');
    populateDeviceSelects(devs);
    closeSettingsPanel();
  });
  btnSoundPanel.addEventListener('click', () => {
    void invoke('open_windows_sound_panel');
    closeSettingsPanel();
  });
  btnQuitApp.addEventListener('click', () => void invoke('quit_app'));

  // Updater controls
  btnCheckUpdates.addEventListener('click', () => void runUpdateCheck(true));
  btnDismissUpdate.addEventListener('click', () => hideUpdateToast());
  btnInstallUpdate.addEventListener('click', async () => {
    if (!pendingUpdate) return;
    btnInstallUpdate.disabled = true;
    btnInstallUpdate.textContent = 'Actualizando...';
    updateToastSub.textContent = 'Descargando e instalando nueva versión...';
    try {
      await invoke('install_update', {
        downloadUrl: pendingUpdate.downloadUrl,
        releaseUrl: pendingUpdate.releaseUrl,
      });
    } catch (err) {
      btnInstallUpdate.disabled = false;
      btnInstallUpdate.textContent = 'Actualizar';
      updateToastSub.textContent = `Error: ${String(err)}`;
    }
  });

  // Tabs
  document.querySelectorAll<HTMLButtonElement>('.tab-btn').forEach((tab) => {
    tab.addEventListener('click', () => {
      const target = tab.dataset.tab!;
      document.querySelectorAll('.tab-btn').forEach((t) => {
        const active = t === tab;
        t.classList.toggle('active', active);
        t.setAttribute('aria-selected', String(active));
      });
      document.querySelectorAll('.tab-pane').forEach((pane) => {
        pane.classList.toggle('active', pane.id === `panel-${target}`);
      });
      positionTabIndicator();
    });
  });

  // Routing & Processing Toggles
  btnBusA.addEventListener('click', async () => {
    currentSettings.monitorEnabled = !currentSettings.monitorEnabled;
    renderAllControls();
    await applyDeviceRouting();
  });
  btnBusB.addEventListener('click', () => {
    currentSettings.dsp.busBEnabled = !currentSettings.dsp.busBEnabled;
    renderAllControls();
    pushDspLive(currentSettings.activePreset);
  });
  btnMono.addEventListener('click', () => { currentSettings.dsp.mono = !currentSettings.dsp.mono; renderAllControls(); pushDspLive(); });
  btnLowcut.addEventListener('click', () => { currentSettings.dsp.lowCut = !currentSettings.dsp.lowCut; renderAllControls(); pushDspLive(); });
  btnMute.addEventListener('click', () => { currentSettings.dsp.muted = !currentSettings.dsp.muted; renderAllControls(); pushDspLive(currentSettings.activePreset); });
  btnGateToggle.addEventListener('click', () => { currentSettings.dsp.gateEnabled = !currentSettings.dsp.gateEnabled; renderAllControls(); pushDspLive(); });
  btnLimiterToggle.addEventListener('click', () => { currentSettings.dsp.limiterEnabled = !currentSettings.dsp.limiterEnabled; renderAllControls(); pushDspLive(); });
  btnRnnoiseToggle.addEventListener('click', () => { currentSettings.dsp.rnnoiseEnabled = !currentSettings.dsp.rnnoiseEnabled; renderAllControls(); pushDspLive(); });
  btnRadioToggle.addEventListener('click', () => { currentSettings.dsp.radioMode = !currentSettings.dsp.radioMode; renderAllControls(); pushDspLive(); });

  // 2D Tone Pad
  let draggingPad = false;
  const setPad = (ev: PointerEvent) => {
    const r = tonePad.getBoundingClientRect();
    currentSettings.dsp.toneX = Math.max(-1, Math.min(1, ((ev.clientX - r.left) / r.width) * 2 - 1));
    currentSettings.dsp.toneY = Math.max(-1, Math.min(1, 1 - ((ev.clientY - r.top) / r.height) * 2));
    updateToneVisual(currentSettings.dsp.toneX, currentSettings.dsp.toneY);
    pushDspLive();
  };
  tonePad.addEventListener('pointerdown', (ev) => {
    draggingPad = true;
    tonePad.setPointerCapture(ev.pointerId);
    setPad(ev);
  });
  tonePad.addEventListener('pointermove', (ev) => { if (draggingPad) setPad(ev); });
  tonePad.addEventListener('pointerup', () => { draggingPad = false; });
  tonePad.addEventListener('dblclick', () => {
    currentSettings.dsp.toneX = 0;
    currentSettings.dsp.toneY = 0;
    updateToneVisual(0, 0);
    pushDspLive();
  });

  selInput.addEventListener('change', () => void applyDeviceRouting());
  selMainOut.addEventListener('change', () => void applyDeviceRouting());
  selMonOut.addEventListener('change', () => void applyDeviceRouting());

  wireVerticalFader('fader-gain', () => currentSettings.dsp.gainDb, (v) => { currentSettings.dsp.gainDb = v; });
  wireVerticalFader('fader-bus-a', () => currentSettings.dsp.busAGainDb, (v) => { currentSettings.dsp.busAGainDb = v; });
  wireVerticalFader('fader-bus-b', () => currentSettings.dsp.busBGainDb, (v) => { currentSettings.dsp.busBGainDb = v; });
  wireRotaryKnobs();
  wireGuideMode();
}

async function bootstrap() {
  buildVuLeds();
  const initial = await invoke<InitialStatePayload>('get_initial_state');
  currentSettings = initial.settings;
  appVersionLabel.textContent = `v${initial.appVersion}`;

  applyThemeAndPrefs();
  populateDeviceSelects(initial.devices);
  renderAllControls();
  wireEvents();
  requestAnimationFrame(positionTabIndicator);

  if (!currentSettings.onboardingCompleted) {
    openOnboarding();
  }

  // Silent automatic background update check (4s after launch + every 30 min)
  window.setTimeout(() => void runUpdateCheck(false), 4000);
  window.setInterval(() => void runUpdateCheck(false), 30 * 60 * 1000);

  await listen<DevicesReadyPayload>('devices-ready', (event) => {
    currentSettings = event.payload.settings;
    populateDeviceSelects(event.payload.devices);
    applyThemeAndPrefs();
    renderAllControls();
    engineLiveLabel.textContent = event.payload.statusMessage;
  });

  await listen<MeterSnapshot>('meter-update', (event) => {
    const m = event.payload;
    updateVuLeds(m.outputDb);
    lcdInFill.style.width = `${dbToPct(m.inputDb)}%`;
    lcdOutFill.style.width = `${dbToPct(m.outputDb)}%`;
    lcdPeakMark.style.left = `${dbToPct(m.peakDb)}%`;
    dbReadout.textContent = `${fmtNum(m.outputDb, 1)} dB`;

    zoneBadge.textContent = ZONE_LABELS[m.zone];
    zoneBadge.className = `level-pill zone-${m.zone}`;
    btnResetClip.hidden = !m.clipping;

    gateDot.classList.toggle('open', m.gateOpen);
    gateStatusText.textContent = m.gateOpen ? 'Gate abierto' : 'Gate cerrado';
    grStatusText.textContent = `Reducción ${m.gainReductionDb.toFixed(1)} dB`;
    if (m.statusMessage) {
      engineLiveLabel.textContent = m.statusMessage;
    }

    if (!onboardingOverlay.hidden) {
      const pct = dbToPct(m.inputDb);
      onbLevelFill.style.width = `${pct}%`;
      if (m.inputDb > -45) {
        onbLevelStatus.textContent = 'Señal detectada';
        onbLevelStatus.classList.add('live');
      } else {
        onbLevelStatus.textContent = 'Esperando voz...';
        onbLevelStatus.classList.remove('live');
      }
    }
  });

  await listen<AppSettings>('settings-sync', (event) => {
    currentSettings = event.payload;
    applyThemeAndPrefs();
    renderAllControls();
  });

  await listen<{ title: string; subtitle: string }>('hotkey-toast', (event) => {
    showUpdateToast(event.payload.title, event.payload.subtitle, false, 2200);
  });
}

void bootstrap();
