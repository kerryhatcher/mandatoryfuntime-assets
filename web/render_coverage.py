"""Conservative triangle coverage on the fixed XYZ block grid."""

import numpy as np


def occupied(bounds, meshes, margin):
    """Return candidate blocks clipped to the original half-open site bounds.

    Meshes yield fractional block coordinates and triangle indices. A signed
    difference grid keeps the work linear even for very long triangles.
    """
    left, top, right, bottom = bounds
    width, height = right - left, bottom - top
    grid = np.zeros((height + 1, width + 1), dtype=np.int64)
    for x, y, faces in meshes:
        if not np.isfinite(x).all() or not np.isfinite(y).all():
            raise ValueError("non-finite projected geometry")
        for start in range(0, len(faces), 131072):
            batch = faces[start:start + 131072]
            u, v = x[batch] - left, y[batch] - top
            x0 = np.floor(u.min(1) - margin).clip(0, width).astype(int)
            y0 = np.floor(v.min(1) - margin).clip(0, height).astype(int)
            x1 = (np.floor(u.max(1) + margin) + 1).clip(0, width).astype(int)
            y1 = (np.floor(v.max(1) + margin) + 1).clip(0, height).astype(int)
            for col, row, delta in ((x0, y0, 1), (x1, y1, 1),
                                    (x1, y0, -1), (x0, y1, -1)):
                np.add.at(grid, (row, col), delta)
    rows, cols = np.nonzero(grid.cumsum(0).cumsum(1)[:-1, :-1])
    return list(zip((cols + left).tolist(), (rows + top).tolist()))
