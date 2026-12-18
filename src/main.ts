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
  compAmount: number;
  driveAmount: number;
  bassBody: number;
  radioMode: boolean;
  limiterEnabled: boolean;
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

const el = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

const brandIcon = el<HTMLImageElement>('brand-icon');
const engineStatus = el<HTMLParagraphElement>('engine-status');
const btnTray = el<HTMLButtonElement>('btn-tray');
const zoneBadge = el<HTMLSpanElement>('zone-badge');
const dbReadout = el<HTMLSpanElement>('db-readout');
const btnResetClip = el<HTMLButtonElement>('btn-reset-clip');
const meterFill = el<HTMLDivElement>('meter-fill');
const meterPeak = el<HTMLDivElement>('meter-peak');
const meterTrack = document.querySelector('.meter-track') as HTMLDivElement;
const gatePill = el<HTMLSpanElement>('gate-pill');
const grPill = el<HTMLSpanElement>('gr-pill');
const presetsContainer = el<HTMLDivElement>('presets-container');

const btnMute = el<HTMLButtonElement>('btn-mute');
const btnMonitor = el<HTMLButtonElement>('btn-monitor');
const btnMono = el<HTMLButtonElement>('btn-mono');

const sliderGain = el<HTMLInputElement>('slider-gain');
const outGain = el<HTMLOutputElement>('out-gain');
const tonePad = el<HTMLDivElement>('tone-pad');
const toneKnob = el<HTMLDivElement>('tone-knob');
const toneReadout = el<HTMLSpanElement>('tone-readout');

const selInput = el<HTMLSelectElement>('sel-input');
const selMainOut = el<HTMLSelectElement>('sel-main-out');
const selMonOut = el<HTMLSelectElement>('sel-mon-out');
const btnRefreshDev = el<HTMLButtonElement>('btn-refresh-dev');

const chkGate = el<HTMLInputElement>('chk-gate');
const sliderGate = el<HTMLInputElement>('slider-gate');
const outGate = el<HTMLOutputElement>('out-gate');
const sliderComp = el<HTMLInputElement>('slider-comp');
const outComp = el<HTMLOutputElement>('out-comp');
const chkLowcut = el<HTMLInputElement>('chk-lowcut');
const chkLimiter = el<HTMLInputElement>('chk-limiter');

const sliderDrive = el<HTMLInputElement>('slider-drive');
const outDrive = el<HTMLOutputElement>('out-drive');
const sliderBass = el<HTMLInputElement>('slider-bass');
const outBass = el<HTMLOutputElement>('out-bass');
const chkRadio = el<HTMLInputElement>('chk-radio');
const iconPicker = el<HTMLDivElement>('icon-picker');

let currentSettings: AppSettings;
let presetsList: PresetDef[] = [];
let iconsList: IconOptionInfo[] = [];

const ZONE_LABELS: Record<MeterSnapshot['zone'], string> = {
  silent: 'Silencio',
  low: 'Bajo',
  optimal: 'Óptimo',
  hot: 'Fuerte',
  clip: '¡Saturando!',
};

function dbToPct(db: number): number {
  const clamped = Math.max(-60, Math.min(0, db));
  return ((clamped + 60) / 60) * 100;
}

function updateToneVisual(x: number, y: number) {
  const leftPct = ((x + 1) / 2) * 100;
  const topPct = ((1 - y) / 2) * 100;
  toneKnob.style.left = `${leftPct}%`;
  toneKnob.style.top = `${topPct}%`;
  const xLabel = x < -0.05 ? 'Cálido' : x > 0.05 ? 'Brillante' : 'Neutro';
  const yLabel = y > 0.05 ? 'Presencia' : y < -0.05 ? 'Suave' : 'Centro';
  toneReadout.textContent = `${xLabel} ${x >= 0 ? '+' : ''}${x.toFixed(2)} · ${yLabel} ${y >= 0 ? '+' : ''}${y.toFixed(2)}`;
}

function renderDspControls() {
  const d = currentSettings.dsp;
  btnMute.setAttribute('aria-pressed', String(d.muted));
  btnMonitor.setAttribute('aria-pressed', String(currentSettings.monitorEnabled));
  btnMono.setAttribute('aria-pressed', String(d.mono));

  sliderGain.value = d.gainDb.toFixed(1);
  outGain.textContent = `${d.gainDb >= 0 ? '+' : ''}${d.gainDb.toFixed(1)} dB`;

  updateToneVisual(d.toneX, d.toneY);

  chkGate.checked = d.gateEnabled;
  sliderGate.value = String(Math.round(d.gateThresholdDb));
  outGate.textContent = `${Math.round(d.gateThresholdDb)} dB`;

  sliderComp.value = String(d.compAmount);
  outComp.textContent = `${Math.round(d.compAmount * 100)}%`;

  chkLowcut.checked = d.lowCut;
  chkLimiter.checked = d.limiterEnabled;

  sliderDrive.value = String(d.driveAmount);
  outDrive.textContent = `${Math.round(d.driveAmount * 100)}%`;

  sliderBass.value = String(d.bassBody);
  outBass.textContent = `${Math.round(d.bassBody * 100)}%`;

  chkRadio.checked = d.radioMode;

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
      const updatedDsp = await invoke<DspParams>('apply_preset', { presetId: p.id });
      currentSettings.dsp = updatedDsp;
      currentSettings.activePreset = p.id;
      renderDspControls();
    });
    presetsContainer.appendChild(btn);
  }
}

