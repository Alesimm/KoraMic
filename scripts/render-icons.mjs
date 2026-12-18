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

// 1) Kora Steel: dark brushed graphite plate, solid machined silver K + industrial orange notch
function svgKoraSteel() {
  return `<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
  <defs>
    <linearGradient id="steelBg" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#25282F"/>
      <stop offset="100%" stop-color="#131519"/>
    </linearGradient>
    <linearGradient id="silverK" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#F2F4F7"/>
      <stop offset="100%" stop-color="#C6CBD4"/>
    </linearGradient>
  </defs>
  <rect x="44" y="44" width="936" height="936" rx="196" fill="url(#steelBg)" stroke="#383D47" stroke-width="12"/>
  <rect x="86" y="86" width="852" height="852" rx="160" fill="none" stroke="#FFFFFF" stroke-opacity="0.08" stroke-width="4"/>
  <!-- Corner machined screw accents -->
  <circle cx="156" cy="156" r="14" fill="#0F1115" stroke="#363B45" stroke-width="4"/>
  <circle cx="868" cy="156" r="14" fill="#0F1115" stroke="#363B45" stroke-width="4"/>
  <circle cx="156" cy="868" r="14" fill="#0F1115" stroke="#363B45" stroke-width="4"/>
  <circle cx="868" cy="868" r="14" fill="#0F1115" stroke="#363B45" stroke-width="4"/>
  <!-- Heavy industrial K -->
  <rect x="256" y="216" width="124" height="592" rx="18" fill="url(#silverK)"/>
  <polygon points="392,512 652,216 782,216 534,504 794,808 656,808 392,512" fill="url(#silverK)"/>
  <!-- Precision hardware orange indicator notch on top of vertical stem -->
  <rect x="256" y="216" width="124" height="68" rx="14" fill="#E05A2B"/>
</svg>`;
}

// 2) Kora Fader: left stem of K is a console fader track + metallic slider cap
function svgKoraFader() {
  return `<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
  <defs>
    <linearGradient id="faderBg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#1D2026"/>
      <stop offset="100%" stop-color="#0E1013"/>
    </linearGradient>
    <linearGradient id="capGrad" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#EAECEF"/>
      <stop offset="50%" stop-color="#B7BDC8"/>
      <stop offset="100%" stop-color="#DCE0E7"/>
    </linearGradient>
  </defs>
  <rect x="44" y="44" width="936" height="936" rx="196" fill="url(#faderBg)" stroke="#323742" stroke-width="12"/>
  <!-- Recessed vertical fader slot -->
  <rect x="278" y="206" width="52" height="612" rx="26" fill="#08090C" stroke="#2D323D" stroke-width="6"/>
  <!-- Active lower fader level illumination -->
  <rect x="292" y="460" width="24" height="346" rx="12" fill="#3BA776"/>
  <!-- Metallic fader cap -->
  <rect x="220" y="378" width="168" height="110" rx="18" fill="url(#capGrad)" stroke="#121418" stroke-width="8"/>
  <rect x="242" y="427" width="124" height="12" rx="6" fill="#181B20"/>
  <!-- Right K arms in crisp matte steel -->
  <path d="M 442 512 L 698 222 L 806 222 L 568 504 L 814 802 L 700 802 Z" fill="#E6E8EC"/>
</svg>`;
}

