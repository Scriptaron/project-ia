import unittest
from pathlib import Path

from PIL import Image, ImageChops, ImageStat

ASSETS = Path(__file__).resolve().parents[2] / "src" / "assets" / "nextrap" / "v1"
MOUTH_BOX = (820, 1200, 1250, 1400)


class ExtractMouthsTest(unittest.TestCase):
    def test_overlays_have_alpha_only_inside_mouth_box(self):
        from extract_mouths import overlay_path

        for level in range(3):
            path = overlay_path(level)
            self.assertTrue(path.exists(), f"faltou overlay {level}")
            with Image.open(path) as image:
                self.assertEqual(image.mode, "RGBA")
                self.assertEqual(image.size, (2048, 2048))
                bbox = image.getchannel("A").getbbox()
                self.assertIsNotNone(bbox)
                self.assertGreaterEqual(bbox[0], MOUTH_BOX[0])
                self.assertGreaterEqual(bbox[1], MOUTH_BOX[1])
                self.assertLessEqual(bbox[2], MOUTH_BOX[2])
                self.assertLessEqual(bbox[3], MOUTH_BOX[3])

    def test_recompose_matches_source(self):
        from extract_mouths import overlay_path

        with Image.open(ASSETS / "pose_idle.png") as base:
            base_rgba = base.convert("RGBA")
        for level in range(3):
            with Image.open(overlay_path(level)) as overlay:
                composed = Image.alpha_composite(base_rgba, overlay.convert("RGBA"))
            with Image.open(ASSETS / f"mouth_{level}.png") as source:
                source_rgba = source.convert("RGBA")
                visible = source_rgba.crop(MOUTH_BOX).getchannel("A").point(
                    lambda value: 255 if value > 0 else 0
                )
                diff = ImageChops.difference(
                    composed.crop(MOUTH_BOX).convert("RGB"),
                    source_rgba.crop(MOUTH_BOX).convert("RGB"),
                )
                diff = ImageChops.multiply(diff, Image.merge("RGB", (visible, visible, visible)))
            mean = sum(ImageStat.Stat(diff).mean) / 3
            self.assertLess(mean, 2.0, f"overlay {level} divergiu: média {mean:.2f}")
            max_per_channel = ImageStat.Stat(diff).extrema
            self.assertLessEqual(
                max(channel[1] for channel in max_per_channel), 24,
                f"overlay {level} tem pico alto: {max_per_channel}",
            )


if __name__ == "__main__":
    unittest.main()
