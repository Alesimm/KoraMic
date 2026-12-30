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
  displayName?: string;
  profileId: string;
  enabled?: boolean;
}

interface AppSettings {
  inputDevice: string;
  mainOutputDevice: string;
  monitorOutputDevice: string;
  monitorEnabled: boolean;
  activePreset: string;
  theme: 'light' | 'dark';
  windowSize?: 'compact' | 'normal' | 'large';
  guideMode: boolean;
  closeToTray: boolean;
  hotkeysEnabled: boolean;
  hotkeyMute: string;
  hotkeyProfile: string;
  profileHotkeys?: Record<string, string>;
  autoProfileEnabled: boolean;
  autoProfileRevert?: boolean;
  autoProfileBaseProfile?: string | null;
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
  sha256: string | null;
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
  voiceTestState?: 'idle' | 'recording' | 'playing';
  voiceTestProgress?: number;
  bypassEffects?: boolean;
}

interface CalibrationResult {
  gainDb: number;
  gateThresholdDb: number;
  noiseFloorDb: number;
  speechDb: number;
}

interface CalibrateVoiceResponse {
  result: CalibrationResult;
  dsp: DspParams;
}

interface AppAudioSession {
  id: string;
  processName: string;
  displayName: string;
  category: string;
  volume: number;
  muted: boolean;
  peak: number;
  active: boolean;
}

