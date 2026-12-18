"""Pack Kora Estudio app icon and frameless high-visibility system tray icon into .ico/.png."""
from pathlib import Path
import shutil
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets" / "icons"
TAURI = ROOT / "src-tauri" / "icons"
ICO_SIZES = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]

for icon_id in ["kora-ink-mic", "tray-icon"]:
    src_1024 = ASSETS / f"{icon_id}-1024.png"
    img = Image.open(src_1024).convert("RGBA")
    ico_out = ASSETS / f"{icon_id}.ico"
    img.save(ico_out, format="ICO", sizes=ICO_SIZES)
    src_1024.unlink(missing_ok=True)
    print(f"Packed {icon_id}.ico")

# Main app icon -> src-tauri/icons/
app_img = Image.open(ASSETS / "kora-ink-mic.png").convert("RGBA")
app_img.resize((32, 32), Image.Resampling.LANCZOS).save(TAURI / "32x32.png")
app_img.resize((128, 128), Image.Resampling.LANCZOS).save(TAURI / "128x128.png")
app_img.resize((256, 256), Image.Resampling.LANCZOS).save(TAURI / "128x128@2x.png")
app_img.save(TAURI / "icon.png")
shutil.copy2(ASSETS / "kora-ink-mic.ico", TAURI / "icon.ico")

# Frameless tray icon -> src-tauri/icons/tray.ico & tray.png
shutil.copy2(ASSETS / "tray-icon.ico", TAURI / "tray.ico")
tray_img = Image.open(ASSETS / "tray-icon.png").convert("RGBA")
tray_img.resize((64, 64), Image.Resampling.LANCZOS).save(TAURI / "tray.png")
print("Updated Tauri app icon and dedicated tray icon")
