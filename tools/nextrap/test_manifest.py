import hashlib
import json
import unittest
from pathlib import Path

ASSETS = Path(__file__).resolve().parents[2] / "src" / "assets" / "nextrap" / "v1"


class ManifestTest(unittest.TestCase):
    def test_hashes_match_assets(self):
        manifest = json.loads((ASSETS / "manifest.json").read_text(encoding="utf-8"))
        self.assertEqual(manifest["version"], 1)
        entries = [*manifest["frames"], *manifest["mouths"]]
        self.assertEqual(len(entries), 9)

        for entry in entries:
            digest = hashlib.sha256((ASSETS / entry["file"]).read_bytes()).hexdigest()
            self.assertEqual(digest, entry["sha256"], entry["file"])

    def test_frame_ids_are_unique(self):
        manifest = json.loads((ASSETS / "manifest.json").read_text(encoding="utf-8"))
        ids = [entry["id"] for entry in manifest["frames"]]
        self.assertEqual(len(ids), len(set(ids)))


if __name__ == "__main__":
    unittest.main()
