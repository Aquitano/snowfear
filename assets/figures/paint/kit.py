"""The painter's kit: where cloth lies on a body, and how it is painted there.

A body part is a surface that knows, for every pixel of the cell, which spot of the cloth is seen
there. The painter then sets seams, puffs, tufts and ribs on the cloth and picks one of the palette's
colours for each pixel, so nothing is ever blended or scaled.

Places on the body are given as forward, to its right hand, and up, in pixels.
"""
from dataclasses import dataclass, field

import numpy as np

from colours import RAMP

CELL = 144
FEET = (72, 120)
DIRECTIONS = ["down", "down_right", "right", "up_right", "up"]
# How one pixel forward and one to the right hand look on the screen, for every direction. The
# reference draws the shoulders and feet of a man seen from the corner wider apart than a turned
# model has them, so places on the body use the first pair and the roundness of a part the second.
FORWARD = [(0, 0.55), (0.85, 0.42), (1.05, 0), (0.85, -0.42), (0, -0.55)]
RIGHT = [(-1.0, 0), (-0.92, 0.45), (0, 0.42), (0.92, 0.45), (1.0, 0)]
_H = 0.7071
ROUND_FORWARD = [(0, 0.5), (_H, _H / 2), (1, 0), (_H, -_H / 2), (0, -0.5)]
ROUND_RIGHT = [(-1, 0), (-_H, _H / 2), (0, 0.5), (_H, _H / 2), (1, 0)]
LIGHT = np.array([-0.42, -0.62, 0.66])
LIGHT = LIGHT / np.linalg.norm(LIGHT)


def _project(places, ahead, aside):
    places = np.asarray(places, float)
    forward, right, up = places[..., 0], places[..., 1], places[..., 2]
    ground = forward * ahead[1] + right * aside[1]
    return np.stack([forward * ahead[0] + right * aside[0], ground - up, 1.73 * ground + 0.5 * up], -1)


@dataclass(frozen=True)
class Lying:
    """A view of somebody who has fallen: his own forward, right and up in the frame of a standing
    man who looks to the lower right, and where the spot between his feet lies."""

    axes: tuple
    origin: tuple


def on_screen(direction, places, around=0.0):
    """Places on the body as x and y in the cell and how near they are. `around` is what the surface
    of a round part adds to its middle."""
    if isinstance(direction, Lying):
        axes = np.array(direction.axes)
        places = np.asarray(places, float) @ axes + direction.origin
        around, direction = (np.zeros(3) + around) @ axes, 1
    middle = _project(places, FORWARD[direction], RIGHT[direction]) + [*FEET, 0]
    return middle + _project(np.zeros(3) + around, ROUND_FORWARD[direction], ROUND_RIGHT[direction])


def noise(u, v, seed):
    """Patches of about one unit, between -1 and 1, that stick to the cloth."""
    a, b = np.floor(u).astype(np.int64), np.floor(v).astype(np.int64)
    h = (a * 374761393 + b * 668265263 + seed * 982451653) & 0xFFFFFFFF
    h = ((h ^ (h >> 13)) * 1274126177) & 0xFFFFFFFF
    return ((h ^ (h >> 16)) & 0xFFFF) / 32767.5 - 1


@dataclass
class Seen:
    """What is seen of one surface: which pixels, the spot of the cloth in each, its normal."""

    mask: np.ndarray
    u: np.ndarray
    v: np.ndarray
    normal: np.ndarray
    depth: np.ndarray
    # Backs are plain, so they get the folds and the dirt that fronts do not need.
    from_behind: bool = False

    @property
    def light(self):
        return self.normal @ LIGHT


