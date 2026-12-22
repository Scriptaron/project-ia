"""Processa o pacote de corpo inteiro Nextrap em src/assets/nextrap/v0.

Gera:
- mouth-layer-0.png, mouth-layer-1.png, mouth-layer-2.png (overlays RGBA 2048x2048)
- note_1.png .. note_4.png (ícones 512x512 centralizados a partir da grade 2x2 note.png)
- manifest.json completo com âncoras, bounds normalizados e SHA-256.
"""

from __future__ import annotations

import hashlib
import json
from pathlib import Path

from PIL import Image, ImageChops, ImageFilter

ASSETS = Path(__file__).resolve().parents[2] / "src" / "assets" / "nextrap" / "v0"

# Região exata do focinho/boca medida no canvas 2048x2048 (sem tocar olhos/nariz/gravata)
MOUTH_BOX = (895, 515, 1105, 625)
MOUTH_THRESHOLD = 36
MOUTH_FEATHER = 0.6

STANDING_MOUTH_OK = {
    "idle": "pose_idle.png",
    "blink_half": "idle-blink_half.png",
    "blink_closed": "idle-blink_closed.png",
    "look_left": "idle-look_left.png",
    "look_right": "idle-look_right.png",
    "look_up": "idle-look_up.png",
    "look_down": "idle-look_down.png",
    "attentive": "pose_attentive.png",
    "smirk": "pose_smirk.png",
    "surprised": "pose_surprised.png",
    "concerned": "pose_concerned.png",
    "focused": "pose_focused.png",
}

DESKTOP_POSES = {
    "sit_floor": ("pose_sit_floor.png", [1000, 1930]),
    "crouch": ("pose_crouch.png", [978, 1920]),
    "sit_edge": ("pose_sit_edge.png", [980, 1200]),
    "dock_left": ("pose_dock_left.png", [118, 1020]),
    "dock_right": ("pose_dock_right.png", [1834, 1020]),
    "ceiling": ("pose_ceiling.png", [1033, 67]),
    "sleep": ("pose_sleep.png", [1024, 1500]),
    "music_floor": ("music-floor.png", [985, 1940]),
    "music_window": ("music-window.png", [1032, 1180]),
}

STANDING_ANCHOR = [1014, 1981]
STANDING_HEAD_BOUNDS = {"x": 0.415, "y": 0.14, "w": 0.18, "h": 0.18}
STANDING_MOUTH_BOUNDS = {
    "x": round(MOUTH_BOX[0] / 2048, 4),
    "y": round(MOUTH_BOX[1] / 2048, 4),
    "w": round((MOUTH_BOX[2] - MOUTH_BOX[0]) / 2048, 4),
    "h": round((MOUTH_BOX[3] - MOUTH_BOX[1]) / 2048, 4),
}


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def extract_mouth(base: Image.Image, source_name: str, out_name: str) -> Path:
    with Image.open(ASSETS / source_name) as im:
        mouth = im.convert("RGBA")
    bc = base.crop(MOUTH_BOX)
    mc = mouth.crop(MOUTH_BOX)
    r, g, b = ImageChops.difference(bc.convert("RGB"), mc.convert("RGB")).split()
    strongest = ImageChops.lighter(ImageChops.lighter(r, g), b)
    binary = strongest.point(lambda v: 255 if v > MOUTH_THRESHOLD else 0)
    visible = mc.getchannel("A").point(lambda v: 255 if v > 0 else 0)
    mask = ImageChops.multiply(binary, visible)
    if MOUTH_FEATHER > 0:
        mask = mask.filter(ImageFilter.GaussianBlur(MOUTH_FEATHER))
    overlay = Image.new("RGBA", base.size, (0, 0, 0, 0))
    overlay.paste(mc, (MOUTH_BOX[0], MOUTH_BOX[1]), mask)
    out = ASSETS / out_name
    overlay.save(out)
    return out


