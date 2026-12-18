import { Resvg } from '@resvg/resvg-js';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(__dirname, '..');
const assetsIcons = path.join(root, 'assets', 'icons');
const publicIcons = path.join(root, 'public', 'icons');

fs.mkdirSync(assetsIcons, { recursive: true });
fs.mkdirSync(publicIcons, { recursive: true });

// 1) Braun / Teenage Engineering Hardware Dial (anodized warm aluminum + micro-grille + orange notch dial)
function svgHwDial() {
  let dots = '';
  for (let row = 0; row < 4; row++) {
    for (let col = 0; col < 10; col++) {
      const cx = 176 + col * 74.6;
      const cy = 158 + row * 48;
      dots += `<circle cx="${cx.toFixed(1)}" cy="${cy.toFixed(1)}" r="13" fill="#2A2B2E" opacity="0.88"/>\n`;
    }
  }
  return `<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
  <defs>
    <linearGradient id="alu" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#F2F0E8"/>
      <stop offset="100%" stop-color="#DCD8CE"/>
    </linearGradient>
    <linearGradient id="knobGrad" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#2D3036"/>
      <stop offset="100%" stop-color="#14161A"/>
    </linearGradient>
    <filter id="softShadow" x="-15%" y="-15%" width="130%" height="130%">
      <feDropShadow dx="0" dy="18" stdDeviation="16" flood-color="#000000" flood-opacity="0.28"/>
    </filter>
  </defs>
  <!-- Squircle anodized chassis -->
  <rect x="44" y="44" width="936" height="936" rx="212" fill="url(#alu)" stroke="#C6C1B5" stroke-width="10"/>
  <!-- Inner machined hairline -->
  <rect x="76" y="76" width="872" height="872" rx="184" fill="none" stroke="#FFFFFF" stroke-opacity="0.65" stroke-width="4"/>
  <!-- Acoustic dot-matrix grille -->
  ${dots}
  <!-- Divider seam -->
  <line x1="126" y1="362" x2="898" y2="362" stroke="#BDB8AC" stroke-width="5"/>
  <!-- Tactile rotary hardware dial -->
  <circle cx="512" cy="642" r="218" fill="#CBC6BA"/>
  <circle cx="512" cy="642" r="196" fill="url(#knobGrad)" filter="url(#softShadow)"/>
  <circle cx="512" cy="642" r="176" fill="none" stroke="#3C4048" stroke-width="5"/>
  <!-- International Orange physical indicator notch -->
  <rect x="498" y="476" width="28" height="94" rx="14" fill="#FF4F00" transform="rotate(34 512 642)"/>
  <!-- Small calibration ticks around dial -->
  <circle cx="264" cy="642" r="11" fill="#8C887E"/>
  <circle cx="760" cy="642" r="11" fill="#FF4F00"/>
  <circle cx="512" cy="396" r="11" fill="#8C887E"/>
</svg>`;
}

// 2) Monolith Grille (brushed dark titanium studio condenser mesh + recessed emerald LED)
function svgMonolithGrille() {
  let slots = '';
  for (let i = 0; i < 7; i++) {
    const y = 248 + i * 76;
    const inset = i === 0 || i === 6 ? 180 : 126;
    const w = 1024 - inset * 2;
    slots += `<rect x="${inset}" y="${y}" width="${w}" height="32" rx="16" fill="#0A0C10"/>\n`;
    slots += `<rect x="${inset}" y="${y + 28}" width="${w}" height="4" rx="2" fill="#323846" opacity="0.65"/>\n`;
  }
  return `<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
  <defs>
    <linearGradient id="ti" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#252932"/>
      <stop offset="50%" stop-color="#1A1D24"/>
      <stop offset="100%" stop-color="#111318"/>
    </linearGradient>
  </defs>
  <rect x="44" y="44" width="936" height="936" rx="212" fill="url(#ti)" stroke="#3A404E" stroke-width="10"/>
  <rect x="82" y="82" width="860" height="860" rx="178" fill="none" stroke="#FFFFFF" stroke-opacity="0.09" stroke-width="4"/>
  <!-- Recessed machined acoustic grille slots -->
  ${slots}
  <!-- Precision center vertical spine -->
  <rect x="492" y="218" width="40" height="588" rx="20" fill="url(#ti)" stroke="#323846" stroke-width="4"/>
  <!-- Single recessed emerald studio status LED (top right) -->
  <circle cx="814" cy="186" r="32" fill="#0B0D12" stroke="#353B48" stroke-width="6"/>
  <circle cx="814" cy="186" r="16" fill="#10B981"/>
</svg>`;
}

