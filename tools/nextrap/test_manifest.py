import hashlib
import json
import unittest
from pathlib import Path

ASSETS = Path(__file__).resolve().parents[2] / "src" / "assets" / "nextrap" / "v0"


class ManifestTest(unittest.TestCase):
    def test_hashes_match_assets(self):
        manifest = json.loads((ASSETS / "manifest.json").read_text(encoding="utf-8"))
        self.assertEqual(manifest["version"], 2)
        entries = [*manifest["frames"], *manifest["mouths"]]
        self.assertGreater(len(entries), 9)

        for entry in entries:
            digest = hashlib.sha256((ASSETS / entry["file"]).read_bytes()).hexdigest()
            self.assertEqual(digest, entry["sha256"], entry["file"])

    def test_frame_and_mouth_ids_are_unique(self):
        manifest = json.loads((ASSETS / "manifest.json").read_text(encoding="utf-8"))
        for key in ("frames", "mouths"):
            ids = [entry["id"] for entry in manifest[key]]
            self.assertEqual(len(ids), len(set(ids)), key)

    def test_visible_bounds_are_normalized(self):
        manifest = json.loads((ASSETS / "manifest.json").read_text(encoding="utf-8"))
        for frame in manifest["frames"]:
            bounds = frame["visibleBounds"]
            self.assertGreaterEqual(bounds["x"], 0)
            self.assertGreaterEqual(bounds["y"], 0)
            self.assertLessEqual(bounds["x"] + bounds["w"], 1)
            self.assertLessEqual(bounds["y"] + bounds["h"], 1)


if __name__ == "__main__":
    unittest.main()