interface MixerSnapshot {
  deviceName: string;
  masterVolume: number;
  masterMuted: boolean;
  masterPeak: number;
  sessions: AppAudioSession[];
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
    if (recordingHotkeyTarget) {
      e.preventDefault();
      stopHotkeyRecording(false);
      return;
    }
    if (!settingsView.hidden) {
      e.preventDefault();
      closeSettingsView();
      return;
    }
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
const settingsView = el<HTMLElement>('settings-view');
const btnSettingsBack = el<HTMLButtonElement>('btn-settings-back');
const btnSvMin = el<HTMLButtonElement>('btn-sv-min');
const btnSvClose = el<HTMLButtonElement>('btn-sv-close');
const svSidebarVersion = el<HTMLSpanElement>('sv-sidebar-version');
const svAutoPill = el<HTMLSpanElement>('sv-auto-pill');
const svSumInput = el<HTMLElement>('sv-sum-input');
const svSumMon = el<HTMLElement>('sv-sum-mon');
const svSumMain = el<HTMLElement>('sv-sum-main');

const btnThemeLight = el<HTMLButtonElement>('btn-theme-light');
const btnThemeDark = el<HTMLButtonElement>('btn-theme-dark');
const swGuide = el<HTMLButtonElement>('sw-guide');
const swCloseTray = el<HTMLButtonElement>('sw-close-tray');
const swStartup = el<HTMLButtonElement>('sw-startup');
const swHotkeys = el<HTMLButtonElement>('sw-hotkeys');
const hkCardsWrap = el<HTMLDivElement>('hk-cards-wrap');
const btnRecMute = el<HTMLButtonElement>('btn-rec-mute');
const btnRecProfile = el<HTMLButtonElement>('btn-rec-profile');
const btnClearMute = el<HTMLButtonElement>('btn-clear-mute');
const btnClearProfile = el<HTMLButtonElement>('btn-clear-profile');
const btnResetHotkeys = el<HTMLButtonElement>('btn-reset-hotkeys');
const hkStatusMsg = el<HTMLSpanElement>('hk-status-msg');
const hkProfilesList = el<HTMLDivElement>('hk-profiles-list');

const swAutoProfile = el<HTMLButtonElement>('sw-auto-profile');
const swAutoRevert = el<HTMLButtonElement>('sw-auto-revert');
const selAutoBase = el<HTMLSelectElement>('sel-auto-base');
const btnToggleAddApp = el<HTMLButtonElement>('btn-toggle-add-app');
const svAddAppPanel = el<HTMLDivElement>('sv-add-app-panel');
const btnCloseAddApp = el<HTMLButtonElement>('btn-close-add-app');
const svQuickApps = el<HTMLDivElement>('sv-quick-apps');
const svRunningApps = el<HTMLDivElement>('sv-running-apps');
const btnRescanApps = el<HTMLButtonElement>('btn-rescan-apps');
const formAddCustomApp = el<HTMLFormElement>('form-add-custom-app');
const inputCustomAppName = el<HTMLInputElement>('input-custom-app-name');
const inputCustomAppExe = el<HTMLInputElement>('input-custom-app-exe');
const svRulesList = el<HTMLDivElement>('sv-rules-list');

const btnRerunOnboarding = el<HTMLButtonElement>('btn-rerun-onboarding');
const btnRefreshDev = el<HTMLButtonElement>('btn-refresh-dev');
const btnSoundPanel = el<HTMLButtonElement>('btn-sound-panel');
const btnOpenConfigDir = el<HTMLButtonElement>('btn-open-config-dir');
const btnQuitApp = el<HTMLButtonElement>('btn-quit-app');

let recordingHotkeyTarget: string | null = null;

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
const rnnoiseExtra = el<HTMLDivElement>('rnnoise-extra');
const rngRnnoiseAmount = el<HTMLInputElement>('rng-rnnoise-amount');
const valRnnoiseAmount = el<HTMLSpanElement>('val-rnnoise-amount');
const btnRadioToggle = el<HTMLButtonElement>('btn-radio-toggle');

const btnAutoCalibrate = el<HTMLButtonElement>('btn-auto-calibrate');
const btnVoiceTest = el<HTMLButtonElement>('btn-voice-test');
const lblVoiceTest = el<HTMLSpanElement>('lbl-voice-test');
const btnAbBypass = el<HTMLButtonElement>('btn-ab-bypass');

// System Audio Mixer tab elements
const selMixerDevice = el<HTMLSelectElement>('sel-mixer-device');
const btnMixerReset = el<HTMLButtonElement>('btn-mixer-reset');
const btnMixerRouting = el<HTMLButtonElement>('btn-mixer-routing');
const btnMixerMasterMute = el<HTMLButtonElement>('btn-mixer-master-mute');
const mixerMasterDevLabel = el<HTMLSpanElement>('mixer-master-dev-label');
const meterMixerMaster = el<HTMLDivElement>('meter-mixer-master');
const rngMixerMaster = el<HTMLInputElement>('rng-mixer-master');
const valMixerMaster = el<HTMLSpanElement>('val-mixer-master');
const mixerSessionsList = el<HTMLDivElement>('mixer-sessions-list');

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
let toastCloseTimer: number | null = null;
let settingsCloseTimer: number | null = null;
let dismissedUpdate = '';
const MIXER_DEVICE_KEY = 'koramic.mixerDevice';
let effectsBypassed = false;
let activeTab = 'eq';
let mixerPollTimer: number | null = null;
let activeMixerDragId: string | null = null;
let mixerBusy = false;

const ZONE_LABELS: Record<MeterSnapshot['zone'], string> = {
  silent: 'Silencio',
  low: 'Nivel bajo',
  optimal: 'Nivel óptimo',
  hot: 'Nivel fuerte',
  clip: 'Saturando',
};

function escapeHtml(raw: string): string {
  return raw
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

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

function setSegment(btn: HTMLButtonElement, active: boolean) {
  btn.classList.toggle('active', active);
  btn.setAttribute('aria-pressed', String(active));
}

function applyThemeAndPrefs() {
  const theme = currentSettings.theme === 'dark' ? 'dark' : 'light';
  document.documentElement.setAttribute('data-theme', theme);
  setSegment(btnThemeLight, theme === 'light');
  setSegment(btnThemeDark, theme === 'dark');

  const winSize = currentSettings.windowSize || 'normal';
  document.querySelectorAll<HTMLButtonElement>('[data-win-size]').forEach((btn) => {
    setSegment(btn, btn.dataset.winSize === winSize);
  });

  const guide = currentSettings.guideMode;
  document.body.classList.toggle('guide-active', guide);
  btnGuide.setAttribute('aria-pressed', String(guide));
  swGuide.setAttribute('aria-checked', String(guide));
  guideBar.hidden = !guide;

  swCloseTray.setAttribute('aria-checked', String(currentSettings.closeToTray));
  const hkOn = currentSettings.hotkeysEnabled ?? true;
  swHotkeys.setAttribute('aria-checked', String(hkOn));
  hkCardsWrap.classList.toggle('disabled-card', !hkOn);

  const autoOn = Boolean(currentSettings.autoProfileEnabled);
  swAutoProfile.setAttribute('aria-checked', String(autoOn));
  svAutoPill.textContent = autoOn ? 'On' : 'Off';
  svAutoPill.classList.toggle('on', autoOn);
  swAutoRevert.setAttribute('aria-checked', String(currentSettings.autoProfileRevert ?? true));

  renderAutoBaseSelect();
  renderHotkeyButtons();
  updateAudioSummary();
}

function renderAutoBaseSelect() {
  selAutoBase.innerHTML = '';
  const prevOpt = document.createElement('option');
  prevOpt.value = '';
  prevOpt.textContent = 'Perfil anterior';
  selAutoBase.appendChild(prevOpt);
  for (const p of currentSettings.profiles) {
    const opt = document.createElement('option');
    opt.value = p.id;
    opt.textContent = p.name;
    selAutoBase.appendChild(opt);
  }
  const desired = currentSettings.autoProfileBaseProfile ?? '';
  selAutoBase.value = currentSettings.profiles.some((p) => p.id === desired) ? desired : '';
}

function updateAudioSummary() {
  if (!currentSettings) return;
  const label = (v: string, emptyLabel: string) => {
    if (!v || v === 'none') return emptyLabel;
    if (v === 'default') return 'Predeterminado del sistema';
    return v;
  };
  svSumInput.textContent = label(currentSettings.inputDevice, 'Sin asignar');
  svSumMon.textContent = label(currentSettings.monitorOutputDevice, 'Sin asignar');
  svSumMain.textContent = label(currentSettings.mainOutputDevice, 'Sin salida virtual');
}

function renderHotkeyButtons() {
  const m = (currentSettings.hotkeyMute || '').trim();
  const p = (currentSettings.hotkeyProfile || '').trim();
  if (recordingHotkeyTarget !== 'mute') {
    btnRecMute.textContent = m || 'Sin asignar';
    btnRecMute.classList.toggle('empty', !m);
    btnRecMute.classList.remove('recording');
  }
  if (recordingHotkeyTarget !== 'profile') {
    btnRecProfile.textContent = p || 'Sin asignar';
    btnRecProfile.classList.toggle('empty', !p);
    btnRecProfile.classList.remove('recording');
  }
  renderProfileHotkeysList();
}

function renderProfileHotkeysList() {
  if (!currentSettings.profileHotkeys) currentSettings.profileHotkeys = {};
  hkProfilesList.innerHTML = '';
  for (const prof of currentSettings.profiles) {
    const targetKey = `profile:${prof.id}`;
    const combo = (currentSettings.profileHotkeys[prof.id] || '').trim();

    const row = document.createElement('div');
    row.className = 'hk-prof-row';

    const name = document.createElement('span');
    name.className = 'hk-prof-name';
    name.textContent = prof.name;

    const grp = document.createElement('div');
    grp.className = 'hk-recorder-group';

    const recBtn = document.createElement('button');
    recBtn.type = 'button';
    const isRec = recordingHotkeyTarget === targetKey;
    recBtn.className = `hk-recorder-btn${!combo && !isRec ? ' empty' : ''}${isRec ? ' recording' : ''}`;
    recBtn.textContent = isRec ? 'Pulsa una tecla...' : (combo || 'Sin asignar');
    recBtn.addEventListener('click', () => startHotkeyRecording(targetKey));

    const clrBtn = document.createElement('button');
    clrBtn.type = 'button';
    clrBtn.className = 'hk-icon-btn';
    clrBtn.textContent = '×';
    clrBtn.title = `Limpiar atajo para ${prof.name}`;
    clrBtn.addEventListener('click', () => {
      if (!currentSettings.profileHotkeys) currentSettings.profileHotkeys = {};
      delete currentSettings.profileHotkeys[prof.id];
      renderHotkeyButtons();
      void saveAutomationNow(`Atajo de ${prof.name} limpiado`);
    });

    grp.appendChild(recBtn);
    grp.appendChild(clrBtn);
    row.appendChild(name);
    row.appendChild(grp);
    hkProfilesList.appendChild(row);
  }
}

const QUICK_APPS: { name: string; exe: string }[] = [
  { name: 'Discord', exe: 'discord.exe' },
  { name: 'VALORANT', exe: 'VALORANT-Win64-Shipping.exe' },
  { name: 'Counter-Strike 2', exe: 'cs2.exe' },
  { name: 'League of Legends', exe: 'League of Legends.exe' },
  { name: 'OBS Studio', exe: 'obs64.exe' },
  { name: 'Zoom', exe: 'zoom.exe' },
  { name: 'Microsoft Teams', exe: 'ms-teams.exe' },
  { name: 'Spotify', exe: 'Spotify.exe' },
  { name: 'Google Chrome', exe: 'chrome.exe' },
];

function prettyAppName(exe: string): string {
  const lower = exe.toLowerCase();
  const found = QUICK_APPS.find((q) => q.exe.toLowerCase() === lower);
  if (found) return found.name;
  const base = exe.replace(/\.exe$/i, '').replace(/[-_]+/g, ' ').trim();
  return base ? base.charAt(0).toUpperCase() + base.slice(1) : exe;
}

function normalizeRules() {
  if (!Array.isArray(currentSettings.autoProfileRules)) {
    currentSettings.autoProfileRules = [];
  }
  for (const r of currentSettings.autoProfileRules) {
    if (r.enabled === undefined) r.enabled = true;
    if (!r.displayName || !r.displayName.trim()) {
      r.displayName = prettyAppName(r.processName);
    }
  }
}

async function saveAutomationNow(toastMsg?: string): Promise<boolean> {
  try {
    await invoke('update_automation_settings', {
      hotkeysEnabled: currentSettings.hotkeysEnabled ?? true,
      hotkeyMute: currentSettings.hotkeyMute || '',
      hotkeyProfile: currentSettings.hotkeyProfile || '',
      profileHotkeys: currentSettings.profileHotkeys ?? {},
      autoProfileEnabled: Boolean(currentSettings.autoProfileEnabled),
      autoProfileRevert: currentSettings.autoProfileRevert ?? true,
      autoProfileBaseProfile: currentSettings.autoProfileBaseProfile || null,
      autoProfileRules: currentSettings.autoProfileRules ?? [],
    });
    if (toastMsg) {
      hkStatusMsg.textContent = toastMsg;
      showUpdateToast(toastMsg, 'Guardado y aplicado al instante', false, 2000);
    }
    return true;
  } catch (err) {
    const msg = String(err);
    hkStatusMsg.textContent = msg;
    showUpdateToast('Aviso en atajos', msg, false, 3600);
    return false;
  }
}

function renderAutoProfileRules() {
  normalizeRules();
  svRulesList.innerHTML = '';

  if (currentSettings.autoProfileRules.length === 0) {
    const empty = document.createElement('div');
    empty.className = 'sv-empty-rules';
    empty.textContent = 'Todavía no hay aplicaciones configuradas. Pulsa «+ Añadir app» para crear tu primera regla.';
    svRulesList.appendChild(empty);
    return;
  }

  currentSettings.autoProfileRules.forEach((rule, idx) => {
    const card = document.createElement('div');
    card.className = `sv-rule-card ${rule.enabled === false ? 'inactive' : ''}`;

    const prio = document.createElement('div');
    prio.className = 'sv-rule-prio';
    const upBtn = document.createElement('button');
    upBtn.type = 'button';
    upBtn.className = 'sv-prio-btn';
    upBtn.textContent = '▲';
    upBtn.title = 'Subir prioridad';
    upBtn.disabled = idx === 0;
    upBtn.addEventListener('click', () => {
      const rules = currentSettings.autoProfileRules;
      if (idx <= 0) return;
      [rules[idx - 1], rules[idx]] = [rules[idx], rules[idx - 1]];
      renderAutoProfileRules();
      void saveAutomationNow();
    });
    const downBtn = document.createElement('button');
    downBtn.type = 'button';
    downBtn.className = 'sv-prio-btn';
    downBtn.textContent = '▼';
    downBtn.title = 'Bajar prioridad';
    downBtn.disabled = idx === currentSettings.autoProfileRules.length - 1;
    downBtn.addEventListener('click', () => {
      const rules = currentSettings.autoProfileRules;
      if (idx >= rules.length - 1) return;
      [rules[idx], rules[idx + 1]] = [rules[idx + 1], rules[idx]];
      renderAutoProfileRules();
      void saveAutomationNow();
    });
    prio.appendChild(upBtn);
    prio.appendChild(downBtn);

    const info = document.createElement('div');
    info.className = 'sv-rule-info';
    info.innerHTML = `<strong>${escapeHtml(rule.displayName || prettyAppName(rule.processName))}</strong><span>${escapeHtml(rule.processName)}</span>`;

    const sel = document.createElement('select');
    sel.className = 'studio-select sv-rule-select';
    sel.setAttribute('aria-label', `Perfil para ${rule.displayName || rule.processName}`);
    for (const p of currentSettings.profiles) {
      const opt = document.createElement('option');
      opt.value = p.id;
      opt.textContent = p.name;
      sel.appendChild(opt);
    }
    sel.value = currentSettings.profiles.some((p) => p.id === rule.profileId)
      ? rule.profileId
      : (currentSettings.profiles[0]?.id ?? 'my-voice');
    sel.addEventListener('change', () => {
      currentSettings.autoProfileRules[idx].profileId = sel.value;
      void saveAutomationNow();
    });

    const sw = document.createElement('button');
    sw.type = 'button';
    sw.className = 'ios-switch';
    sw.setAttribute('role', 'switch');
    sw.setAttribute('aria-checked', String(rule.enabled !== false));
    sw.title = rule.enabled !== false ? 'Desactivar esta app' : 'Activar esta app';
    sw.addEventListener('click', () => {
      const next = !(rule.enabled !== false);
      currentSettings.autoProfileRules[idx].enabled = next;
      renderAutoProfileRules();
      void saveAutomationNow();
    });

    const del = document.createElement('button');
    del.type = 'button';
    del.className = 'hk-icon-btn';
    del.textContent = '×';
    del.title = `Quitar ${rule.displayName || rule.processName}`;
    del.addEventListener('click', () => {
      currentSettings.autoProfileRules.splice(idx, 1);
      renderAutoProfileRules();
      renderQuickAppChips();
      void saveAutomationNow();
    });

    card.appendChild(prio);
    card.appendChild(info);
    card.appendChild(sel);
    card.appendChild(sw);
    card.appendChild(del);
    svRulesList.appendChild(card);
  });
}

function addAutoProfileRule(displayName: string, rawExe: string) {
  let exe = rawExe.trim();
  if (!exe) return;
  if (!exe.toLowerCase().endsWith('.exe')) exe = `${exe}.exe`;
  normalizeRules();
  const exists = currentSettings.autoProfileRules.some(
    (r) => r.processName.toLowerCase() === exe.toLowerCase()
  );
  if (exists) {
    showUpdateToast('Ya está en la lista', `${exe} ya tiene una regla configurada`, false, 2200);
    return;
  }
  const lower = exe.toLowerCase();
  const defaultProfId = lower.includes('discord')
    ? 'discord'
    : lower.includes('zoom') || lower.includes('teams')
      ? 'meeting'
      : currentSettings.activePreset !== 'custom'
        ? currentSettings.activePreset
        : (currentSettings.profiles[0]?.id ?? 'my-voice');
  const validProf = currentSettings.profiles.some((p) => p.id === defaultProfId)
    ? defaultProfId
    : (currentSettings.profiles[0]?.id ?? 'my-voice');

  currentSettings.autoProfileRules.push({
    processName: exe,
    displayName: displayName.trim() || prettyAppName(exe),
    profileId: validProf,
    enabled: true,
  });
  renderAutoProfileRules();
  renderQuickAppChips();
  void saveAutomationNow();
}

function renderQuickAppChips() {
  normalizeRules();
  svQuickApps.innerHTML = '';
  for (const app of QUICK_APPS) {
    const added = currentSettings.autoProfileRules.some(
      (r) => r.processName.toLowerCase() === app.exe.toLowerCase()
    );
    const chip = document.createElement('button');
    chip.type = 'button';
    chip.className = 'sv-app-chip';
    chip.textContent = added ? `✓ ${app.name}` : `+ ${app.name}`;
    chip.disabled = added;
    chip.addEventListener('click', () => addAutoProfileRule(app.name, app.exe));
    svQuickApps.appendChild(chip);
  }
}

async function scanRunningAppsForPicker() {
  svRunningApps.innerHTML = '<span class="sv-row-sub">Escaneando aplicaciones abiertas...</span>';
  try {
    const list = await invoke<string[]>('list_running_apps');
    svRunningApps.innerHTML = '';
    if (list.length === 0) {
      svRunningApps.innerHTML = '<span class="sv-row-sub">No se detectaron otras apps.</span>';
      return;
    }
    for (const exe of list) {
      const added = currentSettings.autoProfileRules.some(
        (r) => r.processName.toLowerCase() === exe.toLowerCase()
      );
      const chip = document.createElement('button');
      chip.type = 'button';
      chip.className = 'sv-app-chip';
      chip.textContent = added ? `✓ ${exe}` : `+ ${exe}`;
      chip.disabled = added;
      chip.addEventListener('click', () => {
        addAutoProfileRule(prettyAppName(exe), exe);
        void scanRunningAppsForPicker();
      });
      svRunningApps.appendChild(chip);
    }
  } catch {
    svRunningApps.innerHTML = '<span class="sv-row-sub">No se pudo leer la lista de procesos.</span>';
  }
}

function formatKeyEventToShortcut(e: KeyboardEvent): string | null {
  const mods: string[] = [];
  if (e.ctrlKey) mods.push('Ctrl');
  if (e.altKey) mods.push('Alt');
  if (e.shiftKey) mods.push('Shift');

  const pureModKeys = ['Control', 'Alt', 'Shift', 'Meta', 'OS'];
  if (pureModKeys.includes(e.key)) return null;

  let mainKey = '';
  if (/^F([1-9]|1[0-9]|2[0-4])$/.test(e.code)) {
    mainKey = e.code;
  } else if (e.code.startsWith('Key')) {
    mainKey = e.code.slice(3).toUpperCase();
  } else if (e.code.startsWith('Digit')) {
    mainKey = e.code.slice(5);
  } else {
    const map: Record<string, string> = {
      Space: 'Space',
      Enter: 'Enter',
      Tab: 'Tab',
      Insert: 'Insert',
      Home: 'Home',
      End: 'End',
      PageUp: 'PageUp',
      PageDown: 'PageDown',
      ArrowUp: 'ArrowUp',
      ArrowDown: 'ArrowDown',
      ArrowLeft: 'ArrowLeft',
      ArrowRight: 'ArrowRight',
      Pause: 'Pause',
      Minus: 'Minus',
      Equal: 'Equal',
      BracketLeft: 'BracketLeft',
      BracketRight: 'BracketRight',
      Backslash: 'Backslash',
      Semicolon: 'Semicolon',
      Quote: 'Quote',
      Comma: 'Comma',
      Period: 'Period',
      Slash: 'Slash',
      Backquote: 'Backquote',
    };
    mainKey = map[e.code] || '';
  }

  if (!mainKey) return null;
  if (mods.length === 0 && !mainKey.startsWith('F') && !['Pause', 'Insert', 'Home', 'End', 'PageUp', 'PageDown'].includes(mainKey)) {
    // Prevent hijacking plain letters/numbers globally without a modifier
    hkStatusMsg.textContent = 'Usa Ctrl/Alt/Shift junto con una letra, o una tecla de función (F1–F24).';
    return null;
  }
  return [...mods, mainKey].join('+');
}

function startHotkeyRecording(target: string) {
  if (recordingHotkeyTarget === target) {
    stopHotkeyRecording(false);
    return;
  }
  recordingHotkeyTarget = target;
  void invoke('set_hotkeys_active', { active: false });
  btnRecMute.classList.toggle('recording', target === 'mute');
  btnRecProfile.classList.toggle('recording', target === 'profile');
  if (target === 'mute') btnRecMute.textContent = 'Pulsa una tecla...';
  else if (target === 'profile') btnRecProfile.textContent = 'Pulsa una tecla...';
  else renderProfileHotkeysList();
  hkStatusMsg.textContent = 'Grabando atajo… pulsa la tecla o combinación deseada (Esc cancela).';
}

function stopHotkeyRecording(restoreOnly = true) {
  if (!recordingHotkeyTarget) return;
  recordingHotkeyTarget = null;
  renderHotkeyButtons();
  if (!restoreOnly) {
    void invoke('set_hotkeys_active', { active: currentSettings.hotkeysEnabled ?? true });
    hkStatusMsg.textContent = 'Grabación cancelada.';
  }
}

window.addEventListener(
  'keydown',
  (e) => {
    if (!recordingHotkeyTarget) return;
    e.preventDefault();
    e.stopPropagation();

    if (e.key === 'Escape') {
      stopHotkeyRecording(false);
      return;
    }
    if (e.key === 'Backspace' || e.key === 'Delete') {
      if (recordingHotkeyTarget === 'mute') currentSettings.hotkeyMute = '';
      else if (recordingHotkeyTarget === 'profile') currentSettings.hotkeyProfile = '';
      else if (recordingHotkeyTarget.startsWith('profile:')) {
        const pid = recordingHotkeyTarget.slice('profile:'.length);
        if (!currentSettings.profileHotkeys) currentSettings.profileHotkeys = {};
        delete currentSettings.profileHotkeys[pid];
      }
      stopHotkeyRecording(true);
      void saveAutomationNow('Atajo limpiado');
      return;
    }

    const combo = formatKeyEventToShortcut(e);
    if (!combo) return;

    const target = recordingHotkeyTarget;
    recordingHotkeyTarget = null;
    if (target === 'mute') currentSettings.hotkeyMute = combo;
    else if (target === 'profile') currentSettings.hotkeyProfile = combo;
    else if (target.startsWith('profile:')) {
      const pid = target.slice('profile:'.length);
      if (!currentSettings.profileHotkeys) currentSettings.profileHotkeys = {};
      currentSettings.profileHotkeys[pid] = combo;
    }
    renderHotkeyButtons();
    void saveAutomationNow(`Atajo guardado: ${combo}`);
  },
  true
);

function setSettingsTab(tab: string) {
  document.querySelectorAll<HTMLButtonElement>('[data-sv-tab]').forEach((b) => {
    const active = b.dataset.svTab === tab;
    b.classList.toggle('active', active);
    if (active) b.setAttribute('aria-current', 'page');
    else b.removeAttribute('aria-current');
  });
  document.querySelectorAll<HTMLElement>('[data-sv-pane]').forEach((p) => {
    p.classList.toggle('active', p.dataset.svPane === tab);
  });
  if (tab === 'autoprofile') {
    renderAutoProfileRules();
    renderQuickAppChips();
  } else if (tab === 'audio') {
    updateAudioSummary();
  }
}

function openSettingsView(initialTab = 'general') {
  closeProfilesPanel();
  updateAudioSummary();
  renderAutoProfileRules();
  renderQuickAppChips();
  if (settingsCloseTimer) window.clearTimeout(settingsCloseTimer);
  settingsView.classList.remove('closing');
  settingsView.hidden = false;
  btnSettings.setAttribute('aria-expanded', 'true');
  setSettingsTab(initialTab);
  setConsoleInert(true);
  btnSettingsBack.focus();
}

function setConsoleInert(inert: boolean) {
  document.querySelectorAll<HTMLElement>('.topbar, .workspace').forEach((n) => {
    n.inert = inert;
  });
}

function closeSettingsView() {
  if (recordingHotkeyTarget) stopHotkeyRecording(false);
  if (settingsView.hidden) return;
  settingsView.classList.add('closing');
  btnSettings.setAttribute('aria-expanded', 'false');
  setConsoleInert(false);
  btnSettings.focus();
  settingsCloseTimer = window.setTimeout(() => {
    settingsView.hidden = true;
    settingsView.classList.remove('closing');
  }, 180);
}

function savePrefs() {
  applyThemeAndPrefs();
  void invoke('update_preferences', {
    theme: currentSettings.theme,
    guideMode: currentSettings.guideMode,
    closeToTray: currentSettings.closeToTray,
  });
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
      arc.style.strokeDasharray = `${arcLen.toFixed(1)} 207.4`;
      arc.setAttribute('stroke-dashoffset', `${offset.toFixed(1)}`);
    } else {
      arc.setAttribute('stroke-dashoffset', '0');
      arc.style.strokeDasharray = `${(norm * 155.5).toFixed(1)} 207.4`;
    }
  }
  if (cap) {
    const angle = -135 + norm * 270;
    cap.style.transform = `rotate(${angle.toFixed(1)}deg)`;
  }
  if (valEl) {
    valEl.textContent = labelText;
  }
  const slider = cap?.parentElement;
  slider?.setAttribute('aria-valuenow', String(Number(value.toFixed(2))));
  slider?.setAttribute('aria-valuetext', labelText);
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
  const track = el<HTMLDivElement>(`fader-${id}`);
  track.setAttribute('aria-valuenow', String(Number(value.toFixed(1))));
  track.setAttribute('aria-valuetext', `${fmtNum(value, 1)} dB`);
}

