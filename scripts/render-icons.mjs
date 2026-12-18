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

// Shared hand-carved linocut square border + small vermilion-red hanko stamp with "K" in top-right
// Faithfully matches the user's woodblock reference aesthetic (#0E0E10 bg, #ECE8DC cream, #C94933 red stamp)
function woodcutFrameAndStamp() {
  return `
  <rect x="0" y="0" width="1024" height="1024" rx="188" fill="#0E0E10"/>
  <!-- Organic hand-carved cream woodblock outer frame -->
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
  <!-- Subtle woodcut gouge flecks on frame edges -->
  <path d="M 142 308 L 154 338 L 144 342 Z M 876 620 L 866 654 L 878 656 Z M 412 138 L 444 146 L 440 135 Z" fill="#0E0E10"/>

  <!-- Small terracotta-red hanko seal stamp in top-right corner with hand-carved black "K" -->
  <g transform="translate(682, 214)">
    <path d="M 14 4 Q 62 0 112 5 Q 124 8 126 20 Q 130 66 124 114 Q 121 126 108 127 Q 62 131 16 125 Q 4 123 3 110 Q 0 64 5 18 Q 7 6 14 4 Z" fill="#C94933"/>
    <!-- Inner carved stamp border -->
    <path d="M 22 18 Q 64 15 106 19 Q 112 20 113 28 Q 116 64 112 104 Q 111 112 102 113 Q 64 116 24 112 Q 17 111 16 102 Q 14 64 17 26 Q 18 19 22 18 Z" fill="none" stroke="#140C0A" stroke-width="5.5" stroke-linejoin="round"/>
    <!-- Hand-carved small black K -->
    <path d="M 41 36 C 43 56 42 78 40 94" stroke="#140C0A" stroke-width="11" stroke-linecap="round" fill="none"/>
    <path d="M 86 38 C 72 50 58 60 44 66" stroke="#140C0A" stroke-width="10.5" stroke-linecap="round" fill="none"/>
    <path d="M 54 62 C 66 72 78 82 88 94" stroke="#140C0A" stroke-width="10.5" stroke-linecap="round" fill="none"/>
  </g>
`;
}

// 1) Kora Ink Mic: Studio condenser silhouette above 3 flowing woodcut voice waves
function svgKoraInkMic() {
  return `<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
  ${woodcutFrameAndStamp()}
  <!-- Hand-carved studio microphone silhouette (tilted subtly for calligraphic grace) -->
  <g transform="translate(468, 405) rotate(-14)">
    <!-- Capsule body -->
    <path d="M -78 -118 C -78 -176 -42 -212 0 -212 C 46 -212 80 -174 78 -116 L 74 26 C 72 82 40 116 -2 116 C -44 116 -76 80 -78 24 Z" fill="#ECE8DC"/>
    <!-- Carved ink grille slits -->
    <path d="M -46 -112 Q 0 -122 46 -110" stroke="#0E0E10" stroke-width="14" stroke-linecap="round" fill="none"/>
    <path d="M -52 -66 Q 0 -76 52 -64" stroke="#0E0E10" stroke-width="14" stroke-linecap="round" fill="none"/>
    <path d="M -48 -20 Q 0 -29 48 -18" stroke="#0E0E10" stroke-width="14" stroke-linecap="round" fill="none"/>
    <!-- Carved cradle yoke -->
    <path d="M -116 14 C -118 118 -64 166 0 166 C 64 166 116 118 116 14" stroke="#ECE8DC" stroke-width="22" stroke-linecap="round" fill="none"/>
    <path d="M 0 166 L 0 218" stroke="#ECE8DC" stroke-width="24" stroke-linecap="round"/>
  </g>
  <!-- Three flowing calligraphic woodcut sound waves below (echoing the reference rhythm) -->
  <path d="M 224 646 C 324 584 446 616 544 662 C 638 706 734 694 804 610 C 742 714 636 742 534 694 C 440 648 330 622 224 646 Z" fill="#ECE8DC"/>
  <path d="M 214 714 C 318 656 442 692 544 736 C 636 776 724 762 790 688 C 728 784 632 808 532 764 C 436 722 322 692 214 714 Z" fill="#ECE8DC"/>
  <path d="M 244 776 C 344 728 456 760 554 794 C 634 822 706 812 758 762 C 708 830 628 846 542 818 C 450 788 346 756 244 776 Z" fill="#ECE8DC"/>
</svg>`;
}

