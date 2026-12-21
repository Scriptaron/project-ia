"""Gera o manifesto enxuto do pacote de assets do Nextrap."""

import hashlib
import json
from pathlib import Path

ASSETS = Path(__file__).resolve().parents[2] / "src" / "assets" / "nextrap" / "v1"

FRAMES = {
    "idle": "pose_idle.png",
    "happy": "pose_happy.png",
    "sleepy": "pose_sleepy.png",
    "thinking": "pose_thinking.png",
    "corrupted": "pose_corrupted.png",
    "headpat": "pose_headpat.png",
}
MOUTHS = {
    "closed": "mouth-layer-0.png",
    "mid": "mouth-layer-1.png",
    "open": "mouth-layer-2.png",
}
FACE_BOUNDS = {"x": 0.28, "y": 0.22, "w": 0.44, "h": 0.46}
MOUTH_BOUNDS = {"x": 0.40, "y": 0.586, "w": 0.21, "h": 0.098}
ANCHOR = [1024, 1250]


def entry(identifier: str, file_name: str, bounds: dict) -> dict:
    digest = hashlib.sha256((ASSETS / file_name).read_bytes()).hexdigest()
    return {
        "id": identifier,
        "file": file_name,
        "anchor": ANCHOR,
        "bounds": bounds,
        "sha256": digest,
    }


def main() -> None:
    manifest = {
        "version": 1,
        "character": "Nextrap",
        "frames": [entry(key, value, FACE_BOUNDS) for key, value in FRAMES.items()],
        "mouths": [entry(key, value, MOUTH_BOUNDS) for key, value in MOUTHS.items()],
    }
    path = ASSETS / "manifest.json"
    path.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"manifesto: {path}")


if __name__ == "__main__":
    main()
