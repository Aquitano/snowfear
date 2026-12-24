"""What the creatures are made of: limbs of any length, dead skin, iron, stiff rags, frost, frozen blood
and embers. The people are painted by body.py, with the same kit and the same light."""
from dataclasses import dataclass

import numpy as np

import kit
import small
from body import tube
from colours import PALETTE, RAMP
from kit import Lying, grid, noise, on_screen, see, tones


class Bone:
    """A piece of a body that carries others: where it is, turned to its right, bent forward and tipped."""

    def __init__(self, origin, turn=0.0, lean=0.0, tip=0.0):
        self.origin = np.asarray(origin, float)
        c, s = np.cos(turn), np.sin(turn)
        f, r, u = np.array([c, s, 0]), np.array([-s, c, 0]), np.array([0, 0, 1.0])
        c, s = np.cos(lean), np.sin(lean)
        f, u = f * c - u * s, u * c + f * s
        c, s = np.cos(tip), np.sin(tip)
        self.axes = np.stack([f, r * c - u * s, u * c + r * s])

    def at(self, places):
        return self.origin + np.asarray(places, float) @ self.axes


@dataclass
class Look:
    """The cell that is being painted and from where it is seen."""

    figure: object
    view: object

    @property
    def lying(self):
        return isinstance(self.view, Lying)


# ---- materials: each gives the colours of a surface --------------------------------------------------

def shade(seen, middle=0.50, contrast=0.75):
    return middle + contrast * (seen.light - 0.52)


def skin(seen, seed, middle=0.48):
    """Frozen skin: grey, with dark veins and blue blots under it."""
    value = shade(seen, middle, 0.85) + 0.07 * noise(seen.u / 3.2, seen.v / 3.0, seed)
    vein = np.abs(np.sin(seen.u * 0.21 + 1.7 * np.sin(seen.v * 0.33 + seed))) < 0.10
    return tones("dead", np.clip(value - 0.17 * vein, 0.02, 0.95))


def cloth(seen, seed, ramp="dark", fold=0.0, middle=0.44):
    """Cloth frozen stiff: hard creases with a light edge beside them."""
    way = seen.u * 0.20 + seen.v * 0.13 + 1.2 * noise(seen.u / 9, seen.v / 9, seed)
    crease = (way % 1) * 5.4
    value = shade(seen, middle, 0.62) + 0.06 * noise(seen.u / 4, seen.v / 4, seed + 1) + 0.3 * np.asarray(fold)
    value += -0.20 * (crease < 1.0) + 0.13 * ((crease >= 1.0) & (crease < 2.0))
    return tones(ramp, np.clip(value, 0.02, 0.95))


def iron(seen, seed, rust=0.25, middle=0.46):
    value = shade(seen, middle, 0.95) + 0.05 * noise(seen.u / 2.4, seen.v / 2.4, seed)
    colours = tones("iron", np.clip(value, 0.02, 0.97))
    eaten = noise(seen.u / 4.2, seen.v / 3.6, seed + 2) + 0.6 * noise(seen.u / 1.7, seen.v / 1.7, seed + 3) > 1 - 2 * rust
    colours[eaten] = tones("scale", np.clip(value, 0.02, 0.97))[eaten]
    return colours


def leather(seen, seed, middle=0.48):
    value = shade(seen, middle, 0.62) + 0.09 * noise(seen.u / 3.6, seen.v / 3.4, seed) + 0.05 * noise(seen.u / 8, seen.v / 8, seed + 1)
    return tones("scale", np.clip(value - 0.12, 0.02, 0.97))


def bloodied(seen, colours, where, seed, wet=0.0):
    """Old blood in runs, over whatever is there. `where` is above 0 in its middle and below at its edge."""
    runs = 0.35 * noise(seen.u / 1.8, seen.v / 7.0, seed) + 0.25 * noise(seen.u / 4.0, seen.v / 4.0, seed + 1)
    on = seen.mask & (np.asarray(where) + runs > 0)
    value = shade(seen, 0.32 + wet, 0.80) + 0.10 * noise(seen.u / 2, seen.v / 3, seed + 2)
    colours[on] = tones("gore", np.clip(value, 0.02, 0.97))[on]
    return colours


def frosted(seen, colours, amount, seed):
    """Rime on everything that faces the sky, thinning out downwards in grains."""
    up = -seen.normal[..., 1]
    crust = up + 0.30 * noise(seen.u / 1.5, seen.v / 1.5, seed) + 0.34 * noise(seen.u / 5.0, seen.v / 5.0, seed + 1)
    on = seen.mask & (crust > 1.12 - amount)
    value = 0.10 + 0.95 * (seen.light - 0.25) + 0.5 * (crust - 1.12 + amount)
    colours[on] = tones("frost", np.clip(value, 0.05, 0.98))[on]
    return colours


# ---- shapes -----------------------------------------------------------------------------------------