function renderIconPicker() {
  brandIcon.src = `/icons/${currentSettings.iconOption}.png`;
  iconPicker.innerHTML = '';
  for (const opt of iconsList) {
    const card = document.createElement('button');
    card.type = 'button';
    card.className = `icon-card ${currentSettings.iconOption === opt.id ? 'active' : ''}`;
    card.innerHTML = `
      <img src="/icons/${opt.id}.png" alt="${opt.name}" />
      <span>
        <span class="icon-card-title">${opt.name}</span>
        <span class="icon-card-sub">${opt.subtitle}</span>
      </span>
    `;
    card.addEventListener('click', async () => {
      await invoke('set_app_icon', { optionId: opt.id });
      currentSettings.iconOption = opt.id;
      renderIconPicker();
    });
    iconPicker.appendChild(card);
  }
}

function populateDeviceSelects(devices: DeviceList) {
  selInput.innerHTML = '';
  const defInOpt = document.createElement('option');
  defInOpt.value = 'default';
  defInOpt.textContent = 'Predeterminado de Windows';
  selInput.appendChild(defInOpt);

  for (const dev of devices.inputs) {
    const opt = document.createElement('option');
    opt.value = dev.name;
    opt.textContent = dev.isDefault ? `${dev.name} (Predeterminado)` : dev.name;
    selInput.appendChild(opt);
  }
  selInput.value = currentSettings.inputDevice;

  const fillOutput = (select: HTMLSelectElement, includeNone: boolean, selectedVal: string) => {
    select.innerHTML = '';
    if (includeNone) {
      const noneOpt = document.createElement('option');
      noneOpt.value = 'none';
      noneOpt.textContent = 'Sin salida virtual (solo medidor / monitoreo)';
      select.appendChild(noneOpt);
    }
    const defOpt = document.createElement('option');
    defOpt.value = 'default';
    defOpt.textContent = 'Predeterminado de Windows';
    select.appendChild(defOpt);

    for (const dev of devices.outputs) {
      const opt = document.createElement('option');
      opt.value = dev.name;
      const tag = dev.isVirtual ? ' [Virtual]' : '';
      opt.textContent = `${dev.name}${tag}`;
      select.appendChild(opt);
    }
    select.value = selectedVal;
  };

  fillOutput(selMainOut, true, currentSettings.mainOutputDevice);
  fillOutput(selMonOut, false, currentSettings.monitorOutputDevice);
}

async function pushDsp(presetId?: string) {
  currentSettings.activePreset = presetId ?? 'custom';
  renderPresets();
  await invoke('update_dsp', {
    dsp: currentSettings.dsp,
    activePreset: presetId ?? null,
  });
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
    engineStatus.textContent = status;
  } catch (err) {
    engineStatus.textContent = `Error: ${String(err)}`;
  }
}

