"""Clothes and heads that not everybody has. Each function dresses a `Wearer`."""
from dataclasses import dataclass

import numpy as np

import body
from body import COLLAR, WAYS, down_filled, seams, unit, woven
from colours import BLACK, INK, RAMP
from kit import CELL, SIDES, grid, noise, on_screen, see, shifted, tones

EPAULETTE, PACK, MAT, APRON, GOGGLES, LAMP, FLAP, BRIM, TAIL, TOOL = range(19, 29)


# ---- cloth around the trunk -------------------------------------------------------------------------

@dataclass(frozen=True)
class Cut:
    """The shape of a coat: how far down it goes, how wide and deep it is, how far it flares below."""

    hem: float = 24.0
    wide: float = 1.0
    deep: float = 1.0
    flare: float = 0.95
    top: float = 58.0

    def full(self, up):
        return np.interp(up, [self.hem, 24.1, 28, 39, 50, 55, 58], [self.flare, 0.97, 1.0, 1.03, 0.94, 0.74, 0.35])

    def at(self, angle, up, out=0.0):
        """The spot of the cloth at an angle from the front, to his right hand, and a height."""
        full = self.full(up)
        return np.stack([1.0 + (13.8 * self.deep * full + out) * np.cos(angle), (15.2 * self.wide * full + out) * np.sin(angle), up + 0.0 * angle], -1)


def garment(w, cut, paint, part=body.TORSO, angles=(-np.pi, np.pi), ups=None, out=0.0, nearer=0.0):
    """Cloth that follows the trunk. paint(seen, angle, up) gives its colours."""
    low, high = ups or (cut.hem, cut.top)

    def surface(angle, up):
        places = cut.at(angle, up, out)
        places[..., 2] += w.breath * np.clip((up - 24) / 34, 0, 1)
        return w.chest.at(places)

    around = max(120, round(420 * (angles[1] - angles[0]) / (2 * np.pi)))
    seen = see(w.view, surface, *grid(*angles, low, high, around, max(24, round((high - low) * 4.8))))
    angle, up = seen.u, seen.v
    seen.u, seen.v = angle * 13, up
    w.figure.add(seen, paint(seen, angle, up), part, nearer)
    return seen


def faces_viewer(w, outward, least=0.2):
    if w.lying:
        return outward[0] > 0.3
    (f, r), way = WAYS[w.view], unit(np.asarray(outward) @ w.chest.axes)
    return way[0] * f + way[1] * r > least


def stamp_on(w, place, outward, drawn, least=0.2, behind=6.0):
    """A small drawing with its middle on a spot of the body, if that spot can be seen."""
    if not faces_viewer(w, outward, least):
        return
    x, y, depth = on_screen(w.view, w.chest.at(place))
    x, y = int(np.floor(x)) - drawn.shape[1] // 2, int(np.floor(y)) - drawn.shape[0] // 2
    here = w.figure.depth[y : y + drawn.shape[0], x : x + drawn.shape[1]]
    w.figure.stamp(x, y, np.where(here < depth + behind, drawn, -1))


BUTTON = np.array([[1, 1, 0], [1, 0, 0], [0, 0, -9]])


def button(w, cut, angle, up, ramp="brass"):
    drawn = np.where(BUTTON >= 0, RAMP[ramp][np.maximum(BUTTON, 0)], INK)
    stamp_on(w, cut.at(np.float64(angle), np.float64(up), 0.4), [np.cos(angle), np.sin(angle), 0], drawn, 0.3)


def buckle(w, cut, angle, up, wide=6, high=7, ramp="brass", place=None):
    drawn = np.full((high, wide), RAMP[ramp][0])
    drawn[0], drawn[:, 0] = RAMP[ramp][1], RAMP[ramp][1]
    drawn[2:-2, 2:-2] = INK
    if min(wide, high) < 5:
        drawn[1:-1, 1:-1] = INK
    place = cut.at(np.float64(angle), np.float64(up), 1.0) if place is None else place
    stamp_on(w, place, [np.cos(angle), np.sin(angle), 0], drawn, 0.3)


def belt(w, cut, up, high=4.2, ramp="dark", angles=(-np.pi, np.pi)):
    def paint(seen, angle, height):
        colours = woven(seen, 91, ramp, dim=-0.03)
        colours[(height > up + high / 2 - 1.1) | (height < up - high / 2 + 1.1)] = BLACK
        return colours

    garment(w, cut, paint, body.STRAP, angles, (up - high / 2, up + high / 2), 0.9, 0.5)


