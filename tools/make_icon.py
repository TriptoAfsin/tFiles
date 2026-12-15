"""Builds crates/rf-app/assets/rustyfiles.ico (and rustyfiles.png) from the SVG logo.

Every icon size is rendered from vector (no downscaling): rustyfiles.svg for 32 px and up,
rustyfiles-small.svg (no glow / rim light, larger bolt) for 16–24 px, which is what the
taskbar and Explorer show. Rendering uses headless Chrome or Edge (transparent background);
packing is our own (`write_ico`). Usage: python tools/make_icon.py
"""
import os
import shutil
import subprocess
import tempfile

from PIL import Image

ASSETS = os.path.join(os.path.dirname(__file__), "..", "crates", "rf-app", "assets")
BIG = os.path.join(ASSETS, "rustyfiles.svg")
SMALL = os.path.join(ASSETS, "rustyfiles-small.svg")
SIZES = [16, 20, 24, 32, 40, 48, 64, 128, 256]
SMALL_MAX = 24


def browser():
    for p in (
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
    ):
        if os.path.exists(p):
            return p
    raise SystemExit("Chrome or Edge is needed to render the SVG")


def render(svg_path, size, work, exe):
    """One size, rendered by the browser at exactly size x size, transparent."""
    page = os.path.join(work, f"icon-{size}.html")
    with open(svg_path, encoding="utf-8") as f:
        svg = f.read()
    svg = svg.replace("<svg ", f'<svg width="{size}" height="{size}" ', 1)
    with open(page, "w", encoding="utf-8") as f:
        f.write(f"<!doctype html><html><body style='margin:0;background:transparent'>{svg}</body></html>")
    out = os.path.join(work, f"icon-{size}.png")
    subprocess.run(
        [
            exe,
            "--headless=new",
            "--disable-gpu",
            "--hide-scrollbars",
            "--force-device-scale-factor=1",
            f"--user-data-dir={os.path.join(work, 'profile')}",
            "--default-background-color=00000000",
            f"--window-size={size},{size}",
            f"--screenshot={out}",
            "file:///" + page.replace("\\", "/"),
        ],
        check=True,
        capture_output=True,
    )
    return Image.open(out).convert("RGBA").crop((0, 0, size, size))


def write_ico(path, images):
    """Plain BMP frames, each with its 1-bit AND mask after the colours, as the ICO format has them.

    Pillow's BMP frames leave the mask out, which Windows forgives but Velopack's icon reader (vpk pack --icon) does not: it gave
    up on the whole file without an error, and Setup.exe and Update.exe shipped with no icon (found 2026-12-15).
    """
    import struct

    frames = []
    for im in images:
        w, h = im.size
        px = im.load()
        colours = bytearray()
        mask = bytearray()
        mask_row = ((w + 31) // 32) * 4
        for y in range(h - 1, -1, -1):  # bottom-up rows
            bits = bytearray(mask_row)
            for x in range(w):
                r, g, b, a = px[x, y]
                colours += bytes((b, g, r, a))
                if a == 0:
                    bits[x // 8] |= 0x80 >> (x % 8)
            mask += bits
        header = struct.pack("<IiiHHIIiiII", 40, w, h * 2, 1, 32, 0, len(colours) + len(mask), 0, 0, 0, 0)
        frames.append((w, h, header + colours + mask))
    data = struct.pack("<HHH", 0, 1, len(frames))
    offset = 6 + 16 * len(frames)
    for w, h, blob in frames:
        data += struct.pack("<BBBBHHII", w % 256, h % 256, 0, 0, 1, 32, len(blob), offset)
        offset += len(blob)
    with open(path, "wb") as f:
        f.write(data + b"".join(blob for _, _, blob in frames))


def main():
    exe = browser()
    work = tempfile.mkdtemp(prefix="rf-icon-")
    try:
        images = [render(SMALL if s <= SMALL_MAX else BIG, s, work, exe) for s in SIZES]
        biggest = images[-1]
        out = os.path.join(ASSETS, "rustyfiles.ico")
        write_ico(out, images)
        biggest.save(os.path.join(ASSETS, "rustyfiles.png"))
        print("wrote", os.path.abspath(out))
    finally:
        shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()