function updateToneVisual(x: number, y: number) {
  toneKnob.style.left = `${((x + 1) / 2) * 100}%`;
  toneKnob.style.top = `${((1 - y) / 2) * 100}%`;
  toneReadout.textContent = `${fmtNum(x, 2)} / ${fmtNum(y, 2)}`;
  tonePad.setAttribute(
    'aria-label',
    `Tono: calidez a brillo ${fmtNum(x, 2)}, suave a presencia ${fmtNum(y, 2)}. Usa las flechas.`
  );
}

function applyProfiles(res: ProfilesUpdatePayload) {
  currentSettings.profiles = res.profiles;
  currentSettings.activePreset = res.activePreset;
  const ids = new Set(res.profiles.map((p) => p.id));
  for (const id of Object.keys(currentSettings.profileHotkeys ?? {})) {
    if (!ids.has(id)) delete currentSettings.profileHotkeys![id];
  }
  // Mirror the backend: rules that pointed to a deleted profile are switched off
  for (const rule of currentSettings.autoProfileRules ?? []) {
    if (!ids.has(rule.profileId)) rule.enabled = false;
  }
  if (!ids.has(currentSettings.autoProfileBaseProfile ?? '')) {
    currentSettings.autoProfileBaseProfile = null;
  }
  const active = res.profiles.find((p) => p.id === res.activePreset);
  if (active) {
    const d = currentSettings.dsp;
    currentSettings.dsp = {
      ...active.dsp,
      muted: d.muted,
      busBEnabled: d.busBEnabled,
      busAGainDb: d.busAGainDb,
      busBGainDb: d.busBGainDb,
    };
  }
  renderAllControls();
  renderHotkeyButtons();
  renderAutoBaseSelect();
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
    selBtn.innerHTML = `<span>${escapeHtml(p.name)}</span>${currentSettings.activePreset === p.id ? '<span>✓</span>' : ''}`;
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
    delBtn.setAttribute('aria-label', delBtn.title);
    delBtn.addEventListener('click', async (ev) => {
      ev.stopPropagation();
      if (!delBtn.classList.contains('confirm')) {
        delBtn.classList.add('confirm');
        delBtn.textContent = '¿Borrar?';
        delBtn.setAttribute('aria-label', `Confirmar: eliminar perfil ${p.name}`);
        window.setTimeout(() => {
          delBtn.classList.remove('confirm');
          delBtn.textContent = '×';
          delBtn.setAttribute('aria-label', delBtn.title);
        }, 3000);
        return;
      }
      try {
        applyProfiles(await invoke<ProfilesUpdatePayload>('delete_profile', { presetId: p.id }));
      } catch (err) {
        showUpdateToast('Aviso', String(err), false, 3200);
      }
    });

    row.appendChild(selBtn);
    row.appendChild(delBtn);
    profilesListEl.appendChild(row);
  }
}