def band_over(w, cut, start, end, ramp, half=2.4, out=0.9, part=body.STRAP, edges=True, nearer=0.5):
    """A strap over the trunk from one (angle, height) to another."""
    def surface(along, across):
        angle = start[0] + along * (end[0] - start[0]) + across * 0.05 * np.sign(end[0] - start[0] + 1e-6) * np.sign(start[1] - end[1])
        up = start[1] + along * (end[1] - start[1]) + across * 0.7 * abs(end[0] - start[0]) / 1.6
        if abs(end[0] - start[0]) < 0.5:
            angle = start[0] + along * (end[0] - start[0]) + across / 13.0
        return w.chest.at(cut.at(angle, up, out))

    seen = see(w.view, surface, *grid(0, 1, -half, half, 300, 60), both_sides=True)
    along, across = seen.u, seen.v
    seen.u = along * 30
    colours = woven(seen, 95, ramp, dim=-0.05)
    if edges:
        colours[np.abs(across) > half - 0.75] = BLACK
    w.figure.add(seen, colours, part, nearer=nearer)


# ---- collars ----------------------------------------------------------------------------------------

def loft(w, t, inner, outer, paint, part=COLLAR, thick=2.0, nearer=5.0, ragged=0.0, reach=1.0, behind_from=0.0):
    """Cloth between two curves around the neck, each a list of (forward, aside, up) for the angles t from
    the front. It lies the same on both sides."""
    t = np.asarray(t, float)
    inner, outer = np.array(inner, float).T, np.array(outer, float).T

    def surface(angle, across):
        a, side = np.abs(angle), np.sign(angle)
        s = across
        if ragged:
            teeth = np.abs(((a * 3.1 + 0.2 * side) % 1) - 0.5) * 2 + 0.6 * np.abs(((a * 6.3 + 0.4) % 1) - 0.5) * 2
            s = across * (1 + ragged * (teeth - 0.8) * np.clip(across * 3 - 1.8, 0, 1))
        pick = lambda i: np.interp(a, t, inner[i]) * (1 - s) + np.interp(a, t, outer[i]) * s
        bulge = np.sin(np.pi * np.clip(s, 0, 1)) ** 0.8 * thick
        return w.chest.at(np.stack([pick(0) + bulge * np.cos(a), side * (pick(1) + bulge * np.sin(a)), pick(2) + bulge * 0.6 + w.breath], -1))

    around, across = grid(t[0], 2 * np.pi - t[0], 0, reach, 900, 160)
    seen = see(w.view, surface, np.where(around > np.pi, around - 2 * np.pi, around), across, both_sides=True)
    if w.view in (3, 4) and behind_from:
        seen.mask &= np.abs(seen.u) > behind_from
    angle, across = seen.u, seen.v
    seen.u, seen.v = angle * 12, across * 12
    w.figure.add(seen, paint(seen, angle, across), part, nearer)
    return seen


def epaulettes(w, shoulder, cloth="dark"):
    """Boards with a brass edge that lie on the shoulders, over the sleeves."""
    for side in (1, -1):
        def surface(out, along):
            return w.chest.at(np.stack([along, side * (shoulder - 6.8 + out), 61.6 - 0.030 * out**2 + w.breath * 0.6], -1))

        seen = see(w.view, surface, *grid(0, 11.0, -4.8, 4.8, 120, 90), both_sides=True)
        out, along = seen.u, seen.v
        colours = woven(seen, 97, cloth, dim=-0.12)
        edge = (np.abs(along) > 3.3) | (out > 9.6)
        colours[edge] = np.where(seen.light > 0.7, RAMP["brass"][1], RAMP["brass"][0])[edge]
        w.figure.add(seen, colours, EPAULETTE, nearer=4.0)
        stamp_on(w, [0, side * (shoulder - 3.0), 62.0], [0.5, side * 0.4, 1], np.array([[RAMP["brass"][1]] * 2, [RAMP["brass"][0]] * 2]), -2)


# ---- heads ------------------------------------------------------------------------------------------

def bald(w, ramp, size=1.0, lift=6.0):
    """A bare head. The face is drawn on it afterwards."""
    surface, uv = body.ball([0.6, 0, lift], [9.3 * size, 8.7 * size, 10.6 * size], 0.84)
    seen = see(w.view, lambda a, b: w.head.at(surface(a, b)), *uv)
    value = 0.50 + 0.85 * (seen.light - 0.62) + 0.05 * noise(seen.u * 5, seen.v * 5, 4)
    w.figure.add(seen, tones(ramp, np.clip(value, 0.02, 0.99)), body.HEAD)


def beard(w, ramp, middle=(2.8, 0, -7.0), radii=(8.0, 7.2, 6.6)):
    surface, uv = body.ball(middle, radii)
    seen = see(w.view, lambda a, b: w.head.at(surface(a, b)), *uv)
    value = 0.45 + 0.6 * (seen.light - 0.5) + 0.15 * noise(seen.u * 8, seen.v * 3, 6)
    w.figure.add(seen, tones(ramp, np.clip(value, 0, 0.99)), body.HEAD, nearer=0.3)