def split_notes(note_path: Path, size: int = 512, pad: int = 24) -> list[Path]:
    with Image.open(note_path) as im:
        sheet = im.convert("RGBA")
    w, h = sheet.size
    mx, my = w // 2, h // 2
    quads = [(0, 0, mx, my), (mx, 0, w, my), (0, my, mx, h), (mx, my, w, h)]
    outputs: list[Path] = []
    for idx, qbox in enumerate(quads, start=1):
        crop = sheet.crop(qbox)
        abbox = crop.getchannel("A").point(lambda v: 255 if v > 8 else 0).getbbox()
        trimmed = crop.crop(abbox) if abbox else crop
        tw, th = trimmed.size
        target = size - pad * 2
        scale = min(target / tw, target / th)
        nw, nh = max(1, round(tw * scale)), max(1, round(th * scale))
        resized = trimmed.resize((nw, nh), Image.Resampling.LANCZOS)
        canvas = Image.new("RGBA", (size, size), (0, 0, 0, 0))
        canvas.alpha_composite(resized, ((size - nw) // 2, (size - nh) // 2))
        out = ASSETS / f"note_{idx}.png"
        canvas.save(out)
        outputs.append(out)
    return outputs


def visible_bounds(path: Path) -> dict:
    with Image.open(path) as im:
        alpha = im.convert("RGBA").getchannel("A")
        w, h = im.size
        bbox = alpha.point(lambda v: 255 if v > 20 else 0).getbbox()
    if not bbox:
        return {"x": 0.0, "y": 0.0, "w": 1.0, "h": 1.0}
    x0, y0, x1, y1 = bbox
    return {
        "x": round(x0 / w, 4),
        "y": round(y0 / h, 4),
        "w": round((x1 - x0) / w, 4),
        "h": round((y1 - y0) / h, 4),
    }


def main() -> None:
    with Image.open(ASSETS / "pose_idle.png") as im:
        base = im.convert("RGBA")

    mouth_sources = [
        ("closed", "mouth_0_closed.png", "mouth-layer-0.png"),
        ("mid", "mouth_1_mid.png", "mouth-layer-1.png"),
        ("open", "mouth_2_open.png", "mouth-layer-2.png"),
    ]
    mouths = []
    for mid, src, out_name in mouth_sources:
        out = extract_mouth(base, src, out_name)
        mouths.append(
            {
                "id": mid,
                "file": out_name,
                "anchor": STANDING_ANCHOR,
                "bounds": STANDING_MOUTH_BOUNDS,
                "sha256": sha256(out),
            }
        )
        print(f"mouth {mid}: {out_name}")

    note_paths = split_notes(ASSETS / "note.png")
    notes = [
        {"id": f"note_{i}", "file": p.name, "size": 512, "sha256": sha256(p)}
        for i, p in enumerate(note_paths, start=1)
    ]
    for p in note_paths:
        print(f"note: {p.name}")

    frames = []
    for fid, fname in STANDING_MOUTH_OK.items():
        path = ASSETS / fname
        frames.append(
            {
                "id": fid,
                "file": fname,
                "group": "standing",
                "anchor": STANDING_ANCHOR,
                "visibleBounds": visible_bounds(path),
                "headBounds": STANDING_HEAD_BOUNDS,
                "mouthOverlay": True,
                "sha256": sha256(path),
            }
        )
    for fid, (fname, anchor) in DESKTOP_POSES.items():
        path = ASSETS / fname
        frames.append(
            {
                "id": fid,
                "file": fname,
                "group": "desktop",
                "anchor": anchor,
                "visibleBounds": visible_bounds(path),
                "mouthOverlay": False,
                "sha256": sha256(path),
            }
        )

    manifest = {
        "version": 2,
        "character": "Nextrap",
        "canvas": {"width": base.size[0], "height": base.size[1]},
        "frames": frames,
        "mouths": mouths,
        "notes": notes,
    }
    out_manifest = ASSETS / "manifest.json"
    out_manifest.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"manifest: {out_manifest} ({len(frames)} frames, {len(mouths)} mouths, {len(notes)} notes)")


if __name__ == "__main__":
    main()
