"""Reads a person of the reference as the pixel drawing it is.

The reference is a picture of a pixel drawing: each pixel of the drawing covers about 5.2 x 5.4 pixels
of the picture, with a drift. Read at 4.4 to one, a man of 405 rows comes out 92 pixels high, as the
game wants him. Every pixel gets a colour that really is in the part it covers, never a mean.
"""
from pathlib import Path

import numpy as np
from PIL import Image

from colours import RAMP, nearest

REFERENCE = Path(__file__).parents[2] / "survivors" / "reference.png"
STEP = 4.4
# What people wear. Weapons have colours of their own, which must not get into the cloth.
WORN = np.concatenate([ramp for name, ramp in RAMP.items() if name not in ("steel", "red", "wood")])


def read(corner, size):
    """The colours and the solid pixels of a part of the reference, given in pixels of the picture."""
    (left, top), (width, height) = corner, size
    whole = np.asarray(Image.open(REFERENCE).convert("RGBA")).astype(int)
    part = whole[top : top + height, left : left + width]
    rows = [round(i * STEP) for i in range(int(height / STEP) + 1)]
    columns = [round(i * STEP) for i in range(int(width / STEP) + 1)]
    cells = np.full((len(rows) - 1, len(columns) - 1, 3), -1)
    for i, (y0, y1) in enumerate(zip(rows, rows[1:])):
        for j, (x0, x1) in enumerate(zip(columns, columns[1:])):
            inner = part[y0 + 1 : y1 - 1, x0 + 1 : x1 - 1].reshape(-1, 4)
            solid = inner[inner[:, 3] >= 200][:, :3]
            if len(solid) * 2 >= len(inner):
                apart = np.abs(solid[:, None] - solid[None]).sum((1, 2))
                cells[i, j] = solid[apart.argmin()]
    solid = cells[..., 0] >= 0
    rows, columns = np.nonzero(solid)
    box = np.s_[rows.min() : rows.max() + 1, columns.min() : columns.max() + 1]
    numbers = np.where(solid[box], nearest(np.maximum(cells[box], 0), WORN), -1)
    return numbers
