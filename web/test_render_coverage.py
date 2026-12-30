import unittest

import numpy as np

from render_coverage import occupied


class CoverageTests(unittest.TestCase):
    def test_clips_and_includes_both_sides_of_seam(self):
        mesh = (np.array([10.9999, 10.9, 10.9999]),
                np.array([19.5, 20.4, 20.9]), np.array([[0, 1, 2]]))
        bounds = (10, 20, 14, 24)
        self.assertEqual(occupied(bounds, [], .001), [])
        self.assertEqual(occupied(bounds, [mesh, mesh], .001), [(10, 20), (11, 20)])

    def test_thin_diagonal_and_detached_prop(self):
        mesh = (np.array([0.1, 2.9, 2.9]), np.array([0.1, 2.9, 2.91]),
                np.array([[0, 1, 2]]))
        prop = (mesh[0] / 4 + 4, mesh[1] / 4 + 4, mesh[2])
        self.assertEqual(set(occupied((0, 0, 5, 5), [mesh, prop], .001)),
                         {(x, y) for x in range(3) for y in range(3)} | {(4, 4)})
