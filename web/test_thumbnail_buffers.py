import unittest
from unittest.mock import Mock

from thumbnail_buffers import render_rgba


class ThumbnailBuffersTest(unittest.TestCase):
    resources = (
        "renderbuffer",
        "depth_renderbuffer",
        "framebuffer",
        "buffer",
        "simple_vertex_array",
    )

    def setUp(self):
        self.ctx = Mock()
        self.released = []
        for method in self.resources:
            resource = getattr(self.ctx, method).return_value
            resource.release.side_effect = lambda name=method: self.released.append(name)
        self.ctx.framebuffer.return_value.read.return_value = b"rgba"

    def draw(self):
        return render_rgba(self.ctx, "program", b"vertices", (1, 1))

    def test_every_draw_releases_both_attachments_and_geometry(self):
        for _ in range(3):
            self.assertEqual(self.draw(), b"rgba")
            self.assertEqual(self.released, list(reversed(self.resources)))
            self.released.clear()

    def test_failed_draw_releases_all_resources(self):
        vao = self.ctx.simple_vertex_array.return_value
        vao.render.side_effect = RuntimeError("draw")
        with self.assertRaisesRegex(RuntimeError, "draw"):
            self.draw()
        self.assertEqual(self.released, list(reversed(self.resources)))

    def test_failed_depth_allocation_releases_color(self):
        self.ctx.depth_renderbuffer.side_effect = MemoryError()
        with self.assertRaises(MemoryError):
            self.draw()
        self.assertEqual(self.released, ["renderbuffer"])
