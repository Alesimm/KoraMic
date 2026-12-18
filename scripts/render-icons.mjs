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

// 1) Main App Icon: Kora Estudio (woodblock ink mic + 3 waves + red K stamp)
function svgKoraInkMic() {
  return `<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
  <rect x="0" y="0" width="1024" height="1024" rx="188" fill="#0E0E10"/>
  <path d="
    M 134 128
    Q 320 120 512 125
    Q 710 130 888 124
    L 898 134
    Q 903 330 895 512
    Q 890 704 897 890
    L 886 898
    Q 690 904 512 897
    Q 315 892 132 899
    L 124 888
    Q 119 696 127 512
    Q 132 318 125 138 Z
    M 176 174
    Q 180 350 174 512
    Q 170 680 177 850
    Q 355 846 512 851
    Q 678 855 848 848
    Q 844 676 850 512
    Q 854 344 847 174
    Q 672 179 512 174
    Q 345 170 176 174 Z
  " fill="#ECE8DC" fill-rule="evenodd"/>
  <path d="M 142 308 L 154 338 L 144 342 Z M 876 620 L 866 654 L 878 656 Z M 412 138 L 444 146 L 440 135 Z" fill="#0E0E10"/>
  <g transform="translate(682, 214)">
    <path d="M 14 4 Q 62 0 112 5 Q 124 8 126 20 Q 130 66 124 114 Q 121 126 108 127 Q 62 131 16 125 Q 4 123 3 110 Q 0 64 5 18 Q 7 6 14 4 Z" fill="#C94933"/>
    <path d="M 22 18 Q 64 15 106 19 Q 112 20 113 28 Q 116 64 112 104 Q 111 112 102 113 Q 64 116 24 112 Q 17 111 16 102 Q 14 64 17 26 Q 18 19 22 18 Z" fill="none" stroke="#140C0A" stroke-width="5.5" stroke-linejoin="round"/>
    <path d="M 41 36 C 43 56 42 78 40 94" stroke="#140C0A" stroke-width="11" stroke-linecap="round" fill="none"/>
    <path d="M 86 38 C 72 50 58 60 44 66" stroke="#140C0A" stroke-width="10.5" stroke-linecap="round" fill="none"/>
    <path d="M 54 62 C 66 72 78 82 88 94" stroke="#140C0A" stroke-width="10.5" stroke-linecap="round" fill="none"/>
  </g>
  <g transform="translate(468, 405) rotate(-14)">
    <path d="M -78 -118 C -78 -176 -42 -212 0 -212 C 46 -212 80 -174 78 -116 L 74 26 C 72 82 40 116 -2 116 C -44 116 -76 80 -78 24 Z" fill="#ECE8DC"/>
    <path d="M -46 -112 Q 0 -122 46 -110" stroke="#0E0E10" stroke-width="14" stroke-linecap="round" fill="none"/>
    <path d="M -52 -66 Q 0 -76 52 -64" stroke="#0E0E10" stroke-width="14" stroke-linecap="round" fill="none"/>
    <path d="M -48 -20 Q 0 -29 48 -18" stroke="#0E0E10" stroke-width="14" stroke-linecap="round" fill="none"/>
    <path d="M -116 14 C -118 118 -64 166 0 166 C 64 166 116 118 116 14" stroke="#ECE8DC" stroke-width="22" stroke-linecap="round" fill="none"/>
    <path d="M 0 166 L 0 218" stroke="#ECE8DC" stroke-width="24" stroke-linecap="round"/>
  </g>
  <path d="M 224 646 C 324 584 446 616 544 662 C 638 706 734 694 804 610 C 742 714 636 742 534 694 C 440 648 330 622 224 646 Z" fill="#ECE8DC"/>
  <path d="M 214 714 C 318 656 442 692 544 736 C 636 776 724 762 790 688 C 728 784 632 808 532 764 C 436 722 322 692 214 714 Z" fill="#ECE8DC"/>
  <path d="M 244 776 C 344 728 456 760 554 794 C 634 822 706 812 758 762 C 708 830 628 846 542 818 C 450 788 346 756 244 776 Z" fill="#ECE8DC"/>
</svg>`;
}