def limb(look, points, radii, part, paint, nearer=0.0, ends=(1.0, 1.0), detail=(200, 130)):
    """A round piece along a bent line. `radii` are spread evenly over it; paint(seen, share) gives its
    colours, share running from 0 to 1. `ends` tells how round the two ends are."""
    points = np.asarray(points, float)
    long = np.linalg.norm(np.diff(points, axis=0), axis=1).sum()
    shares = np.linspace(0, 1, len(radii))
    surface, length = tube(points, lambda u: np.interp(u / long, shares, radii))
    seen = see(look.view, surface, *grid(-radii[0] * ends[0], length + radii[-1] * ends[1], -np.pi, np.pi, *detail), both_sides=True)
    share, turn = seen.u / length, seen.v
    seen.v = turn * float(np.mean(radii))
    look.figure.add(seen, paint(seen, share), part, nearer)
    return seen


def lump(look, bone, middle, radii, part, paint, nearer=0.0, square=1.0):
    """A ball, or a rounded box for `square` below 1. paint(seen, around, up) gets the angle from its
    front and the height from -1 to 1."""
    power = 2.0 / square

    def shape(a, b):
        way = np.stack([np.cos(b) * np.cos(a), np.cos(b) * np.sin(a), np.sin(b)], -1)
        return way / ((np.abs(way) ** power).sum(-1, keepdims=True) ** (1 / power))

    seen = see(look.view, lambda a, b: bone.at(shape(a, b) * radii + middle), *grid(-np.pi, np.pi, -np.pi / 2, np.pi / 2, 300, 190))
    around, up = seen.u, np.sin(seen.v)
    seen.u, seen.v = seen.u * max(radii[0], radii[1]), seen.v * radii[2]
    look.figure.add(seen, paint(seen, around, up), part, nearer)
    return seen


def trunk(look, bone, ups, wides, deeps, part, paint, nearer=0.0, torn=0.0, seed=0, out=0.0):
    """Something around the body: at the heights `ups`, from below, it is so wide and so deep. Its lower
    edge may be torn. paint(seen, angle, up), the angle counted from the front to its right hand."""
    def surface(angle, up):
        wide, deep = np.interp(up, ups, wides) + out, np.interp(up, ups, deeps) + out
        return bone.at(np.stack([deep * np.cos(angle), wide * np.sin(angle), up + 0 * angle], -1))

    seen = see(look.view, surface, *grid(-np.pi, np.pi, ups[0], ups[-1], 420, max(60, int((ups[-1] - ups[0]) * 5))), both_sides=torn > 0)
    angle, up = seen.u, seen.v
    if torn:
        strip = angle * 2.6 + seed
        teeth = np.abs((strip % 1) - 0.5) * 2
        depth = 0.35 + 0.65 * np.abs(np.sin(np.floor(strip) * 2.4 + seed))
        seen.mask &= up > ups[0] + torn * (1 - depth) + torn * teeth**1.4 * depth
    seen.u, seen.v = angle * 13, up
    look.figure.add(seen, paint(seen, angle, up), part, nearer)
    return seen


def icicles(look, places, lengths, part, nearer=2.0):
    """They hang straight down, whatever they hang from."""
    for place, length in zip(places, lengths):
        x, y, depth = on_screen(look.view, np.asarray(place, float))
        x, y = int(np.floor(x)), int(np.floor(y))
        for row in range(int(length)):
            wide = 2 if row < length * 0.45 else 1
            for column in range(wide):
                at = (y + row, x + column)
                if 0 <= at[0] < kit.CELL and 0 <= at[1] < kit.CELL and look.figure.depth[at] < depth + nearer:
                    look.figure.cells[at] = RAMP["frost"][3 if column == 0 and row < length * 0.7 else 1]
                    look.figure.depth[at], look.figure.part[at] = depth + nearer, part


LUMA = PALETTE @ np.array([0.30, 0.55, 0.15]) / 255


def lit_by_fire(figure, x, y, radius, power=1.0):
    """What is close to embers takes their colour."""
    rows, columns = np.mgrid[0 : kit.CELL, 0 : kit.CELL]
    far = np.hypot(columns - x, (rows - y) * 1.1) / radius
    close = np.clip(1 - far, 0, 1) * power
    solid = figure.cells >= 0
    hot = np.isin(figure.cells, RAMP["ember"])
    on = solid & ~hot & (close + 0.16 * noise(columns / 2.0, rows / 2.0, 7) > 0.28)
    luma = LUMA[np.maximum(figure.cells, 0)]
    value = luma * 1.5 + 0.62 * close - 0.12
    figure.cells[on] = tones("burnt", np.clip(value, 0, 0.99))[on]


def ember_glow(seen, heat, seed):
    """The colours of a fire: `heat` is 1 in its middle and 0 at its edge."""
    value = heat + 0.16 * noise(seen.u / 1.6, seen.v / 1.6, seed)
    return tones("ember", np.clip(value, 0.02, 0.98))


def finish(figure, sky=0.62):
    """The same in the pixels of the world, with the lines that the people have."""
    kit.drop_specks(figure, 5)
    cells, depth, part = small.halve(figure.cells, figure.depth, figure.part)
    cells = small.part_lines(small.calm(small.fewer_tones(cells)), depth, part)
    return small.outline(cells, int(len(cells) * sky))


