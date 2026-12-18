"""Pack resvg-rendered 1024px PNGs into multi-resolution Windows .ico and Tauri icons."""
from pathlib import Path
import shutil
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets" / "icons"
TAURI = ROOT / "src-tauri" / "icons"
VARIANTS = TAURI / "variants"
ICO_SIZES = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]

IDS = ["hw-dial", "monolith-grille", "swiss-signal", "kora-aperture"]
DEFAULT_ID = "hw-dial"

VARIANTS.mkdir(parents=True, exist_ok=True)

for icon_id in IDS:
    src_1024 = ASSETS / f"{icon_id}-1024.png"
    img = Image.open(src_1024).convert("RGBA")
    ico_out = ASSETS / f"{icon_id}.ico"
    img.save(ico_out, format="ICO", sizes=ICO_SIZES)
    shutil.copy2(ico_out, VARIANTS / f"{icon_id}.ico")
    src_1024.unlink(missing_ok=True)
    print(f"Packed {icon_id}.ico")

# Update Tauri default app icons from DEFAULT_ID
def_img = Image.open(ASSETS / f"{DEFAULT_ID}.png").convert("RGBA")
def_img.resize((32, 32), Image.Resampling.LANCZOS).save(TAURI / "32x32.png")
def_img.resize((128, 128), Image.Resampling.LANCZOS).save(TAURI / "128x128.png")
def_img.resize((256, 256), Image.Resampling.LANCZOS).save(TAURI / "128x128@2x.png")
def_img.save(TAURI / "icon.png")
shutil.copy2(ASSETS / f"{DEFAULT_ID}.ico", TAURI / "icon.ico")
print(f"Applied {DEFAULT_ID} as default Tauri icon")