function syncSliderVars(slider: HTMLInputElement) {
  slider.style.setProperty('--attr-min', slider.min || '0');
  slider.style.setProperty('--attr-max', slider.max || '100');
  slider.style.setProperty('--control-value', slider.value);
}

function setMixerPolling(enabled: boolean) {
  if (mixerPollTimer) {
    window.clearInterval(mixerPollTimer);
    mixerPollTimer = null;
  }
  if (enabled) {
    void refreshSystemMixer();
    mixerPollTimer = window.setInterval(() => {
      if (
        activeTab === 'mixer' &&
        settingsView.hidden &&
        document.visibilityState === 'visible'
      ) {
        void refreshSystemMixer();
      }
    }, 110);
  }
}

function setText(node: Element, text: string) {
  if (node.textContent !== text) node.textContent = text;
}

function setMuteButton(btn: HTMLButtonElement, muted: boolean) {
  btn.setAttribute('aria-pressed', String(muted));
  setText(btn, muted ? '🔇' : '🔊');
}

function renderMixerSnapshot(snap: MixerSnapshot) {
  setText(mixerMasterDevLabel, snap.deviceName || 'Predeterminado');
  const masterPct = Math.round(snap.masterVolume * 100);
  setMuteButton(btnMixerMasterMute, snap.masterMuted);
  meterMixerMaster.style.width = `${Math.round(snap.masterPeak * 100)}%`;

  if (activeMixerDragId !== '__master__') {
    rngMixerMaster.value = String(masterPct);
    rngMixerMaster.setAttribute('aria-valuetext', `${masterPct} %`);
    syncSliderVars(rngMixerMaster);
    valMixerMaster.textContent = `${masterPct} %`;
  }

  if (snap.sessions.length === 0) {
    if (!mixerSessionsList.querySelector('.mixer-empty')) {
      mixerSessionsList.innerHTML =
        '<div class="mixer-empty">No hay aplicaciones reproduciendo sonido en este dispositivo ahora.<br>Abre música, tu navegador o un juego para controlar su volumen aquí.</div>';
    }
    return;
  }

  const emptyEl = mixerSessionsList.querySelector('.mixer-empty');
  if (emptyEl) emptyEl.remove();

  // Remove stale rows
  const incomingIds = new Set(snap.sessions.map((s) => s.id));
  mixerSessionsList.querySelectorAll<HTMLElement>('.mixer-app-card').forEach((card) => {
    const cid = card.dataset.sessionId;
    if (cid && !incomingIds.has(cid)) {
      card.remove();
    }
  });

  // Upsert rows in exact order without destroying active slider drag elements
  snap.sessions.forEach((sess, index) => {
    let card = Array.from(mixerSessionsList.querySelectorAll<HTMLElement>('.mixer-app-card')).find(
      (el) => el.dataset.sessionId === sess.id
    );
    const pct = Math.round(sess.volume * 100);

    if (!card) {
      card = document.createElement('div');
      card.className = 'mixer-app-card';
      card.dataset.sessionId = sess.id;

      const muteBtn = document.createElement('button');
      muteBtn.type = 'button';
      muteBtn.className = 'mixer-mute-btn';
      muteBtn.title = `Silenciar ${sess.displayName}`;
      muteBtn.setAttribute('aria-label', muteBtn.title);
      muteBtn.addEventListener('click', () => {
        const nextMuted = muteBtn.getAttribute('aria-pressed') !== 'true';
        setMuteButton(muteBtn, nextMuted);
        card!.classList.toggle('muted', nextMuted);
        void invoke('set_app_session_mute', {
          deviceName: selMixerDevice.value || null,
          sessionId: sess.id,
          muted: nextMuted,
        });
      });

      const body = document.createElement('div');
      body.className = 'mixer-chan-body';

      const top = document.createElement('div');
      top.className = 'mixer-chan-top';
      top.innerHTML = `<strong>${escapeHtml(sess.displayName)}</strong><span class="mixer-cat-pill">${escapeHtml(sess.category)}</span><span class="mixer-exe-lbl">${escapeHtml(sess.processName)}</span>`;

      const wrap = document.createElement('div');
      wrap.className = 'mixer-slider-wrap';

      const peakTrack = document.createElement('div');
      peakTrack.className = 'mixer-peak-track';
      peakTrack.setAttribute('aria-hidden', 'true');
      const peakFill = document.createElement('div');
      peakFill.className = 'mixer-peak-fill';
      peakTrack.appendChild(peakFill);

      const slider = document.createElement('input');
      slider.type = 'range';
      slider.min = '0';
      slider.max = '100';
      slider.step = '1';
      slider.className = 'brand-slider';
      slider.setAttribute('aria-label', `Volumen de ${sess.displayName}`);
      slider.addEventListener('pointerdown', () => {
        activeMixerDragId = sess.id;
      });
      const endDrag = () => {
        if (activeMixerDragId === sess.id) activeMixerDragId = null;
      };
      slider.addEventListener('pointerup', endDrag);
      slider.addEventListener('pointercancel', endDrag);
      slider.addEventListener('blur', endDrag);
      slider.addEventListener('input', () => {
        const val = Number(slider.value);
        syncSliderVars(slider);
        slider.setAttribute('aria-valuetext', `${val} %`);
        pctEl.textContent = `${val} %`;
        void invoke('set_app_session_volume', {
          deviceName: selMixerDevice.value || null,
          sessionId: sess.id,
          volume: val / 100,
        });
      });
      slider.addEventListener('dblclick', () => {
        slider.value = '100';
        syncSliderVars(slider);
        slider.setAttribute('aria-valuetext', '100 %');
        pctEl.textContent = '100 %';
        void invoke('set_app_session_volume', {
          deviceName: selMixerDevice.value || null,
          sessionId: sess.id,
          volume: 1.0,
        });
      });

      wrap.appendChild(peakTrack);
      wrap.appendChild(slider);
      body.appendChild(top);
      body.appendChild(wrap);

      const pctEl = document.createElement('span');
      pctEl.className = 'mixer-pct';

      card.appendChild(muteBtn);
      card.appendChild(body);
      card.appendChild(pctEl);
      mixerSessionsList.appendChild(card);
    }

    const currentAtIdx = mixerSessionsList.children[index];
    if (currentAtIdx !== card && activeMixerDragId !== sess.id) {
      mixerSessionsList.insertBefore(card, currentAtIdx || null);
    }

    card.classList.toggle('muted', sess.muted);
    const muteBtn = card.querySelector<HTMLButtonElement>('.mixer-mute-btn')!;
    setMuteButton(muteBtn, sess.muted);

    const peakFill = card.querySelector<HTMLDivElement>('.mixer-peak-fill')!;
    peakFill.style.width = `${Math.round(sess.peak * 100)}%`;

    if (activeMixerDragId !== sess.id) {
      const slider = card.querySelector<HTMLInputElement>('input[type="range"]')!;
      slider.value = String(pct);
      slider.setAttribute('aria-valuetext', `${pct} %`);
      syncSliderVars(slider);
      const pctEl = card.querySelector<HTMLSpanElement>('.mixer-pct')!;
      setText(pctEl, `${pct} %`);
    }
  });
}

