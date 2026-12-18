"""Gera os ícones do app (src-tauri/icons) a partir de assets/logo.png.

Uso: python tools/make_icons.py [imagem-original]
Com uma imagem original (fundo branco em volta), recorta o quadrado arredondado, deixa o
fundo transparente e salva em assets/logo.png antes de gerar os ícones.
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
LOGO = ROOT / "assets" / "logo.png"
ICONS = ROOT / "src-tauri" / "icons"


def prepare(src: Path) -> Image.Image:
    im = Image.open(src).convert("RGB")
    lum = np.array(im.convert("L")).astype(int)
    ys, xs = np.where(lum < 100)
    im = im.crop((xs.min(), ys.min(), xs.max() + 1, ys.max() + 1))
    side = max(im.size)
    im = im.resize((1024, 1024), Image.LANCZOS)
    # Fora = branco ligado aos cantos; as bordas ganham transparência proporcional.
    lum = im.convert("L")
    flood = lum.point(lambda v: 255 if v > 128 else 0)
    for corner in [(0, 0), (1023, 0), (0, 1023), (1023, 1023)]:
        if flood.getpixel(corner) == 255:
            ImageDraw.floodfill(flood, corner, 128)
    outside = np.array(flood) == 128
    near = np.array(Image.fromarray((outside * 255).astype("uint8")).filter(ImageFilter.MaxFilter(7))) > 0
    l = np.array(lum).astype(float)
    bg = 20.0
    alpha = np.where(outside, 0.0, np.where(near, np.clip((255 - l) / (255 - bg), 0, 1) * 255, 255.0))
    rgb = np.array(im).copy()
    rgb[near & ~outside] = (13, 19, 35)  # sem halo branco nas bordas
    out = np.dstack([rgb, alpha.astype("uint8")])
    return Image.fromarray(out.astype("uint8"), "RGBA")


def main():
    if len(sys.argv) > 1:
        LOGO.parent.mkdir(exist_ok=True)
        prepare(Path(sys.argv[1])).save(LOGO)
    logo = Image.open(LOGO).convert("RGBA")
    ICONS.mkdir(parents=True, exist_ok=True)
    logo.resize((512, 512), Image.LANCZOS).save(ICONS / "icon.png")
    logo.save(ICONS / "icon.ico", sizes=[(s, s) for s in (16, 24, 32, 48, 64, 128, 256)])
    print("ok:", LOGO, ICONS)


main()
