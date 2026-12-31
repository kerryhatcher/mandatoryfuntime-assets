"""Compare shared terrain segments, leaving the intentional cellar openings empty."""

import re

import numpy as np


def segments(vertices, faces, axis, edge):
    # Consider only drawn triangle edges. Isolated vertices and the opposite
    # sides of a cellar opening must never be joined by interpolation.
    mask = abs(vertices[:, axis] - edge) <= 0.001
    selected = faces[mask[faces].sum(axis=1) == 2]
    pairs = selected[mask[selected]].reshape(-1, 2)
    values = vertices[pairs][:, :, [2 - axis, 1]]
    descending = values[:, 0, 0] > values[:, 1, 0]
    values[descending] = values[descending, ::-1]
    values = values[values[:, 1, 0] - values[:, 0, 0] > 0.0001]
    return values[values[:, 0, 0].argsort()]


def compare(a, b, key):
    # The two grids can have different breakpoints. Compare both ends of
    # every nonempty overlap, which bounds the error of two linear segments.
    for first, second in ((a, b), (b, a)):
        if not len(first) or not len(second):
            if len(first) != len(second):
                raise ValueError(f"Missing terrain edge {key}")
            return
        x = first[:, 0, 0]
        indices = np.searchsorted(second[:, 1, 0], x + 0.0001)
        indices = indices.clip(max=len(second) - 1)
        start, end = second[indices].transpose(1, 2, 0)
        left = np.maximum(start[0], x)
        right = np.minimum(end[0], first[:, 1, 0])
        shared = right - left > 0.0001
        for t in (left, right):
            y = start[1] + (t - start[0]) * (end[1] - start[1]) / (end[0] - start[0])
            other = first[:, 0, 1] + (t - x) * (first[:, 1, 1] - first[:, 0, 1]) / (
                first[:, 1, 0] - x
            )
            error = np.abs(y - other)[shared]
            if len(error) and error.max() > 0.001:
                raise ValueError(f"Height mismatch {key} by {error.max():.6f} m")


class Edges:
    def __init__(self):
        self.waiting = {}
        self.count = 0

    def add(self, item, points, faces):
        x, z = map(int, re.fullmatch(r"base-x(-?\d+)-z(-?\d+)", item["node"]).groups())
        vertices = points + item["xyz"]
        for axis, edge, along in [(0, x, z), (0, x + 1, z), (2, z, x), (2, z + 1, x)]:
            key = (axis, edge, along)
            current = segments(vertices, faces, axis, 250 * edge)
            if key in self.waiting:
                compare(self.waiting.pop(key), current, key)
                self.count += 1
            else:
                self.waiting[key] = current
