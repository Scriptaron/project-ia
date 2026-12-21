"""Extrai camadas de boca dos retratos completos do Nextrap.

As imagens mouth_N são retratos inteiros, iguais a pose_idle exceto pela boca.
Esta ferramenta usa pose_idle como base e mantém apenas os pixels que mudaram
dentro da região da boca, gerando overlays RGBA transparentes.
"""

from pathlib import Path

from PIL import Image, ImageChops, ImageFilter

ASSETS = Path(__file__).resolve().parents[2] / "src" / "assets" / "nextrap" / "v1"
MOUTH_BOX = (820, 1200, 1250, 1400)
THRESHOLD = 8
FEATHER = 0.0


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
    red, green, blue = ImageChops.difference(
        base.crop(bounds).convert("RGB"), mouth.crop(bounds).convert("RGB")
    ).split()
    strongest = ImageChops.lighter(ImageChops.lighter(red, green), blue)
    binary = strongest.point(lambda value: 255 if value > THRESHOLD else 0)
    visible = ImageChops.lighter(
        base.crop(bounds).getchannel("A"), mouth.crop(bounds).getchannel("A")
    ).point(lambda value: 255 if value > 0 else 0)
    binary = ImageChops.multiply(binary, visible)
    alpha = binary.filter(ImageFilter.GaussianBlur(FEATHER)) if FEATHER else binary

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
