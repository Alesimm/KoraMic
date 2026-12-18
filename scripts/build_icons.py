"""Generate 4 distinct high-resolution squircle icons for KoraMic (.png and multi-res .ico)."""
from pathlib import Path
import math
import shutil
from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
ASSETS_ICONS = ROOT / "assets" / "icons"
PUBLIC_ICONS = ROOT / "public" / "icons"
TAURI_ICONS = ROOT / "src-tauri" / "icons"
TAURI_VARIANTS = TAURI_ICONS / "variants"

SIZE = 1024  # 4x supersampling for crisp 256px & 512px output
ICO_SIZES = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]


def make_squircle_mask(size: int, radius_ratio: float = 0.225, margin: int = 36) -> Image.Image:
    """Create a smooth anti-aliased rounded-square mask."""
    mask = Image.new("L", (size, size), 0)
    draw = ImageDraw.Draw(mask)
    r = int(size * radius_ratio)
    draw.rounded_rectangle([margin, margin, size - margin, size - margin], radius=r, fill=255)
    return mask


def radial_bg(size: int, center_rgb: tuple[int, int, int], edge_rgb: tuple[int, int, int]) -> Image.Image:
    """Create a smooth radial gradient background."""
    img = Image.new("RGBA", (size, size))
    px = img.load()
    cx = cy = size * 0.48
    max_d = math.hypot(size * 0.65, size * 0.65)
    for y in range(size):
        for x in range(size):
            d = min(1.0, math.hypot(x - cx, y - cy) / max_d)
            t = d * d
            r = int(center_rgb[0] * (1 - t) + edge_rgb[0] * t)
            g = int(center_rgb[1] * (1 - t) + edge_rgb[1] * t)
            b = int(center_rgb[2] * (1 - t) + edge_rgb[2] * t)
            px[x, y] = (r, g, b, 255)
    return img


def apply_squircle_and_border(bg: Image.Image, border_rgba: tuple[int, int, int, int]) -> Image.Image:
    margin = 36
    radius = int(SIZE * 0.225)
    mask = make_squircle_mask(SIZE, 0.225, margin)
    out = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    out.paste(bg, (0, 0), mask)
    draw = ImageDraw.Draw(out)
    draw.rounded_rectangle(
        [margin, margin, SIZE - margin, SIZE - margin],
        radius=radius,
        outline=border_rgba,
        width=10,
    )
    return out


def draw_option_1_kora_pulse() -> Image.Image:
    """Option 1: Minimalist studio capsule + tricolor voice pulse (emerald, amber, coral)."""
    bg = radial_bg(SIZE, (24, 30, 42), (11, 13, 19))
    glow = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    gd = ImageDraw.Draw(glow)
    gd.ellipse([240, 220, 784, 764], fill=(16, 185, 129, 55))
    glow = glow.filter(ImageFilter.GaussianBlur(70))
    bg = Image.alpha_composite(bg, glow)

    img = apply_squircle_and_border(bg, (255, 255, 255, 34))
    d = ImageDraw.Draw(img)

    # Central mic capsule
    d.rounded_rectangle([422, 230, 602, 540], radius=90, fill=(243, 245, 248, 255))
    # Subtle grille slots inside capsule
    for y in (325, 375, 425):
        d.rounded_rectangle([462, y, 562, y + 18], radius=9, fill=(24, 30, 42, 220))

    # U-cradle arc + stand
    d.arc([346, 320, 678, 635], start=10, end=170, fill=(148, 163, 184, 255), width=28)
    d.line([512, 632, 512, 745], fill=(148, 163, 184, 255), width=28)
    d.rounded_rectangle([404, 735, 620, 769], radius=17, fill=(243, 245, 248, 255))

    # Tricolor voice meter bars on both sides
    bars_left = [
        (210, 440, 250, 560, (16, 185, 129, 255)),   # Emerald
        (274, 360, 314, 600, (52, 211, 153, 255)),   # Mint
    ]
    bars_right = [
        (710, 330, 750, 610, (245, 158, 11, 255)),   # Amber
        (774, 410, 814, 570, (244, 63, 94, 255)),    # Coral
    ]
    for x1, y1, x2, y2, col in bars_left + bars_right:
        d.rounded_rectangle([x1, y1, x2, y2], radius=20, fill=col)

    return img


def draw_option_2_warm_capsule() -> Image.Image:
    """Option 2: Warm studio condenser in copper/amber and cream on matte charcoal."""
    bg = radial_bg(SIZE, (38, 29, 24), (16, 13, 12))
    glow = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    gd = ImageDraw.Draw(glow)
    gd.ellipse([230, 230, 794, 794], fill=(245, 158, 11, 52))
    glow = glow.filter(ImageFilter.GaussianBlur(75))
    bg = Image.alpha_composite(bg, glow)

    img = apply_squircle_and_border(bg, (251, 191, 36, 48))
    d = ImageDraw.Draw(img)

    # Outer warm ring
    d.ellipse([236, 236, 788, 788], outline=(217, 119, 6, 150), width=18)

    # Copper capsule
    d.rounded_rectangle([402, 250, 622, 575], radius=110, fill=(245, 158, 11, 255))
    d.rounded_rectangle([402, 430, 622, 575], radius=80, fill=(180, 83, 9, 255))
    d.rectangle([402, 430, 622, 470], fill=(180, 83, 9, 255))

    # Cream highlight & grille dot matrix
    d.ellipse([444, 292, 492, 340], fill=(254, 243, 199, 170))
    for row in range(3):
        for col in range(3):
            cx = 462 + col * 50
            cy = 345 + row * 42
            d.ellipse([cx - 10, cy - 10, cx + 10, cy + 10], fill=(28, 22, 18, 210))

    # Warm cream base stand
    d.line([512, 575, 512, 725], fill=(253, 230, 138, 245), width=32)
    d.rounded_rectangle([386, 712, 638, 754], radius=21, fill=(253, 230, 138, 245))
    return img


