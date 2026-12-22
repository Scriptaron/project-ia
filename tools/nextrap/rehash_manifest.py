"""Recalcula apenas os SHA-256 do manifesto v0 após otimização dos PNGs."""

import hashlib
import json
from pathlib import Path

ASSETS = Path(__file__).resolve().parents[2] / "src" / "assets" / "nextrap" / "v0"


def main() -> None:
    path = ASSETS / "manifest.json"
    manifest = json.loads(path.read_text(encoding="utf-8"))
    for key in ("frames", "mouths"):
        for entry in manifest[key]:
            entry["sha256"] = hashlib.sha256(
                (ASSETS / entry["file"]).read_bytes()
            ).hexdigest()
    path.write_text(
        json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    print(f"hashes atualizados: {path}")


if __name__ == "__main__":
    main()