// 2) Dedicated Frameless High-Visibility System Tray Icon:
// Large tilted microphone silhouette (no frame, transparent bg) + bold red K badge together
function svgTrayIcon() {
  return `<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
  <!-- Large slightly tilted studio microphone (fills canvas cleanly at 16px-32px) -->
  <g transform="translate(390, 480) rotate(-16)">
    <!-- Capsule with subtle dark outline so it stays visible on light & dark taskbars -->
    <path d="M -154 -224 C -154 -332 -84 -404 0 -404 C 88 -404 156 -332 154 -222 L 148 38 C 144 146 80 212 -2 212 C -84 212 -148 144 -152 36 Z" fill="#F2EFE6" stroke="#141417" stroke-width="34"/>
    <!-- Bold grille cuts -->
    <line x1="-84" y1="-210" x2="84" y2="-210" stroke="#141417" stroke-width="40" stroke-linecap="round"/>
    <line x1="-96" y1="-112" x2="96" y2="-112" stroke="#141417" stroke-width="40" stroke-linecap="round"/>
    <line x1="-84" y1="-14" x2="84" y2="-14" stroke="#141417" stroke-width="40" stroke-linecap="round"/>
    <!-- Cradle U-yoke + stand -->
    <path d="M -230 16 C -234 220 -126 312 0 312 C 126 312 230 220 230 16" fill="none" stroke="#141417" stroke-width="96" stroke-linecap="round"/>
    <path d="M -230 16 C -234 220 -126 312 0 312 C 126 312 230 220 230 16" fill="none" stroke="#F2EFE6" stroke-width="52" stroke-linecap="round"/>
    <line x1="0" y1="312" x2="0" y2="438" stroke="#141417" stroke-width="104" stroke-linecap="round"/>
    <line x1="0" y1="312" x2="0" y2="438" stroke="#F2EFE6" stroke-width="58" stroke-linecap="round"/>
    <line x1="-130" y1="444" x2="130" y2="444" stroke="#141417" stroke-width="104" stroke-linecap="round"/>
    <line x1="-130" y1="444" x2="130" y2="444" stroke="#F2EFE6" stroke-width="58" stroke-linecap="round"/>
  </g>

  <!-- Large high-contrast terracotta-red K seal overlapping bottom-right/right side -->
  <g transform="translate(534, 496)">
    <rect x="0" y="0" width="440" height="440" rx="104" fill="#D9442E" stroke="#141417" stroke-width="34"/>
    <!-- Bold crisp K inside -->
    <path d="M 122 104 L 122 336" stroke="#141417" stroke-width="58" stroke-linecap="round"/>
    <path d="M 318 108 L 146 220 L 324 336" fill="none" stroke="#141417" stroke-width="58" stroke-linecap="round" stroke-linejoin="round"/>
  </g>
</svg>`;
}

const icons = {
  'kora-ink-mic': svgKoraInkMic(),
  'tray-icon': svgTrayIcon(),
};

for (const [id, svg] of Object.entries(icons)) {
  fs.writeFileSync(path.join(assetsIcons, `${id}.svg`), svg, 'utf8');

  const resvg1024 = new Resvg(svg, { fitTo: { mode: 'width', value: 1024 } });
  fs.writeFileSync(path.join(assetsIcons, `${id}-1024.png`), resvg1024.render().asPng());

  const resvg512 = new Resvg(svg, { fitTo: { mode: 'width', value: 512 } });
  const png512 = resvg512.render().asPng();
  fs.writeFileSync(path.join(assetsIcons, `${id}.png`), png512);
  fs.writeFileSync(path.join(publicIcons, `${id}.png`), png512);
  console.log(`Rendered ${id}`);
}