def draw_option_3_prism_wave() -> Image.Image:
    """Option 3: Experimental modern acoustic prism rings in cyan & emerald on obsidian."""
    bg = radial_bg(SIZE, (15, 33, 44), (8, 11, 16))
    glow = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    gd = ImageDraw.Draw(glow)
    gd.ellipse([250, 250, 774, 774], fill=(6, 182, 212, 60))
    glow = glow.filter(ImageFilter.GaussianBlur(70))
    bg = Image.alpha_composite(bg, glow)

    img = apply_squircle_and_border(bg, (34, 211, 238, 44))
    d = ImageDraw.Draw(img)

    # Concentric acoustic arcs
    d.arc([196, 196, 828, 828], start=210, end=330, fill=(34, 211, 238, 210), width=26)
    d.arc([196, 196, 828, 828], start=30, end=150, fill=(16, 185, 129, 210), width=26)
    d.arc([286, 286, 738, 738], start=195, end=345, fill=(103, 232, 249, 240), width=24)
    d.arc([286, 286, 738, 738], start=15, end=165, fill=(52, 211, 153, 240), width=24)

    # Central glowing core diamond/pill
    d.rounded_rectangle([442, 332, 582, 692], radius=70, fill=(240, 253, 250, 255))
    d.rounded_rectangle([474, 412, 550, 612], radius=38, fill=(6, 182, 212, 255))
    return img


def draw_option_4_k_meter() -> Image.Image:
    """Option 4: Ultra-minimalist K monogram built from 3 voice meter bars (high legibility at 16px)."""
    bg = radial_bg(SIZE, (22, 25, 34), (11, 12, 17))
    img = apply_squircle_and_border(bg, (255, 255, 255, 38))
    d = ImageDraw.Draw(img)

    # Left vertical stem of 'K' as segmented meter bar (green -> amber -> coral)
    d.rounded_rectangle([265, 235, 375, 420], radius=36, fill=(244, 63, 94, 255))   # Coral top
    d.rounded_rectangle([265, 445, 375, 610], radius=36, fill=(245, 158, 11, 255))  # Amber mid
    d.rounded_rectangle([265, 635, 375, 790], radius=36, fill=(16, 185, 129, 255))  # Emerald base

    # Upper & lower diagonal strokes of 'K' in crisp white
    d.line([415, 512, 705, 255], fill=(243, 245, 248, 255), width=106)
    d.line([415, 512, 715, 770], fill=(243, 245, 248, 255), width=106)
    # Round caps
    for cx, cy in [(415, 512), (705, 255), (715, 770)]:
        r = 53
        d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(243, 245, 248, 255))
    return img


def main() -> None:
    ASSETS_ICONS.mkdir(parents=True, exist_ok=True)
    PUBLIC_ICONS.mkdir(parents=True, exist_ok=True)
    TAURI_VARIANTS.mkdir(parents=True, exist_ok=True)

    generators = {
        "option-1-kora-pulse": draw_option_1_kora_pulse,
        "option-2-warm-capsule": draw_option_2_warm_capsule,
        "option-3-prism-wave": draw_option_3_prism_wave,
        "option-4-k-meter": draw_option_4_k_meter,
    }

    for name, fn in generators.items():
        hi_res = fn()
        png_512 = hi_res.resize((512, 512), Image.Resampling.LANCZOS)
        png_path = ASSETS_ICONS / f"{name}.png"
        ico_path = ASSETS_ICONS / f"{name}.ico"
        png_512.save(png_path, format="PNG")
        hi_res.save(ico_path, format="ICO", sizes=ICO_SIZES)

        shutil.copy2(png_path, PUBLIC_ICONS / f"{name}.png")
        shutil.copy2(ico_path, TAURI_VARIANTS / f"{name}.ico")
        print(f"Generated {name}.png and {name}.ico")

    # Default Tauri app icons from option-1-kora-pulse
    default_png = Image.open(ASSETS_ICONS / "option-1-kora-pulse.png")
    default_png.resize((32, 32), Image.Resampling.LANCZOS).save(TAURI_ICONS / "32x32.png")
    default_png.resize((128, 128), Image.Resampling.LANCZOS).save(TAURI_ICONS / "128x128.png")
    default_png.resize((256, 256), Image.Resampling.LANCZOS).save(TAURI_ICONS / "128x128@2x.png")
    default_png.save(TAURI_ICONS / "icon.png")
    shutil.copy2(ASSETS_ICONS / "option-1-kora-pulse.ico", TAURI_ICONS / "icon.ico")
    print("Copied default Tauri icons to src-tauri/icons/")


if __name__ == "__main__":
    main()
