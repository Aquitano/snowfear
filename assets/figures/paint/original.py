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
# What everybody has: lines, dark cloth, worn toes and the cold light of the sky.
SHARED = ("line", "dark", "band", "shine", "rim")


def largest(solid):
    """The biggest connected piece, without the specks of the backdrop around it."""
    best, seen = np.zeros_like(solid), np.zeros_like(solid)
    for start in zip(*np.nonzero(solid)):
        if seen[start]:
            continue
        piece, queue = np.zeros_like(solid), [start]
        seen[start] = True
        while queue:
            y, x = queue.pop()
            piece[y, x] = True
            for at in ((y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)):
                if 0 <= at[0] < solid.shape[0] and 0 <= at[1] < solid.shape[1] and solid[at] and not seen[at]:
                    seen[at] = True
                    queue.append(at)
        if piece.sum() > best.sum():
            best = piece
    return best


def read(corner, size, wears, step=STEP):
    """The pixels of a part of the reference as numbers of the palette. The part is given in pixels of
    the picture; `wears` names the ramps the person is painted with, so that no other colour gets in."""
    (left, top), (width, height) = corner, size
    whole = np.asarray(Image.open(REFERENCE).convert("RGBA")).astype(int)
    part = whole[top : top + height, left : left + width]
    rows = [round(i * step) for i in range(int(height / step) + 1)]
    columns = [round(i * step) for i in range(int(width / step) + 1)]
    cells = np.full((len(rows) - 1, len(columns) - 1, 3), -1)
    for i, (y0, y1) in enumerate(zip(rows, rows[1:])):
        for j, (x0, x1) in enumerate(zip(columns, columns[1:])):
            inner = part[y0 + 1 : y1 - 1, x0 + 1 : x1 - 1].reshape(-1, 4)
            solid = inner[inner[:, 3] >= 200][:, :3]
            if len(solid) * 2 >= len(inner):
                apart = np.abs(solid[:, None] - solid[None]).sum((1, 2))
                cells[i, j] = solid[apart.argmin()]
    solid = largest(cells[..., 0] >= 0)
    worn = np.concatenate([RAMP[name] for name in (*SHARED, *wears)])
    rows, columns = np.nonzero(solid)
    box = np.s_[rows.min() : rows.max() + 1, columns.min() : columns.max() + 1]
    numbers = np.where(solid[box], nearest(np.maximum(cells[box], 0), worn), -1)
    return numbers