def see(direction, surface, u, v, both_sides=False):
    """Looks at surface(u, v), which gives places on the body, u and v being two grids. A round part
    gives its middle and what lies around it."""
    places = surface(u, v)
    screen = on_screen(direction, *places) if isinstance(places, tuple) else on_screen(direction, places)
    along = np.gradient(screen, axis=1)
    across = np.gradient(screen, axis=0)
    normal = np.cross(along, across)
    normal /= np.linalg.norm(normal, axis=-1, keepdims=True) + 1e-9
    if both_sides:
        normal = np.where(normal[..., 2:] < 0, -normal, normal)
    x, y = np.floor(screen[..., 0]).astype(int), np.floor(screen[..., 1]).astype(int)
    keep = (normal[..., 2] > 0) & (x >= 0) & (x < CELL) & (y >= 0) & (y < CELL)
    x, y, depth = x[keep], y[keep], screen[..., 2][keep]
    order = np.argsort(depth, kind="stable")
    at = (y[order], x[order])
    seen = Seen(np.zeros((CELL, CELL), bool), *(np.zeros((CELL, CELL)) for _ in range(2)),
                np.zeros((CELL, CELL, 3)), np.full((CELL, CELL), -1e9), not isinstance(direction, Lying) and direction in (3, 4))
    seen.mask[at] = True
    seen.u[at], seen.v[at] = u[keep][order], v[keep][order]
    seen.normal[at], seen.depth[at] = normal[keep][order], depth[order]
    return seen


def grid(u0, u1, v0, v1, n=260, m=200):
    # A little more than two spots of the cloth for each pixel leaves no holes.
    return np.meshgrid(np.linspace(u0, u1, round(n * 0.7)), np.linspace(v0, v1, round(m * 0.7)))


def tones(ramp, value):
    """Colours of a ramp for values from 0, its darkest, to 1."""
    ramp = RAMP[ramp] if isinstance(ramp, str) else np.asarray(ramp)
    return ramp[np.clip(np.floor(value * len(ramp)), 0, len(ramp) - 1).astype(int)]


@dataclass
class Figure:
    """A cell that is being painted. `part` tells the pieces apart that get a dark line between them."""

    cells: np.ndarray = field(default_factory=lambda: np.full((CELL, CELL), -1))
    depth: np.ndarray = field(default_factory=lambda: np.full((CELL, CELL), -1e9))
    part: np.ndarray = field(default_factory=lambda: np.full((CELL, CELL), -1))

    def add(self, seen, colours, part, nearer=0.0):
        """Lays a painted surface into the cell, in front of what is farther away."""
        front = seen.mask & (seen.depth + nearer > self.depth)
        self.cells[front] = colours[front]
        self.depth[front] = seen.depth[front] + nearer
        self.part[front] = part

    def stamp(self, x, y, drawing, part=None, depth=None):
        """Lays a drawing of palette numbers over everything, its upper left corner at x, y."""
        rows, columns = np.nonzero(drawing >= 0)
        at = (rows + y, columns + x)
        self.cells[at] = drawing[rows, columns]
        if part is not None:
            self.part[at] = part
        if depth is not None:
            self.depth[at] = depth


def shifted(array, dx, dy, empty):
    """The array as seen from its neighbour: the value at x + dx, y + dy."""
    out = np.full_like(array, empty)
    h, w = array.shape
    out[max(0, -dy) : h - max(0, dy), max(0, -dx) : w - max(0, dx)] = array[
        max(0, dy) : h - max(0, -dy), max(0, dx) : w - max(0, -dx)
    ]
    return out


SIDES = [(1, 0), (-1, 0), (0, 1), (0, -1)]


def drop_specks(figure, least=7):
    """Gives slivers of a piece that show between others to what surrounds them."""
    seen = np.zeros((CELL, CELL), bool)
    for y, x in zip(*np.nonzero(figure.part >= 0)):
        if seen[y, x]:
            continue
        part, group, rim, queue = figure.part[y, x], [], [], [(y, x)]
        seen[y, x] = True
        while queue:
            at = queue.pop()
            group.append(at)
            for dx, dy in SIDES:
                near = at[0] + dy, at[1] + dx
                if not (0 <= near[0] < CELL and 0 <= near[1] < CELL):
                    continue
                if figure.part[near] != part:
                    rim.append(near)
                elif not seen[near]:
                    seen[near] = True
                    queue.append(near)
        if len(group) >= least:
            continue
        rim = [at for at in rim if figure.part[at] >= 0]
        for at in group:
            if rim:
                source = min(rim, key=lambda r: abs(r[0] - at[0]) + abs(r[1] - at[1]))
                figure.cells[at], figure.part[at], figure.depth[at] = figure.cells[source], figure.part[source], figure.depth[source]
            else:
                figure.cells[at], figure.part[at], figure.depth[at] = -1, -1, -1e9