// 3) Kora Brass: rustic serious analog amp charcoal + satin brushed brass K
function svgKoraBrass() {
  return `<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
  <defs>
    <linearGradient id="charcoal" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#201D1A"/>
      <stop offset="100%" stop-color="#110F0D"/>
    </linearGradient>
    <linearGradient id="brass" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#DFC186"/>
      <stop offset="50%" stop-color="#C59B57"/>
      <stop offset="100%" stop-color="#9A7437"/>
    </linearGradient>
  </defs>
  <rect x="44" y="44" width="936" height="936" rx="196" fill="url(#charcoal)" stroke="#473B2B" stroke-width="12"/>
  <rect x="92" y="92" width="840" height="840" rx="154" fill="none" stroke="#C59B57" stroke-opacity="0.28" stroke-width="5"/>
  <!-- Subtle engraved ticks on right edge -->
  <rect x="822" y="256" width="44" height="10" rx="5" fill="#C59B57" opacity="0.5"/>
  <rect x="838" y="336" width="28" height="10" rx="5" fill="#C59B57" opacity="0.35"/>
  <rect x="822" y="507" width="44" height="10" rx="5" fill="#C59B57" opacity="0.65"/>
  <rect x="838" y="678" width="28" height="10" rx="5" fill="#C59B57" opacity="0.35"/>
  <rect x="822" y="758" width="44" height="10" rx="5" fill="#C59B57" opacity="0.5"/>
  <!-- Satin Brass K -->
  <rect x="248" y="216" width="118" height="592" rx="14" fill="url(#brass)"/>
  <polygon points="396,512 652,216 774,216 530,506 782,808 654,808 396,512" fill="url(#brass)"/>
</svg>`;
}

// 4) Kora Stencil: technical broadcast stencil K on slate with vermilion tab
function svgKoraStencil() {
  return `<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
  <rect x="44" y="44" width="936" height="936" rx="196" fill="#181B20" stroke="#343A46" stroke-width="12"/>
  <!-- Top technical header strip -->
  <rect x="136" y="130" width="144" height="20" rx="10" fill="#C9453E"/>
  <rect x="744" y="130" width="144" height="20" rx="10" fill="#3B4250"/>
  <!-- Stencil split K -->
  <rect x="236" y="236" width="124" height="248" rx="16" fill="#EFECE4"/>
  <rect x="236" y="528" width="124" height="260" rx="16" fill="#EFECE4"/>
  <polygon points="416,490 670,236 802,236 538,498" fill="#EFECE4"/>
  <polygon points="464,536 568,536 804,788 670,788" fill="#EFECE4"/>
  <!-- Vermilion acoustic accent square -->
  <rect x="236" y="494" width="124" height="24" rx="6" fill="#C9453E"/>
</svg>`;
}

// 5) Kora Aperture: refined slate + ivory geometric K + warm copper foot
function svgKoraAperture() {
  return `<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
  <defs>
    <linearGradient id="slateBg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#1B2232"/>
      <stop offset="100%" stop-color="#0E121B"/>
    </linearGradient>
  </defs>
  <rect x="44" y="44" width="936" height="936" rx="196" fill="url(#slateBg)" stroke="#2E384D" stroke-width="12"/>
  <rect x="116" y="116" width="792" height="792" rx="146" fill="none" stroke="#FFFFFF" stroke-opacity="0.06" stroke-width="4"/>
  <rect x="262" y="232" width="108" height="560" rx="28" fill="#F5F4F0"/>
  <path d="M 432 512 L 692 246 C 712 226 746 240 746 268 L 746 346 C 746 360 740 374 730 384 L 580 512 L 730 640 C 740 650 746 664 746 678 L 746 756 C 746 784 712 798 692 778 L 432 512 Z" fill="#F5F4F0"/>
  <rect x="262" y="676" width="108" height="116" rx="24" fill="#E07A5F"/>
</svg>`;
}

const icons = {
  'kora-steel': svgKoraSteel(),
  'kora-fader': svgKoraFader(),
  'kora-brass': svgKoraBrass(),
  'kora-stencil': svgKoraStencil(),
  'kora-aperture': svgKoraAperture(),
};

for (const [id, svg] of Object.entries(icons)) {
  fs.writeFileSync(path.join(assetsIcons, `${id}.svg`), svg, 'utf8');

  const resvg1024 = new Resvg(svg, { fitTo: { mode: 'width', value: 1024 } });
  fs.writeFileSync(path.join(assetsIcons, `${id}-1024.png`), resvg1024.render().asPng());

  const resvg512 = new Resvg(svg, { fitTo: { mode: 'width', value: 512 } });
  const png512 = resvg512.render().asPng();
  fs.writeFileSync(path.join(assetsIcons, `${id}.png`), png512);
  fs.writeFileSync(path.join(publicIcons, `${id}.png`), png512);
  console.log(`Rendered K-icon ${id}`);
}