// 2) Kora Ink Wave: Sweeping calligraphic resonance ripples + harmonic crest
function svgKoraInkWave() {
  return `<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
  ${woodcutFrameAndStamp()}
  <!-- Upper rising acoustic arc (clean breathing room from red K stamp) -->
  <path d="M 244 484 C 260 356 364 268 494 270 C 578 272 644 316 676 392 C 626 338 560 314 492 316 C 388 320 304 388 282 488 Z" fill="#ECE8DC"/>
  <path d="M 332 494 C 350 412 414 360 496 364 C 556 366 604 400 630 448 C 588 414 542 398 494 402 C 430 406 378 446 364 498 Z" fill="#ECE8DC"/>
  <!-- Central carved voice drop/core -->
  <path d="M 456 482 C 456 446 490 428 518 448 C 544 466 544 508 516 522 C 488 538 456 516 456 482 Z" fill="#ECE8DC"/>
  <!-- Three bold flowing harmonic waves -->
  <path d="M 218 598 C 322 526 446 560 548 614 C 644 664 736 654 810 564 C 748 682 642 710 536 654 C 440 604 328 574 218 598 Z" fill="#ECE8DC"/>
  <path d="M 210 682 C 318 614 446 650 550 702 C 642 748 730 738 796 658 C 734 764 636 790 536 740 C 438 692 324 660 210 682 Z" fill="#ECE8DC"/>
  <path d="M 248 762 C 350 708 462 742 560 780 C 638 810 710 802 762 746 C 712 820 632 838 546 808 C 454 774 352 742 248 762 Z" fill="#ECE8DC"/>
</svg>`;
}

// 3) Kora Ink Crest: Iconic vocal crescent echoing reference silhouette + vertical voice harmonic ribs
function svgKoraInkCrest() {
  return `<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
  ${woodcutFrameAndStamp()}
  <!-- Carved vocal crescent chamber -->
  <path d="M 520 224 C 352 256 268 418 324 558 C 378 692 550 732 696 618 C 562 652 448 596 420 490 C 392 384 434 282 520 224 Z" fill="#ECE8DC"/>
  <!-- Carved vertical voice waveform strokes inside the open crescent space -->
  <path d="M 518 352 C 522 406 520 468 516 516" stroke="#ECE8DC" stroke-width="26" stroke-linecap="round" fill="none"/>
  <path d="M 576 314 C 580 392 578 482 574 548" stroke="#ECE8DC" stroke-width="26" stroke-linecap="round" fill="none"/>
  <path d="M 634 374 C 638 424 636 474 632 514" stroke="#ECE8DC" stroke-width="26" stroke-linecap="round" fill="none"/>
  <!-- Two serene woodcut sound lines underneath -->
  <path d="M 226 706 C 336 654 456 686 558 730 C 650 768 736 756 798 688 C 738 784 644 806 544 764 C 448 722 336 692 226 706 Z" fill="#ECE8DC"/>
  <path d="M 262 778 C 362 738 468 764 560 796 C 636 822 702 814 750 770 C 702 832 628 846 546 818 C 460 790 362 764 262 778 Z" fill="#ECE8DC"/>
</svg>`;
}

// 4) Kora Ink Pulse: Hand-carved Zen Enso circle with symmetrical woodcut voice pulse across center
function svgKoraInkPulse() {
  return `<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
  ${woodcutFrameAndStamp()}
  <!-- Hand-carved Enso brush arc (clean separation from red K stamp) -->
  <path d="M 244 464 C 262 332 370 256 496 262 C 584 266 648 312 680 392 C 634 328 568 296 494 296 C 388 296 304 366 284 468 Z" fill="#ECE8DC"/>
  <path d="M 756 584 C 730 718 622 798 496 794 C 382 790 292 718 258 612 C 308 692 394 746 498 748 C 606 750 696 686 720 580 Z" fill="#ECE8DC"/>
  <!-- Bold carved audio waveform pulse cutting cleanly across the center -->
  <path d="
    M 222 522
    L 322 522
    L 366 432
    L 420 622
    L 486 352
    L 548 666
    L 608 424
    L 658 564
    L 704 522
    L 802 522
  " fill="none" stroke="#ECE8DC" stroke-width="34" stroke-linecap="round" stroke-linejoin="round"/>
</svg>`;
}

const icons = {
  'kora-ink-mic': svgKoraInkMic(),
  'kora-ink-wave': svgKoraInkWave(),
  'kora-ink-crest': svgKoraInkCrest(),
  'kora-ink-pulse': svgKoraInkPulse(),
};

for (const [id, svg] of Object.entries(icons)) {
  fs.writeFileSync(path.join(assetsIcons, `${id}.svg`), svg, 'utf8');

  const resvg1024 = new Resvg(svg, { fitTo: { mode: 'width', value: 1024 } });
  fs.writeFileSync(path.join(assetsIcons, `${id}-1024.png`), resvg1024.render().asPng());

  const resvg512 = new Resvg(svg, { fitTo: { mode: 'width', value: 512 } });
  const png512 = resvg512.render().asPng();
  fs.writeFileSync(path.join(assetsIcons, `${id}.png`), png512);
  fs.writeFileSync(path.join(publicIcons, `${id}.png`), png512);
  console.log(`Rendered woodblock icon ${id}`);
}