// 3) Swiss VU (International Typographic Style: bone-white & carbon split + vermilion analog needle)
function svgSwissSignal() {
  let ticks = '';
  const angles = [-52, -39, -26, -13, 0, 13, 26, 39, 52];
  for (const deg of angles) {
    const isRed = deg >= 26;
    const h = deg % 26 === 0 ? 54 : 34;
    const w = deg % 26 === 0 ? 12 : 8;
    const col = isRed ? '#E5383B' : '#181A1F';
    ticks += `<rect x="${512 - w / 2}" y="196" width="${w}" height="${h}" rx="4" fill="${col}" transform="rotate(${deg} 512 690)"/>\n`;
  }
  return `<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
  <defs>
    <clipPath id="squircleClip">
      <rect x="44" y="44" width="936" height="936" rx="212"/>
    </clipPath>
  </defs>
  <g clip-path="url(#squircleClip)">
    <!-- Top bone-white meter face -->
    <rect x="44" y="44" width="936" height="596" fill="#F4F2EC"/>
    <!-- Bottom matte carbon chassis -->
    <rect x="44" y="640" width="936" height="340" fill="#141519"/>
    <!-- Meter arc -->
    <path d="M 216 408 A 375 375 0 0 1 808 408" fill="none" stroke="#181A1F" stroke-width="10" stroke-linecap="round"/>
    <path d="M 678 294 A 375 375 0 0 1 808 408" fill="none" stroke="#E5383B" stroke-width="16" stroke-linecap="round"/>
    ${ticks}
    <!-- Analog VU Needle -->
    <line x1="512" y1="686" x2="664" y2="254" stroke="#E5383B" stroke-width="18" stroke-linecap="round"/>
    <!-- Pivot cap -->
    <circle cx="512" cy="686" r="56" fill="#23262E" stroke="#3B404D" stroke-width="8"/>
    <circle cx="512" cy="686" r="18" fill="#F4F2EC"/>
    <!-- Minimalist bottom Swiss bars -->
    <rect x="150" y="792" width="136" height="22" rx="11" fill="#F4F2EC" opacity="0.85"/>
    <rect x="738" y="792" width="136" height="22" rx="11" fill="#E5383B"/>
  </g>
  <rect x="44" y="44" width="936" height="936" rx="212" fill="none" stroke="#262932" stroke-width="10"/>
</svg>`;
}

// 4) Kora Architectural (Linear/Raycast geometric slate monogram K with precision acoustic cut)
function svgKoraAperture() {
  return `<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
  <defs>
    <linearGradient id="slateBg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#1B2232"/>
      <stop offset="100%" stop-color="#0E121B"/>
    </linearGradient>
  </defs>
  <rect x="44" y="44" width="936" height="936" rx="212" fill="url(#slateBg)" stroke="#2E384D" stroke-width="10"/>
  <!-- Architectural grid hairline -->
  <rect x="116" y="116" width="792" height="792" rx="146" fill="none" stroke="#FFFFFF" stroke-opacity="0.06" stroke-width="4"/>
  <!-- Precision geometric K vertical pillar -->
  <rect x="262" y="232" width="108" height="560" rx="28" fill="#F5F4F0"/>
  <!-- Upper & lower architectural diagonals -->
  <path d="M 432 512 L 692 246 C 712 226 746 240 746 268 L 746 346 C 746 360 740 374 730 384 L 580 512 L 730 640 C 740 650 746 664 746 678 L 746 756 C 746 784 712 798 692 778 L 432 512 Z" fill="#F5F4F0"/>
  <!-- Subtle warm copper acoustic accent strip -->
  <rect x="262" y="676" width="108" height="116" rx="24" fill="#E07A5F"/>
</svg>`;
}

const icons = {
  'hw-dial': svgHwDial(),
  'monolith-grille': svgMonolithGrille(),
  'swiss-signal': svgSwissSignal(),
  'kora-aperture': svgKoraAperture(),
};

for (const [id, svg] of Object.entries(icons)) {
  fs.writeFileSync(path.join(assetsIcons, `${id}.svg`), svg, 'utf8');

  const resvg1024 = new Resvg(svg, { fitTo: { mode: 'width', value: 1024 } });
  const png1024 = resvg1024.render().asPng();
  fs.writeFileSync(path.join(assetsIcons, `${id}-1024.png`), png1024);

  const resvg512 = new Resvg(svg, { fitTo: { mode: 'width', value: 512 } });
  const png512 = resvg512.render().asPng();
  fs.writeFileSync(path.join(assetsIcons, `${id}.png`), png512);
  fs.writeFileSync(path.join(publicIcons, `${id}.png`), png512);
  console.log(`Rendered SVG + PNG for ${id}`);
}