async function refreshSystemMixer() {
  if (mixerBusy) return;
  mixerBusy = true;
  try {
    const snap = await invoke<MixerSnapshot>('get_system_mixer', {
      deviceName: selMixerDevice.value || null,
    });
    renderMixerSnapshot(snap);
  } catch (err) {
    mixerSessionsList.innerHTML = `<div class="mixer-empty">${escapeHtml(String(err))}</div>`;
  } finally {
    mixerBusy = false;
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
  btnAbBypass.setAttribute('aria-pressed', String(effectsBypassed));

  btnGateToggle.setAttribute('aria-checked', String(d.gateEnabled));
  btnLimiterToggle.setAttribute('aria-checked', String(d.limiterEnabled));
  btnRnnoiseToggle.setAttribute('aria-checked', String(Boolean(d.rnnoiseEnabled)));
  const rnPct = Math.round((d.rnnoiseAmount ?? 0.85) * 100);
  rngRnnoiseAmount.value = String(rnPct);
  rngRnnoiseAmount.setAttribute('aria-valuetext', `${rnPct} %`);
  syncSliderVars(rngRnnoiseAmount);
  valRnnoiseAmount.textContent = `${rnPct} %`;
  rnnoiseExtra.hidden = !d.rnnoiseEnabled;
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

function selectDevice(sel: HTMLSelectElement, name: string) {
  if (name && !Array.from(sel.options).some((o) => o.value === name)) {
    const opt = document.createElement('option');
    opt.value = name;
    opt.textContent = `${name} (desconectado)`;
    sel.appendChild(opt);
  }
  sel.value = name;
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
  selectDevice(selInput, currentSettings.inputDevice);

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
    selectDevice(sel, current);
  };

  fillOut(selMainOut, true, currentSettings.mainOutputDevice);
  fillOut(selMonOut, false, currentSettings.monitorOutputDevice);

  // Mirror physical outputs to System Mixer device selector
  const prevMixerDev = selMixerDevice.value || localStorage.getItem(MIXER_DEVICE_KEY) || '';
  selMixerDevice.innerHTML = '';
  const defMix = document.createElement('option');
  defMix.value = 'default';
  defMix.textContent = 'Salida principal de Windows';
  selMixerDevice.appendChild(defMix);
  for (const d of devices.outputs) {
    if (!d.isVirtual) {
      const opt = document.createElement('option');
      opt.value = d.name;
      opt.textContent = d.name;
      selMixerDevice.appendChild(opt);
    }
  }
  selMixerDevice.value = Array.from(selMixerDevice.options).some((o) => o.value === prevMixerDev)
    ? prevMixerDev
    : 'default';

  // Keep onboarding wizard selects mirrored
  onbInput.innerHTML = selInput.innerHTML;
  onbInput.value = selInput.value;
  onbMonOut.innerHTML = selMonOut.innerHTML;
  onbMonOut.value = selMonOut.value;
  onbMainOut.innerHTML = selMainOut.innerHTML;
  onbMainOut.value = selMainOut.value;
}

function renderOnboardingProfiles() {
  onbProfilesGrid.innerHTML = '';
  const list = currentSettings.profiles.slice(0, 4);
  for (const p of list) {
    const card = document.createElement('button');
    card.type = 'button';
    card.className = `onb-profile-card ${currentSettings.activePreset === p.id ? 'active' : ''}`;
    card.innerHTML = `<strong>${escapeHtml(p.name)}</strong><span>${escapeHtml(p.subtitle)}</span>`;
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
  setConsoleInert(true);
  btnOnbNext.focus();
}

function finishOnboarding() {
  currentSettings.onboardingCompleted = true;
  void invoke('complete_onboarding');
  onboardingOverlay.classList.add('closing');
  setConsoleInert(false);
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
    updateAudioSummary();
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

    wrap.tabIndex = 0;
    wrap.setAttribute('role', 'slider');
    wrap.setAttribute(
      'aria-label',
      wrap.parentElement?.querySelector('.knob-label')?.textContent ?? key
    );
    wrap.setAttribute('aria-valuemin', String(min));
    wrap.setAttribute('aria-valuemax', String(max));
    wrap.setAttribute('aria-valuenow', String(Number(getters[key]().toFixed(2))));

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
      wrap.setAttribute('aria-valuenow', String(Number(next.toFixed(2))));
      renderAllControls();
      pushDspLive();
    });
    wrap.addEventListener('lostpointercapture', () => { dragging = false; });
    wrap.addEventListener(
      'wheel',
      (ev) => {
        ev.preventDefault();
        const step = (max - min) * 0.03 * (ev.deltaY < 0 ? 1 : -1);
        const next = Math.max(min, Math.min(max, getters[key]() + step));
        setters[key](next);
        wrap.setAttribute('aria-valuenow', String(Number(next.toFixed(2))));
        renderAllControls();
        pushDspLive();
      },
      { passive: false }
    );
    wrap.addEventListener('dblclick', () => {
      setters[key](defVal);
      wrap.setAttribute('aria-valuenow', String(defVal));
      renderAllControls();
      pushDspLive();
    });
    wrap.addEventListener('keydown', (ev) => {
      const step = (max - min) * 0.03;
      if (ev.key === 'ArrowUp' || ev.key === 'ArrowRight') {
        ev.preventDefault();
        const next = Math.max(min, Math.min(max, getters[key]() + step));
        setters[key](next);
        wrap.setAttribute('aria-valuenow', String(Number(next.toFixed(2))));
        renderAllControls();
        pushDspLive();
      } else if (ev.key === 'ArrowDown' || ev.key === 'ArrowLeft') {
        ev.preventDefault();
        const next = Math.max(min, Math.min(max, getters[key]() - step));
        setters[key](next);
        wrap.setAttribute('aria-valuenow', String(Number(next.toFixed(2))));
        renderAllControls();
        pushDspLive();
      } else if (ev.key === 'Home' || ev.key === '0') {
        ev.preventDefault();
        setters[key](defVal);
        wrap.setAttribute('aria-valuenow', String(defVal));
        renderAllControls();
        pushDspLive();
      }
    });
  });
}

