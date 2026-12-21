"""Extrai camadas de boca dos retratos completos do Nextrap.

As imagens mouth_N são retratos inteiros, iguais a pose_idle exceto pela boca.
Esta ferramenta usa pose_idle como base e mantém apenas os pixels que mudaram
dentro da região da boca, gerando overlays RGBA transparentes.
"""

from pathlib import Path

from PIL import Image, ImageChops

ASSETS = Path(__file__).resolve().parents[2] / "src" / "assets" / "nextrap" / "v1"
MOUTH_BOX = (820, 1200, 1250, 1400)
THRESHOLD = 3
SCALE = 12


def overlay_path(level: int) -> Path:
    return ASSETS / f"mouth-layer-{level}.png"


def extract(
    base_path: Path,
    mouth_path: Path,
    out_path: Path,
    bounds: tuple[int, int, int, int] = MOUTH_BOX,
) -> Path:
    with Image.open(base_path) as base_image:
        base = base_image.convert("RGBA")
    with Image.open(mouth_path) as mouth_image:
        mouth = mouth_image.convert("RGBA")

    width, height = bounds[2] - bounds[0], bounds[3] - bounds[1]
    diff = ImageChops.difference(
        base.crop(bounds).convert("RGB"), mouth.crop(bounds).convert("RGB")
    ).convert("L")
    alpha = diff.point(lambda value: min(255, max(0, (value - THRESHOLD) * SCALE)))

    overlay = Image.new("RGBA", base.size, (0, 0, 0, 0))
    overlay.paste(mouth.crop((bounds[0], bounds[1], bounds[0] + width, bounds[1] + height)),
                  (bounds[0], bounds[1]), alpha)
    overlay.save(out_path)
    return out_path


def main() -> None:
    base = ASSETS / "pose_idle.png"
    for level in range(3):
        path = extract(base, ASSETS / f"mouth_{level}.png", overlay_path(level))
        print(f"overlay {level}: {path}")


if __name__ == "__main__":
    main()
