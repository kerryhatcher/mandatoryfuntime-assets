"""Exercise both shader paths on a real Vulkan device when requested."""

import os
import unittest

import numpy as np

from vulkan_renderer import Renderer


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
