"""
Redimensiona todos os PNGs de 2048×2048 do v0 para 512×512,
preservando transparência. Grava em src/assets/nextrap/v0/ no lugar.
Bocas (mouth-layer-*.png) já são pequenas — pula as < 200 KB.
"""
import pathlib, sys
from PIL import Image

SRC = pathlib.Path(__file__).parent.parent / "src" / "assets" / "nextrap" / "v0"
TARGET_SIZE = 512
SKIP_BELOW_KB = 200

saved_kb = 0
for png in sorted(SRC.glob("*.png")):
    kb = png.stat().st_size / 1024
    if kb < SKIP_BELOW_KB:
        print(f"  skip  {png.name:40s} ({kb:.0f} KB — já pequeno)")
        continue
    with Image.open(png) as img:
        if img.width <= TARGET_SIZE and img.height <= TARGET_SIZE:
            print(f"  skip  {png.name:40s} ({img.width}×{img.height} — já no tamanho)")
            continue
        orig_kb = kb
        resized = img.resize((TARGET_SIZE, TARGET_SIZE), Image.LANCZOS)
        resized.save(png, optimize=True)
        new_kb = png.stat().st_size / 1024
        saved_kb += orig_kb - new_kb
        print(f"  ok    {png.name:40s} {orig_kb:>7.0f} KB -> {new_kb:>5.0f} KB")

print(f"\nTotal economizado: {saved_kb/1024:.1f} MB")