function wireEvents() {
  btnTray.addEventListener('click', () => invoke('minimize_to_tray'));
  btnResetClip.addEventListener('click', () => invoke('reset_clip'));

  btnMute.addEventListener('click', async () => {
    currentSettings.dsp.muted = !currentSettings.dsp.muted;
    btnMute.setAttribute('aria-pressed', String(currentSettings.dsp.muted));
    await pushDsp(currentSettings.activePreset);
  });

  btnMonitor.addEventListener('click', async () => {
    currentSettings.monitorEnabled = !currentSettings.monitorEnabled;
    btnMonitor.setAttribute('aria-pressed', String(currentSettings.monitorEnabled));
    await applyDeviceRouting();
  });

  btnMono.addEventListener('click', async () => {
    currentSettings.dsp.mono = !currentSettings.dsp.mono;
    btnMono.setAttribute('aria-pressed', String(currentSettings.dsp.mono));
    await pushDsp();
  });

  sliderGain.addEventListener('input', async () => {
    currentSettings.dsp.gainDb = parseFloat(sliderGain.value);
    outGain.textContent = `${currentSettings.dsp.gainDb >= 0 ? '+' : ''}${currentSettings.dsp.gainDb.toFixed(1)} dB`;
    await pushDsp();
  });

  sliderGain.addEventListener('dblclick', async () => {
    currentSettings.dsp.gainDb = 0.0;
    sliderGain.value = '0.0';
    outGain.textContent = '+0.0 dB';
    await pushDsp();
  });

  // 2D Tone Pad interaction
  let draggingPad = false;
  const setPadFromPointer = async (ev: PointerEvent) => {
    const rect = tonePad.getBoundingClientRect();
    const nx = Math.max(-1, Math.min(1, ((ev.clientX - rect.left) / rect.width) * 2 - 1));
    const ny = Math.max(-1, Math.min(1, 1 - ((ev.clientY - rect.top) / rect.height) * 2));
    currentSettings.dsp.toneX = nx;
    currentSettings.dsp.toneY = ny;
    updateToneVisual(nx, ny);
    await pushDsp();
  };

  tonePad.addEventListener('pointerdown', (ev) => {
    draggingPad = true;
    tonePad.setPointerCapture(ev.pointerId);
    void setPadFromPointer(ev);
  });
  tonePad.addEventListener('pointermove', (ev) => {
    if (draggingPad) void setPadFromPointer(ev);
  });
  tonePad.addEventListener('pointerup', () => {
    draggingPad = false;
  });
  tonePad.addEventListener('dblclick', async () => {
    currentSettings.dsp.toneX = 0;
    currentSettings.dsp.toneY = 0;
    updateToneVisual(0, 0);
    await pushDsp();
  });

  selInput.addEventListener('change', () => void applyDeviceRouting());
  selMainOut.addEventListener('change', () => void applyDeviceRouting());
  selMonOut.addEventListener('change', () => void applyDeviceRouting());
  btnRefreshDev.addEventListener('click', async () => {
    const devices = await invoke<DeviceList>('refresh_devices');
    populateDeviceSelects(devices);
  });

  chkGate.addEventListener('change', async () => {
    currentSettings.dsp.gateEnabled = chkGate.checked;
    await pushDsp();
  });
  sliderGate.addEventListener('input', async () => {
    currentSettings.dsp.gateThresholdDb = parseFloat(sliderGate.value);
    outGate.textContent = `${Math.round(currentSettings.dsp.gateThresholdDb)} dB`;
    await pushDsp();
  });
  sliderComp.addEventListener('input', async () => {
    currentSettings.dsp.compAmount = parseFloat(sliderComp.value);
    outComp.textContent = `${Math.round(currentSettings.dsp.compAmount * 100)}%`;
    await pushDsp();
  });
  chkLowcut.addEventListener('change', async () => {
    currentSettings.dsp.lowCut = chkLowcut.checked;
    await pushDsp();
  });
  chkLimiter.addEventListener('change', async () => {
    currentSettings.dsp.limiterEnabled = chkLimiter.checked;
    await pushDsp();
  });
  sliderDrive.addEventListener('input', async () => {
    currentSettings.dsp.driveAmount = parseFloat(sliderDrive.value);
    outDrive.textContent = `${Math.round(currentSettings.dsp.driveAmount * 100)}%`;
    await pushDsp();
  });
  sliderBass.addEventListener('input', async () => {
    currentSettings.dsp.bassBody = parseFloat(sliderBass.value);
    outBass.textContent = `${Math.round(currentSettings.dsp.bassBody * 100)}%`;
    await pushDsp();
  });
  chkRadio.addEventListener('change', async () => {
    currentSettings.dsp.radioMode = chkRadio.checked;
    await pushDsp();
  });
}

async function bootstrap() {
  const initial = await invoke<InitialStatePayload>('get_initial_state');
  currentSettings = initial.settings;
  presetsList = initial.presets;
  iconsList = initial.iconOptions;
  engineStatus.textContent = initial.statusMessage;

  populateDeviceSelects(initial.devices);
  renderDspControls();
  wireEvents();

  await listen<MeterSnapshot>('meter-update', (event) => {
    const m = event.payload;
    meterFill.style.width = `${dbToPct(m.outputDb)}%`;
    meterPeak.style.left = `${dbToPct(m.peakDb)}%`;
    meterTrack.setAttribute('aria-valuenow', m.outputDb.toFixed(1));
    dbReadout.textContent = `${m.outputDb.toFixed(1)} dB`;

    zoneBadge.textContent = ZONE_LABELS[m.zone];
    zoneBadge.className = `zone-badge zone-${m.zone}`;
    btnResetClip.hidden = !m.clipping;

    gatePill.textContent = m.gateOpen ? 'Gate: Abierto' : 'Gate: Cerrado';
    grPill.textContent = `Compresión: -${m.gainReductionDb.toFixed(1)} dB`;
    if (m.statusMessage) {
      engineStatus.textContent = m.statusMessage;
    }
  });

  await listen<AppSettings>('settings-sync', (event) => {
    currentSettings = event.payload;
    renderDspControls();
  });
}

void bootstrap();
