"""Exercise both shader paths on a real Vulkan device when requested."""

import os
import unittest

import numpy as np

from vulkan_renderer import Renderer, native, frame_image


@unittest.skipUnless(os.environ.get("MFT_RENDER_DEVICE"), "requires Vulkan")
class VulkanTests(unittest.TestCase):
    def test_readback_and_depth(self):
        device = Renderer()
        # Non-aligned row width, two overlapping triangles and empty background.
        size = (65, 33)
        points = [[-1, -1], [1, -1], [-1, 1]]
        for key, z, color in ((1, 0.5, [1, 0, 0]), (2, -0.5, [0, 1, 0])):
            device.upload(key, np.array([[x, y, z, *color] for x, y in points], "<f4"))
        for view, rgb in ((None, [0, 255, 0]), ([0, 0, 1, -0.001], [255, 0, 0])):
            data = device.draw(size, [1, 2], tile_view=view)
            pixels = np.frombuffer(data, "u1").reshape(33, 65, 4)
            self.assertEqual(pixels[2, 2].tolist(), rgb + [255])
            self.assertEqual(pixels[-2, -2].tolist(), [0, 0, 0, 0])
        device.drop(1)
        with self.assertRaisesRegex(RuntimeError, "missing scene buffer"):
            device.draw(size, [1])
        with self.assertRaisesRegex(RuntimeError, "complete triangles"):
            device.upload(3, b"invalid")
        self.assertEqual(len(device.draw(size, [2])), 65 * 33 * 4)

    def test_image_processing(self):
        from io import BytesIO
        from PIL import Image

        pixels = bytes([255, 0, 0, 0, 0, 255, 0, 255])
        image = frame_image(pixels, (1, 2), (1, 2))
        self.assertEqual(image.getpixel((0, 0)), (0, 255, 0, 255))
        mixed = native().resize(pixels, (1, 2), (1, 1))
        self.assertEqual(list(mixed), [0, 255, 0, 128])
        with Image.open(BytesIO(native().fast_png(pixels, (1, 2)))) as decoded:
            self.assertEqual(decoded.tobytes(), pixels)
        with self.assertRaisesRegex(RuntimeError, "length"):
            native().resize(b"", (1, 1), (1, 1))
        with self.assertRaisesRegex(RuntimeError, "dimensions"):
            native().fast_png(b"", (0, 1))

    def test_ordered_readback(self):
        device = Renderer().device
        device.upload(1, np.array([[-1, -1, 0, 1, 0, 0], [1, -1, 0, 1, 0, 0],
                                   [-1, 1, 0, 1, 0, 0]], "<f4").tobytes())
        for _ in range(3):
            device.submit((65, 33), [1], [0, 0, 1, -0.001])
            device.submit((65, 33), [1], [5, 0, 1, -0.001])
            with self.assertRaisesRegex(RuntimeError, "queue full"):
                device.submit((65, 33), [], None)
            self.assertTrue(any(device.receive()))
            self.assertFalse(any(device.receive()))
        with self.assertRaisesRegex(RuntimeError, "no pending"):
            device.receive()