function wireVerticalFader(trackId: string, getVal: () => number, setVal: (v: number) => void) {
  const track = el<HTMLDivElement>(trackId);
  const min = parseFloat(track.dataset.min!);
  const max = parseFloat(track.dataset.max!);
  const defVal = parseFloat(track.dataset.default!);
  let dragging = false;

  track.tabIndex = 0;
  track.setAttribute('role', 'slider');
  track.setAttribute('aria-label', track.dataset.guideTitle ?? trackId);
  track.setAttribute('aria-orientation', 'vertical');
  track.setAttribute('aria-valuemin', String(min));
  track.setAttribute('aria-valuemax', String(max));
  track.setAttribute('aria-valuenow', String(Number(getVal().toFixed(1))));

  const updateY = (clientY: number) => {
    const rect = track.getBoundingClientRect();
    const norm = Math.max(0, Math.min(1, 1 - (clientY - rect.top) / rect.height));
    const next = min + norm * (max - min);
    setVal(next);
    track.setAttribute('aria-valuenow', String(Number(next.toFixed(1))));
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
  track.addEventListener('lostpointercapture', () => { dragging = false; });
  track.addEventListener(
    'wheel',
    (ev) => {
      ev.preventDefault();
      const next = Math.max(min, Math.min(max, getVal() + (ev.deltaY < 0 ? 0.5 : -0.5)));
      setVal(next);
      track.setAttribute('aria-valuenow', String(Number(next.toFixed(1))));
      renderAllControls();
      pushDspLive();
    },
    { passive: false }
  );
  track.addEventListener('dblclick', () => {
    setVal(defVal);
    track.setAttribute('aria-valuenow', String(defVal));
    renderAllControls();
    pushDspLive();
  });
  track.addEventListener('keydown', (ev) => {
    if (ev.key === 'ArrowUp' || ev.key === 'ArrowRight') {
      ev.preventDefault();
      const next = Math.max(min, Math.min(max, getVal() + 0.5));
      setVal(next);
      track.setAttribute('aria-valuenow', String(Number(next.toFixed(1))));
      renderAllControls();
      pushDspLive();
    } else if (ev.key === 'ArrowDown' || ev.key === 'ArrowLeft') {
      ev.preventDefault();
      const next = Math.max(min, Math.min(max, getVal() - 0.5));
      setVal(next);
      track.setAttribute('aria-valuenow', String(Number(next.toFixed(1))));
      renderAllControls();
      pushDspLive();
    } else if (ev.key === 'Home' || ev.key === '0') {
      ev.preventDefault();
      setVal(defVal);
      track.setAttribute('aria-valuenow', String(defVal));
      renderAllControls();
      pushDspLive();
    }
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
  toastCloseTimer = window.setTimeout(() => {
    updateToast.hidden = true;
    updateToast.classList.remove('closing');
  }, 200);
}

function showUpdateToast(title: string, sub: string, hasUpdate: boolean, autoHideMs?: number) {
  if (toastHideTimer) {
    window.clearTimeout(toastHideTimer);
    toastHideTimer = null;
  }
  if (toastCloseTimer) window.clearTimeout(toastCloseTimer);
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
      // Background checks don't nag again about a version the user already dismissed
      if (manual || res.latestVersion !== dismissedUpdate) {
        showUpdateToast(
          `Nueva versión v${res.latestVersion}`,
          'Hay mejoras listas para Kora Mic',
          true
        );
      }
    } else {
      pendingUpdate = null;
      updateStatusInline.textContent = `Al día · v${res.currentVersion}`;
      if (manual) {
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
  el('btn-win-close').addEventListener('click', () => void invoke('handle_close_action'));
  btnResetClip.addEventListener('click', () => void invoke('reset_clip'));

  // Profile Dropdown
  btnProfiles.addEventListener('click', (ev) => {
    ev.stopPropagation();
    const opening = profilesDropdown.hidden;
    profilesDropdown.hidden = !opening;
    btnProfiles.setAttribute('aria-expanded', String(opening));
    if (opening) inputProfileName.focus();
  });

  formNewProfile.addEventListener('submit', async (ev) => {
    ev.preventDefault();
    const name = inputProfileName.value.trim();
    if (!name) return;
    applyProfiles(await invoke<ProfilesUpdatePayload>('create_profile', { name }));
    inputProfileName.value = '';
  });

  btnResetProfiles.addEventListener('click', async () => {
    applyProfiles(await invoke<ProfilesUpdatePayload>('reset_default_profiles'));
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
      applyProfiles(await invoke<ProfilesUpdatePayload>('import_profile_json', { rawJson }));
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

  // Full-Window Settings View
  btnSettings.addEventListener('click', () => openSettingsView('general'));
  btnSettingsBack.addEventListener('click', () => closeSettingsView());
  btnSvClose.addEventListener('click', () => closeSettingsView());
  btnSvMin.addEventListener('click', () => void invoke('window_minimize'));

  document.querySelectorAll<HTMLButtonElement>('[data-sv-tab]').forEach((tabBtn) => {
    tabBtn.addEventListener('click', () => {
      if (recordingHotkeyTarget) stopHotkeyRecording(false);
      setSettingsTab(tabBtn.dataset.svTab || 'general');
    });
  });

  document.addEventListener('click', (ev) => {
    const target = ev.target as Node;
    if (!profilesDropdown.hidden && !profilesDropdown.contains(target) && !btnProfiles.contains(target)) {
      closeProfilesPanel();
    }
  });

  btnThemeLight.addEventListener('click', () => { currentSettings.theme = 'light'; savePrefs(); });
  btnThemeDark.addEventListener('click', () => { currentSettings.theme = 'dark'; savePrefs(); });
  document.querySelectorAll<HTMLButtonElement>('[data-win-size]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const next = (btn.dataset.winSize || 'normal') as 'compact' | 'normal' | 'large';
      currentSettings.windowSize = next;
      applyThemeAndPrefs();
      void invoke('set_window_size', { windowSize: next });
      requestAnimationFrame(positionTabIndicator);
    });
  });
  swGuide.addEventListener('click', () => { currentSettings.guideMode = !currentSettings.guideMode; savePrefs(); });
  swCloseTray.addEventListener('click', () => { currentSettings.closeToTray = !currentSettings.closeToTray; savePrefs(); });
  swStartup.addEventListener('click', async () => {
    const next = swStartup.getAttribute('aria-checked') !== 'true';
    try {
      const actual = await invoke<boolean>('set_start_with_windows', { enabled: next });
      swStartup.setAttribute('aria-checked', String(actual));
      showUpdateToast(actual ? 'Inicio con Windows activado' : 'Inicio con Windows desactivado', 'Registro de usuario actualizado', false, 2000);
    } catch (err) {
      showUpdateToast('Aviso', String(err), false, 3200);
    }
  });

  swHotkeys.addEventListener('click', () => {
    currentSettings.hotkeysEnabled = !(currentSettings.hotkeysEnabled ?? true);
    applyThemeAndPrefs();
    void saveAutomationNow(currentSettings.hotkeysEnabled ? 'Atajos globales activados' : 'Atajos globales desactivados');
  });
  btnRecMute.addEventListener('click', () => startHotkeyRecording('mute'));
  btnRecProfile.addEventListener('click', () => startHotkeyRecording('profile'));
  btnClearMute.addEventListener('click', () => {
    currentSettings.hotkeyMute = '';
    renderHotkeyButtons();
    void saveAutomationNow('Atajo de silencio limpiado');
  });
  btnClearProfile.addEventListener('click', () => {
    currentSettings.hotkeyProfile = '';
    renderHotkeyButtons();
    void saveAutomationNow('Atajo de perfil limpiado');
  });
  btnResetHotkeys.addEventListener('click', () => {
    currentSettings.hotkeyMute = 'Ctrl+Shift+M';
    currentSettings.hotkeyProfile = 'Ctrl+Shift+P';
    renderHotkeyButtons();
    void saveAutomationNow('Atajos restaurados');
  });

  swAutoProfile.addEventListener('click', () => {
    currentSettings.autoProfileEnabled = !currentSettings.autoProfileEnabled;
    applyThemeAndPrefs();
    void saveAutomationNow(
      currentSettings.autoProfileEnabled
        ? 'Cambio automático activado'
        : 'Cambio automático desactivado'
    );
  });
  swAutoRevert.addEventListener('click', () => {
    currentSettings.autoProfileRevert = !(currentSettings.autoProfileRevert ?? true);
    applyThemeAndPrefs();
    void saveAutomationNow();
  });
  selAutoBase.addEventListener('change', () => {
    currentSettings.autoProfileBaseProfile = selAutoBase.value || null;
    void saveAutomationNow();
  });

  btnToggleAddApp.addEventListener('click', () => {
    const opening = svAddAppPanel.hidden;
    svAddAppPanel.hidden = !opening;
    if (opening) {
      renderQuickAppChips();
      void scanRunningAppsForPicker();
    }
  });
  btnCloseAddApp.addEventListener('click', () => { svAddAppPanel.hidden = true; });
  btnRescanApps.addEventListener('click', () => void scanRunningAppsForPicker());
  formAddCustomApp.addEventListener('submit', (ev) => {
    ev.preventDefault();
    const name = inputCustomAppName.value.trim();
    const exe = inputCustomAppExe.value.trim();
    if (!exe) return;
    addAutoProfileRule(name || prettyAppName(exe), exe);
    inputCustomAppName.value = '';
    inputCustomAppExe.value = '';
  });

  btnRerunOnboarding.addEventListener('click', () => {
    closeSettingsView();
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
    try {
      const status = await invoke<string>('set_monitor_enabled', {
        monitorOutputDevice: selMonOut.value,
        monitorEnabled: currentSettings.monitorEnabled,
      });
      engineLiveLabel.textContent = status;
    } catch (err) {
      engineLiveLabel.textContent = `Aviso: ${String(err)}`;
    }
  });

  btnRefreshDev.addEventListener('click', async () => {
    const devs = await invoke<DeviceList>('refresh_devices');
    populateDeviceSelects(devs);
    updateAudioSummary();
    showUpdateToast('Dispositivos actualizados', `${devs.inputs.length} entradas · ${devs.outputs.length} salidas`, false, 2200);
  });
  btnSoundPanel.addEventListener('click', () => {
    void invoke('open_windows_sound_panel');
  });
  btnOpenConfigDir.addEventListener('click', () => {
    void invoke('open_config_folder');
  });
  btnQuitApp.addEventListener('click', () => void invoke('quit_app'));

  // Updater controls
  btnCheckUpdates.addEventListener('click', () => void runUpdateCheck(true));
  btnDismissUpdate.addEventListener('click', () => {
    if (!btnInstallUpdate.hidden && pendingUpdate) dismissedUpdate = pendingUpdate.latestVersion;
    hideUpdateToast();
  });
  btnInstallUpdate.addEventListener('click', async () => {
    if (!pendingUpdate) return;
    btnInstallUpdate.disabled = true;
    btnInstallUpdate.textContent = 'Actualizando...';
    updateToastSub.textContent = 'Descargando e instalando nueva versión...';
    try {
      await invoke('install_update', {
        downloadUrl: pendingUpdate.downloadUrl,
        sha256: pendingUpdate.sha256,
        releaseUrl: pendingUpdate.releaseUrl,
      });
      // Still running: the release page was opened instead of updating in place
      btnInstallUpdate.disabled = false;
      btnInstallUpdate.textContent = 'Actualizar';
      updateToastSub.textContent = 'Descárgala desde la página que se ha abierto';
    } catch (err) {
      btnInstallUpdate.disabled = false;
      btnInstallUpdate.textContent = 'Actualizar';
      updateToastSub.textContent = `Error: ${String(err)}`;
    }
  });

  // Tabs (accessible tablist with ArrowLeft/ArrowRight/Home/End)
  const tabBtns = Array.from(document.querySelectorAll<HTMLButtonElement>('.tab-btn'));
  const activateTab = (tab: HTMLButtonElement, focusTab = false) => {
    const target = tab.dataset.tab!;
    activeTab = target;
    tabBtns.forEach((t) => {
      const active = t === tab;
      t.classList.toggle('active', active);
      t.setAttribute('aria-selected', String(active));
      t.tabIndex = active ? 0 : -1;
    });
    document.querySelectorAll<HTMLElement>('.tab-pane').forEach((pane) => {
      const show = pane.id === `panel-${target}`;
      pane.classList.toggle('active', show);
      pane.hidden = !show;
    });
    if (focusTab) tab.focus();
    positionTabIndicator();
    setMixerPolling(target === 'mixer');
  };
  tabBtns.forEach((tab, idx) => {
    tab.addEventListener('click', () => activateTab(tab));
    tab.addEventListener('keydown', (ev) => {
      let nextIdx = -1;
      if (ev.key === 'ArrowRight') nextIdx = (idx + 1) % tabBtns.length;
      else if (ev.key === 'ArrowLeft') nextIdx = (idx - 1 + tabBtns.length) % tabBtns.length;
      else if (ev.key === 'Home') nextIdx = 0;
      else if (ev.key === 'End') nextIdx = tabBtns.length - 1;
      if (nextIdx >= 0) {
        ev.preventDefault();
        activateTab(tabBtns[nextIdx], true);
      }
    });
  });

  // System Mixer controls
  selMixerDevice.addEventListener('change', () => {
    localStorage.setItem(MIXER_DEVICE_KEY, selMixerDevice.value);
    void refreshSystemMixer();
  });
  btnMixerReset.addEventListener('click', async () => {
    try {
      const snap = await invoke<MixerSnapshot>('reset_mixer_volumes', {
        deviceName: selMixerDevice.value || null,
      });
      renderMixerSnapshot(snap);
      showUpdateToast('Volúmenes restablecidos', 'Todas las apps al 100 %', false, 2000);
    } catch (err) {
      showUpdateToast('Aviso', String(err), false, 3000);
    }
  });
  btnMixerRouting.addEventListener('click', () => {
    void invoke('open_windows_app_routing');
  });
  btnMixerMasterMute.addEventListener('click', () => {
    const nextMuted = btnMixerMasterMute.getAttribute('aria-pressed') !== 'true';
    setMuteButton(btnMixerMasterMute, nextMuted);
    void invoke('set_master_output_volume', {
      deviceName: selMixerDevice.value || null,
      volume: null,
      muted: nextMuted,
    });
  });
  rngMixerMaster.addEventListener('pointerdown', () => { activeMixerDragId = '__master__'; });
  const endMasterDrag = () => {
    if (activeMixerDragId === '__master__') activeMixerDragId = null;
  };
  rngMixerMaster.addEventListener('pointerup', endMasterDrag);
  rngMixerMaster.addEventListener('pointercancel', endMasterDrag);
  rngMixerMaster.addEventListener('blur', endMasterDrag);
  rngMixerMaster.addEventListener('input', () => {
    const val = Number(rngMixerMaster.value);
    syncSliderVars(rngMixerMaster);
    rngMixerMaster.setAttribute('aria-valuetext', `${val} %`);
    valMixerMaster.textContent = `${val} %`;
    void invoke('set_master_output_volume', {
      deviceName: selMixerDevice.value || null,
      volume: val / 100,
      muted: null,
    });
  });

  // Vocal precision tools: Auto-ajustar, Probar 5 s, Original A/B
  btnAutoCalibrate.addEventListener('click', async () => {
    if (btnAutoCalibrate.disabled) return;
    btnAutoCalibrate.disabled = true;
    btnAutoCalibrate.classList.add('busy');
    btnAutoCalibrate.textContent = 'Midiendo 4 s…';
    showUpdateToast('Auto-ajuste en curso', 'Habla a tu volumen normal durante 4 segundos', false, 3800);
    try {
      const resp = await invoke<CalibrateVoiceResponse>('calibrate_voice');
      currentSettings.dsp = resp.dsp;
      currentSettings.activePreset = 'custom';
      renderAllControls();
      showUpdateToast(
        'Voz calibrada',
        `Ganancia ${fmtSigned(resp.result.gainDb)} dB · Umbral ${resp.result.gateThresholdDb.toFixed(0)} dB`,
        false,
        3600
      );
    } catch (err) {
      showUpdateToast('Calibración cancelada', String(err), false, 3600);
    } finally {
      btnAutoCalibrate.disabled = false;
      btnAutoCalibrate.classList.remove('busy');
      btnAutoCalibrate.textContent = 'Auto-ajustar';
    }
  });

  btnVoiceTest.addEventListener('click', () => {
    invoke('start_voice_test').catch((err) =>
      showUpdateToast('Prueba no disponible', String(err), false, 3200)
    );
  });

  btnAbBypass.addEventListener('click', () => {
    effectsBypassed = !effectsBypassed;
    btnAbBypass.setAttribute('aria-pressed', String(effectsBypassed));
    void invoke('set_effects_bypass', { bypass: effectsBypassed });
    showUpdateToast(
      effectsBypassed ? 'Original sin efectos' : 'Procesado activo',
      effectsBypassed ? 'Comparando tu voz sin procesar' : 'Todos tus ajustes aplicados',
      false,
      1800
    );
  });

  // Routing & Processing Toggles
  btnBusA.addEventListener('click', async () => {
    currentSettings.monitorEnabled = !currentSettings.monitorEnabled;
    renderAllControls();
    try {
      const status = await invoke<string>('set_monitor_enabled', {
        monitorOutputDevice: selMonOut.value,
        monitorEnabled: currentSettings.monitorEnabled,
      });
      engineLiveLabel.textContent = status;
    } catch (err) {
      engineLiveLabel.textContent = `Aviso: ${String(err)}`;
    }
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
  rngRnnoiseAmount.addEventListener('input', () => {
    const pct = Number(rngRnnoiseAmount.value);
    currentSettings.dsp.rnnoiseAmount = Math.max(0, Math.min(1, pct / 100));
    syncSliderVars(rngRnnoiseAmount);
    rngRnnoiseAmount.setAttribute('aria-valuetext', `${pct} %`);
    valRnnoiseAmount.textContent = `${pct} %`;
    pushDspLive();
  });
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
  tonePad.addEventListener('lostpointercapture', () => { draggingPad = false; });
  tonePad.addEventListener('dblclick', () => {
    currentSettings.dsp.toneX = 0;
    currentSettings.dsp.toneY = 0;
    updateToneVisual(0, 0);
    pushDspLive();
  });
  tonePad.addEventListener('keydown', (ev) => {
    const step = 0.08;
    let moved = false;
    if (ev.key === 'ArrowLeft') { currentSettings.dsp.toneX = Math.max(-1, currentSettings.dsp.toneX - step); moved = true; }
    else if (ev.key === 'ArrowRight') { currentSettings.dsp.toneX = Math.min(1, currentSettings.dsp.toneX + step); moved = true; }
    else if (ev.key === 'ArrowUp') { currentSettings.dsp.toneY = Math.min(1, currentSettings.dsp.toneY + step); moved = true; }
    else if (ev.key === 'ArrowDown') { currentSettings.dsp.toneY = Math.max(-1, currentSettings.dsp.toneY - step); moved = true; }
    else if (ev.key === 'Home' || ev.key === '0') { currentSettings.dsp.toneX = 0; currentSettings.dsp.toneY = 0; moved = true; }
    if (moved) {
      ev.preventDefault();
      updateToneVisual(currentSettings.dsp.toneX, currentSettings.dsp.toneY);
      pushDspLive();
    }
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
  svSidebarVersion.textContent = `v${initial.appVersion}`;

  applyThemeAndPrefs();
  populateDeviceSelects(initial.devices);
  renderAllControls();
  wireEvents();
  requestAnimationFrame(positionTabIndicator);

  void invoke<boolean>('get_start_with_windows')
    .then((on) => swStartup.setAttribute('aria-checked', String(on)))
    .catch(() => {});

  // If recreated from tray, reveal smoothly ONLY after theme & controls are painted (zero white flash)
  if (new URLSearchParams(window.location.search).get('wake') === '1') {
    const frame = document.querySelector<HTMLElement>('.app-frame');
    if (frame) {
      frame.classList.remove('waking');
      void frame.offsetWidth;
      frame.classList.add('waking');
    }
    requestAnimationFrame(() => {
      requestAnimationFrame(() => {
        void invoke('reveal_main_window');
      });
    });
  }

  if (!currentSettings.onboardingCompleted) {
    openOnboarding();
  }

  await listen('window-wake', () => {
    const frame = document.querySelector<HTMLElement>('.app-frame');
    if (frame) {
      frame.classList.remove('waking');
      void frame.offsetWidth;
      frame.classList.add('waking');
    }
    requestAnimationFrame(positionTabIndicator);
  });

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
    const vtState = m.voiceTestState ?? 'idle';
    const vtProg = Math.round((m.voiceTestProgress ?? 0) * 100);
    btnVoiceTest.classList.toggle('recording', vtState === 'recording');
    btnVoiceTest.classList.toggle('playing', vtState === 'playing');
    btnVoiceTest.setAttribute('aria-pressed', String(vtState !== 'idle'));
    if (vtState === 'recording') {
      lblVoiceTest.textContent = `Grabando ${vtProg}%`;
    } else if (vtState === 'playing') {
      lblVoiceTest.textContent = `Escuchando ${vtProg}%`;
    } else {
      lblVoiceTest.textContent = 'Probar 5 s';
    }
    if (typeof m.bypassEffects === 'boolean' && m.bypassEffects !== effectsBypassed) {
      effectsBypassed = m.bypassEffects;
      btnAbBypass.setAttribute('aria-pressed', String(effectsBypassed));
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

  const wake = new URLSearchParams(window.location.search).get('wake') === '1';
  if (wake || initial.devices.inputs.length === 0) {
    populateDeviceSelects(await invoke<DeviceList>('refresh_devices'));
  }
}

void bootstrap();
