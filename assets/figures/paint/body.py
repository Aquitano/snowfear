"""The parts of a dressed body and how each of them is painted."""
from dataclasses import dataclass

import numpy as np

from colours import BLACK, INK, RAMP
from kit import SIDES, CELL, Lying, grid, noise, on_screen, see, shifted, tones

TORSO, HOOD, HEAD, FACE, SCARF, BAG, STRAP, RIGHT_ARM, LEFT_ARM, RIGHT_HAND, LEFT_HAND = range(11)
RIGHT_LEG, LEFT_LEG, RIGHT_BOOT, LEFT_BOOT, WEAPON, FOLD_PART, SHELL, COLLAR, FLAP = range(11, 20)
# What somebody has earned and put on over everything else.
WORN = 40
WAIST = 24.0
# Pieces of a hat that lie over the face.
OVER_BROW = [FOLD_PART, FLAP]
# Pieces that stand up around the neck and hide a part of it.
AROUND_NECK = [HOOD, COLLAR]


def unit(v):
    v = np.asarray(v, float)
    return v / (np.linalg.norm(v) + 1e-9)


class Frame:
    """The chest: moved, turned to its right, bent forward and tipped to its right around the waist."""

    def __init__(self, shift=(0, 0, 0), turn=0.0, lean=0.0, tip=0.0):
        self.origin = np.array([0, 0, WAIST]) + shift
        c, s = np.cos(turn), np.sin(turn)
        f, r, u = np.array([c, s, 0]), np.array([-s, c, 0]), np.array([0, 0, 1.0])
        c, s = np.cos(lean), np.sin(lean)
        f, u = f * c - u * s, u * c + f * s
        c, s = np.cos(tip), np.sin(tip)
        self.axes = np.stack([f, r * c - u * s, u * c + r * s])

    def at(self, places):
        """Places counted from between the feet when he stands upright."""
        return self.origin + (np.asarray(places, float) - [0, 0, WAIST]) @ self.axes


def seams(seen, *pieces):
    """The pixels where one piece of cloth meets the next, one pixel wide whatever the view."""
    line = np.zeros_like(seen.mask)
    for piece in pieces:
        for dx, dy in ((0, 1), (1, 0)):
            line |= seen.mask & shifted(seen.mask, dx, dy, False) & (shifted(piece, dx, dy, 0) != piece)
    return line


def beside(line, dx, dy):
    return shifted(line, dx, dy, False) & ~line


def patches(seen, seed, du, dv):
    return 0.6 * noise(seen.u / du, seen.v / dv, seed) + 0.4 * noise(seen.u / du * 2.1 + 9, seen.v / dv * 1.7, seed + 7)


def checks(seen):
    """The darker stripes of a plaid, crossing each other on the cloth."""
    along, across = (seen.u / 8.6) % 1 < 0.27, ((seen.v + 2) / 8.8) % 1 < 0.27
    return 0.16 * along + 0.15 * across


def tartan(seen, colours, ramp):
    """The thin crossed lines of a checked shirt, on the slant."""
    a, b = seen.u + 0.45 * seen.v, seen.v - 0.45 * seen.u
    line = ((a % 6.6) < 1.25) | ((b % 6.6) < 1.25)
    colours[seen.mask & line] = RAMP[ramp][np.where(seen.light > 0.62, 1, 0)][seen.mask & line]


def worn(seen, seed, creases=1.0):
    """What use has done to cloth: dirt in blots, creases with a light upper edge, a few scuffs."""
    if not seen.from_behind:
        return 0.0
    blot = noise(seen.u / 6.5, seen.v / 7.5, seed + 301) + 0.5 * noise(seen.u / 2.4, seen.v / 2.6, seed + 302)
    way = seen.u * 0.17 + seen.v * 0.24 + 1.5 * noise(seen.u / 11, seen.v / 11, seed + 303)
    crease = (way % 1) * 6.2
    there = noise(seen.u / 9, seen.v / 9, seed + 304) > 0.05
    scuff = noise(seen.u / 1.6, seen.v / 1.8, seed + 305) > 0.86
    return -0.13 * (blot > 0.55) + 0.10 * scuff + creases * there * (-0.17 * (crease < 1.1) + 0.11 * ((crease >= 1.1) & (crease < 2.1)))


def down_filled(seen, puff, share, seam, seed, dim=0.0, ramp="jacket"):
    """Quilted cloth: each puff is lit at its upper part and sinks into the seam below it.

    puff: number of the puff in each pixel, share: 0 at its upper seam, 1 at the lower one."""
    swell = np.interp(share, [0, 0.18, 0.5, 0.8, 1], [-0.07, 0.03, 0.05, -0.03, -0.16])
    value = 0.6 + 0.42 * (seen.light - 0.5) + swell + 0.055 * patches(seen, seed, 4.2, 3.4) - dim + worn(seen, seed, 0.35)
    if seen.from_behind:
        # The seams pucker the cloth beside them, and their upper edge catches the light.
        pucker = (seen.u + 2.2 * noise(seen.u / 5, seen.v / 9, seed + 311)) % 5.4 < 1.2
        value = value - 0.12 * pucker * ((share < 0.26) | (share > 0.80)) + 0.09 * ((share > 0.12) & (share < 0.24) & ~pucker)
    colours = tones(ramp, np.clip(value, 0.18, 0.99))
    colours[beside(seam, 0, 1) & (value < 0.62)] = RAMP[ramp][1]
    colours[seam] = np.where(seen.light[seam] > 0.62, RAMP[ramp][0], INK)
    return colours


def woven(seen, seed, ramp, fold=0.0, dim=0.0):
    """Smooth heavy cloth: broad quiet tones, with folds where `fold` goes down to -1."""
    value = 0.50 + 0.52 * (seen.light - 0.52) + 0.05 * patches(seen, seed, 5.0, 4.4) + 0.30 * np.asarray(fold) - dim + worn(seen, seed)
    return tones(ramp, np.clip(value, 0.02, 0.97))


# ---- jacket -------------------------------------------------------------------------------------

HEM, TOP = 24.0, 58.0
LEVELS = [HEM - 1, 32.0, 41.0, 49.5, TOP + 3]


def torso(figure, direction, chest, coat, breath=0.0, wide=1.0, deep=1.0, plaid=False):
    def surface(angle, up):
        share = (up - HEM) / (TOP - HEM)
        full = np.interp(share, [0, 0.12, 0.45, 0.75, 0.9, 1], [0.93, 1.0, 1.03, 0.94, 0.74, 0.35])
        level = np.interp(up, LEVELS, range(len(LEVELS)))
        full = full * (1 + 0.035 * np.sin(np.pi * (level % 1))) * (1 + 0.03 * breath * share)
        return chest.at(np.stack([1.0 + 13.8 * deep * full * np.cos(angle), 15.2 * wide * full * np.sin(angle), up + breath * share], -1))

    seen = see(direction, surface, *grid(-np.pi, np.pi, HEM, TOP, 420, 160))
    angle, up = seen.u, seen.v
    level = np.interp(up, LEVELS, range(len(LEVELS)))
    puff = np.floor(level).astype(int)
    front = np.abs(angle) < 1.9
    panel = np.digitize(angle, [-2.0, -1.0, -0.13, 0.15, 1.0, 2.0])
    placket = np.abs(angle - 0.01) < 0.14
    across = seams(seen, puff) & ~placket
    lengthwise = seams(seen, np.where(front, panel, 9 + (np.abs(angle) > 1.9)))
    seen.u, seen.v = angle * 13, up
    # Where the coat turns away its lengthwise seams would crowd into one black stripe.
    lengthwise &= seen.normal[..., 2] > 0.42
    seam = across | (lengthwise & (front | (up < 50)))
    colours = down_filled(seen, puff, 1 - level % 1, seam, 11, dim=checks(seen) if plaid else 0.0, ramp=coat)
    # The two edges of the flap over the zip are the deepest lines of the jacket.
    colours[lengthwise & (np.abs(angle) < 0.3)] = INK
    colours[seen.mask & (up < HEM + 1.6)] = RAMP[coat][1]
    figure.add(seen, colours, TORSO)
    return seen


def strap(figure, direction, chest):
    """From the left shoulder to the right hip, in front and behind."""
    for back in (False, True):
        def surface(along, across):
            angle = -0.62 + along * 1.62
            up = 57 - along * 23 + across * 0.75
            angle = angle + across * 0.045
            if back:
                angle = np.pi - angle
            share = (up - HEM) / (TOP - HEM)
            full = np.interp(share, [0, 0.12, 0.45, 0.75, 0.9, 1], [0.93, 1.0, 1.03, 0.94, 0.78, 0.5]) * 1.06
            return chest.at(np.stack([1.0 + 13.8 * full * np.cos(angle), 15.2 * full * np.sin(angle), up], -1))

        seen = see(direction, surface, *grid(0, 1, -2.6, 2.6, 300, 60), both_sides=True)
        # The far half of the ring lies behind the body and is hidden by it.
        value = 0.45 + 0.5 * (seen.light - 0.5) + 0.12 * noise(seen.u * 9, seen.v, 5)
        colours = tones(RAMP["dark"][:4], value)
        colours[np.abs(seen.v) > 1.9] = BLACK
        figure.add(seen, colours, STRAP, nearer=0.5)


# ---- arms ---------------------------------------------------------------------------------------

UPPER_ARM, FOREARM = 10.4, 9.6


def bend(shoulder, hand, toward, first=UPPER_ARM, second=FOREARM):
    """The joint between two bones, bent toward a side; and the end if the target is out of reach."""
    shoulder, hand = np.asarray(shoulder, float), np.asarray(hand, float)
    reach = hand - shoulder
    distance = np.clip(np.linalg.norm(reach), abs(first - second) + 0.5, first + second - 0.05)
    way = unit(reach)
    along = (distance**2 + first**2 - second**2) / (2 * distance)
    aside = np.sqrt(max(first**2 - along**2, 0))
    toward = np.asarray(toward, float)
    toward = unit(toward - way * (toward @ way))
    return shoulder + way * along + toward * aside, shoulder + way * distance


def tube(points, radius):
    """A surface around a bent line. u runs along it in pixels, v around it; the ends are round."""
    points = np.asarray(points, float)
    # Rounded at the joints, so that a sleeve bends like cloth and not like a pipe.
    fine = np.concatenate([np.linspace(a, b, 40, endpoint=False) for a, b in zip(points, points[1:])] + [points[-1:]])
    padded = np.concatenate([np.repeat(fine[:1], 8, 0), fine, np.repeat(fine[-1:], 8, 0)])
    line = np.stack([np.convolve(padded[:, i], np.ones(17) / 17, "valid") for i in range(3)], -1)
    line[0], line[-1] = fine[0], fine[-1]
    far = np.r_[0, np.cumsum(np.linalg.norm(np.diff(line, axis=0), axis=1))]
    length = far[-1]

    def surface(u, v):
        inside = np.clip(u, 0, length)
        center = np.stack([np.interp(inside, far, line[:, i]) for i in range(3)], -1)
        ahead = np.stack([np.interp(np.minimum(inside + 2, length), far, line[:, i]) for i in range(3)], -1)
        behind = np.stack([np.interp(np.maximum(inside - 2, 0), far, line[:, i]) for i in range(3)], -1)
        way = ahead - behind
        way /= np.linalg.norm(way, axis=-1, keepdims=True) + 1e-9
        side = np.cross(way, np.array([0.13, 0.05, 1.0]) if abs(unit(line[-1] - line[0])[2]) < 0.9 else np.array([1.0, 0.1, 0.0]))
        side /= np.linalg.norm(side, axis=-1, keepdims=True) + 1e-9
        other = np.cross(way, side)
        r = radius(inside)
        over = np.where(u < 0, u, np.where(u > length, u - length, 0))
        slim = np.sqrt(np.clip(1 - (over / np.maximum(r, 0.1)) ** 2, 0, 1))
        ring = side * np.cos(v)[..., None] + other * np.sin(v)[..., None]
        return center, ring * (r * slim)[..., None] + way * over[..., None]

    return surface, length


@dataclass(frozen=True)
class Sleeves:
    """What the arms are dressed in. `kind` is one of the painters below."""

    ramp: str
    kind: str = "quilted"
    # A band around the right upper arm, or a patch sewn on it.
    band: str | None = None
    patch: str | None = None
    thick: float = 1.0
    plaid: bool = False
    # The sleeve underneath, where the one above ends in rags, and an older one that shows between.
    under: str = "dark"
    torn: str | None = None


# Where the seams run around a sleeve, as shares of its length.
SHARES = {"quilted": [-0.5, 0.02, 0.36, 0.70, 1.0], "plain": [-0.6, 0.62, 1.0], "rags": [-0.6, 1.2, 1.4]}


def sleeve(figure, direction, shoulder, elbow, wrist, part, wears, right):
    """A sleeve from the shoulder to the cuff."""
    if wears.kind == "rags":
        return ragged_sleeve(figure, direction, shoulder, elbow, wrist, part, wears, right)
    shares = np.array(SHARES[wears.kind])
    band = wears.band if right else None
    length = np.linalg.norm(elbow - shoulder) + np.linalg.norm(wrist - elbow)
    edges = shares * length

    def quilted(u):
        level = np.interp(u, edges, range(len(edges)))
        r = np.interp(u / length, [0, 0.2, 0.55, 0.85, 1], [9.2, 10.1, 9.8, 9.0, 7.7]) * wears.thick
        return r * (0.965 + 0.075 * np.sin(np.pi * np.clip(level % 1, 0, 1)) ** 0.7)

    def plain(u):
        # The cuff is turned up, so it stands out from the sleeve.
        return np.interp(u / length, [0, 0.2, 0.45, 0.6, 0.64, 0.95, 1], [9.0, 9.8, 9.2, 8.5, 9.4, 9.0, 7.8]) * wears.thick

    surface, length = tube([shoulder, elbow, wrist], quilted if wears.kind == "quilted" else plain)
    seen = see(direction, surface, *grid(-9 * wears.thick, length + 1.6, -np.pi, np.pi, 260, 220), both_sides=True)
    along = seen.u
    level = np.interp(along, shares * length, range(len(shares)))
    puff = np.floor(np.minimum(level, len(shares) - 1.01)).astype(int)
    seam = seams(seen, puff)
    spot = patch_spot(seen, surface, length, shoulder, right) if wears.patch and right else None
    seen_v = seen.v
    seen.v = seen_v * 9
    if wears.kind == "quilted":
        colours = down_filled(seen, puff, level % 1, seam, 23 + part, dim=checks(seen) if wears.plaid else 0.0, ramp=wears.ramp)
        # The seams around the upper arm are shallow, the one above the cuff is deep.
        shallow = seam & (puff < (1 if band is None else 2))
        colours[shallow] = RAMP[wears.ramp][1]
    else:
        crease = np.exp(-(((along / length - 0.42 - 0.05 * np.sin(seen_v * 2)) / 0.035) ** 2)) * (np.sin(seen_v + part) > -0.2)
        if wears.plaid:
            # A shirt: it hangs in folds that run around the arm, and gathers above the cuff.
            folds = np.sin(along * 0.62 + 1.3 * np.sin(seen_v + part) + 0.8 * noise(along / 4, seen_v * 2, 43))
            crease = 0.55 * crease + 0.30 * (folds < -0.80) - 0.30 * (folds > 0.70)
        colours = woven(seen, 23 + part, wears.ramp, fold=-0.9 * crease)
        if wears.plaid:
            tartan(seen, colours, wears.ramp)
        colours[seam] = INK
    if band is not None:
        # A band of cloth that throws light back, sewn around the upper arm.
        on = seen.mask & (puff == 1)
        value = 0.56 + 0.75 * (seen.light - 0.55) + 0.10 * patches(seen, 31, 3.2, 3.0)
        colours[on] = tones(band, np.clip(value, 0.05, 0.99))[on]
        colours[on & (seen.light < 0.34)] = RAMP[band][0]
    if spot is not None:
        sewn_on(seen, colours, spot, wears.patch)
    colours[seen.mask & (along > length + 0.5)] = INK
    figure.add(seen, colours, part)
    return seen


def patch_spot(seen, surface, length, shoulder, right):
    """Whether a pixel lies on the square of cloth that is sewn on the outside of the upper arm."""
    out = surface(seen.u, seen.v)[1]
    out = out / (np.linalg.norm(out, axis=-1, keepdims=True) + 1e-9)
    outward = unit([0.35, 1.0 if right else -1.0, 0.25])
    side = np.cross(outward, [0, 0, 1.0])
    across = np.arcsin(np.clip(out @ side, -1, 1)) * 9.5 - 0.10 * (seen.u - length * 0.2)
    return seen.mask & (out @ outward > 0.25) & (np.abs(across) < 5.2) & (np.abs(seen.u - length * 0.16) < 5.4)


def sewn_on(seen, colours, spot, ramp):
    if spot.sum() < 14:
        # Of a patch seen from its edge only the seam would be left.
        return
    value = 0.42 + 0.7 * (seen.light - 0.5) + 0.10 * patches(seen, 81, 3.0, 3.0)
    colours[spot] = tones(RAMP[ramp][:4], np.clip(value, 0.1, 0.99))[spot]
    for dx, dy in SIDES:
        colours[seen.mask & ~spot & shifted(spot, dx, dy, False)] = INK


def ragged_sleeve(figure, direction, shoulder, elbow, wrist, part, wears, right):
    """A sleeve that has torn off below the elbow, over a narrower one."""
    surface, length = tube([shoulder, elbow, wrist], lambda u: np.interp(u / 20, [0, 0.5, 1], [7.0, 7.6, 7.0]) * wears.thick)
    seen = see(direction, surface, *grid(-3, length + 1.6, -np.pi, np.pi, 260, 220), both_sides=True)
    seen.v, turn = seen.v * 7, seen.v
    wraps = np.sin(seen.u * 1.35 + 1.2 * np.sin(turn))
    colours = woven(seen, 27 + part, wears.under, fold=np.where(wraps < -0.72, -1.0, 0.0))
    colours[seen.mask & (seen.u > length + 0.5)] = INK
    figure.add(seen, colours, part)

    far = 0.80
    surface, _ = tube([shoulder, elbow, wrist], lambda u: np.interp(u / length, [0, 0.25, 0.7, 1], [9.4, 10.2, 10.4, 11.4]) * wears.thick)
    seen = see(direction, surface, *grid(-9.4 * wears.thick, length * 1.12, -np.pi, np.pi, 280, 260), both_sides=True)
    turn = seen.v
    teeth = np.abs(((turn * 1.45 + part) % 1) - 0.5) * 2 + 0.55 * np.abs(((turn * 2.9 + 0.3) % 1) - 0.5) * 2
    seen.mask &= seen.u < length * far + 6.5 * (teeth - 0.55)
    spot = patch_spot(seen, surface, length, shoulder, right) if wears.patch and right else None
    seen.v = turn * 9
    colours = woven(seen, 23 + part, wears.ramp, fold=0.35 * np.sin(turn * 5.8 + seen.u * 0.25) * np.clip(seen.u / length, 0, 1))
    if wears.torn:
        older = seen.u > length * (0.40 + 0.13 * teeth)
        value = 0.62 + 0.5 * (seen.light - 0.5) + 0.12 * np.sin(turn * 5.8)
        colours[older] = tones(wears.torn, np.clip(value, 0.05, 0.99))[older]
        colours[seams(seen, older.astype(int))] = INK
    if spot is not None:
        sewn_on(seen, colours, spot, wears.patch)
    figure.add(seen, colours, part, nearer=0.6)
    return seen


def mitten(figure, direction, wrist, way, part, fist=False, thumb=None, nearer=-1.0, ramp="dark", size=1.0):
    """A thick mitten. `way` is where the hand points, `thumb` the side of the thumb."""
    way = unit(way)
    side = unit(np.cross(way, [0.1, 0.0, 1.0] if abs(way[2]) < 0.9 else [1.0, 0, 0]))
    up = np.cross(side, way)
    long, wide = (5.6, 5.6) if fist else (7.4 * size, 6.3 * size)
    center = wrist + way * (4.4 if fist else 4.8)

    def surface(a, b):
        ball = np.stack([np.sin(b), np.cos(b) * np.cos(a), np.cos(b) * np.sin(a)], -1)
        ball = np.sign(ball) * np.abs(ball) ** 0.88
        return center, way * (ball[..., :1] * long) + side * (ball[..., 1:2] * wide) + up * (ball[..., 2:] * wide * 0.95)

    seen = see(direction, surface, *grid(-np.pi, np.pi, -np.pi / 2, np.pi / 2, 200, 120))
    value = 0.50 + 0.66 * (seen.light - 0.45)
    # The fingers of a closed hand lie side by side.
    finger = np.floor(np.cos(seen.v) * np.sin(seen.u) * 1.9 + 0.5).astype(int)
    grooves = seams(seen, np.where(np.sin(seen.v) > -0.25, finger, 0)) if fist else np.zeros_like(seen.mask)
    seen.u, seen.v = seen.u * 6, seen.v * 6
    value += 0.09 * patches(seen, 41 + part, 3.0, 3.4)
    colours = tones(RAMP[ramp][:4], np.clip(value, 0, 0.99))
    colours[grooves] = INK
    figure.add(seen, colours, part, nearer=nearer)
    if thumb is not None:
        thumb = unit(thumb)
        root = wrist + way * 3.6 + thumb * 5.0

        def nub(a, b):
            ball = np.stack([np.sin(b), np.cos(b) * np.cos(a), np.cos(b) * np.sin(a)], -1)
            return root, way * (ball[..., :1] * 4.6 + 0.5) + side * (ball[..., 1:2] * 2.9) + up * (ball[..., 2:] * 2.9)

        seen = see(direction, nub, *grid(-np.pi, np.pi, -np.pi / 2, np.pi / 2, 120, 90))
        colours = tones(RAMP[ramp][:4], np.clip(0.4 + 0.7 * (seen.light - 0.45), 0, 0.99))
        ahead = seen.mask & (seen.depth > figure.depth)
        edge = ahead & ~(shifted(ahead, 0, -1, False) & shifted(ahead, 1, 0, False) & shifted(ahead, -1, 0, False) & shifted(ahead, 0, 1, False))
        colours[edge & (figure.part == part)] = BLACK
        figure.add(seen, colours, part, nearer=nearer + 0.6)


# ---- hood, scarf, head ----------------------------------------------------------------------------

def hood(figure, direction, chest, fur, breath=0.0, nearer=6.0, size=1.0):
    """Shaggy fur around the neck. It lies high behind, hangs on the back, and runs down the chest
    in two points."""
    t = np.array([0.42, 0.7, 1.0, 1.45, 1.95, 2.5, np.pi])  # angle from the front
    inner_f = np.array([13.8, 12.4, 9.4, 3.8, -3.2, -7.0, -8.0])
    inner_r = np.array([3.8, 6.0, 8.2, 10.4, 10.2, 6.6, 0.0])
    inner_u = np.array([44, 47.5, 52.5, 59, 65.5, 70, 71.5]) + breath
    outer_f = np.array([15.0, 15.2, 13.2, 5.2, -5.0, -11.4, -13.4])
    outer_r = np.array([5.4, 12.0, 16.2, 16.0, 14.6, 9.6, 0.0])
    outer_u = np.array([40.5, 45, 50, 55, 57.5, 58, 58.0]) + breath
    # A larger one stands higher behind the head and lies farther out and down on the shoulders.
    inner_f, inner_r, outer_f, outer_r = (part * size for part in (inner_f, inner_r, outer_f, outer_r))
    outer_f = outer_f * np.interp(t, [0.42, 1.0, 1.6], [1 - 0.7 * (size - 1), 1 - 0.7 * (size - 1), 1])
    # Its two points end as high on the chest as those of the small one.
    front = np.interp(t, [0.42, 1.0, 1.45], [1, 0.6, 0])
    inner_u = inner_u + (size - 1) * (20 * (t > 1.2) + 30 * front)
    outer_u = outer_u + (size - 1) * (38 * front - 16 * (1 - front))

    def surface(angle, across):
        a, side = np.abs(angle), np.sign(angle)
        # The edge is made of tufts of uneven length.
        tuft = np.interp((a * 3.7) % 1, [0, 0.7, 1], [0.0, 1.0, 0.0]) + 0.8 * np.interp((a * 6.1 + side * 0.17 + 0.3) % 1, [0, 0.3, 1], [0, 1, 0])
        width = np.interp(a, t, np.sqrt((outer_f - inner_f) ** 2 + (outer_r - inner_r) ** 2 + (outer_u - inner_u) ** 2))
        ragged = np.interp(a, [0.42, 1.0, 1.4, 1.8, 2.2], [3.6, 3.4, 1.4, 1.4, 3.4])
        s = across * (1 + ragged / (width + 2) * (tuft - 0.9) * np.clip(across * 3 - 1.6, 0, 1))
        if direction == 0:
            # Seen from the front both edges stand against something else, so both have to be torn.
            teeth = np.abs(((a * 3.4 + side * 0.21) % 1) - 0.5) * 2 + 0.7 * np.abs(((a * 6.3 + side * 0.4) % 1) - 0.5) * 2
            s = across * (1 + 7.5 / (width + 2) * (teeth - 1.0) * np.clip(across * 3 - 1.8, 0, 1)) + 2.4 / (width + 2) * (teeth - 0.4) * np.clip(1 - across * 3.4, 0, 1)
        pick = lambda inner, outer: np.interp(a, t, inner) * (1 - s) + np.interp(a, t, outer) * s
        bulge = np.sin(np.pi * np.clip(s, 0, 1)) ** 0.8
        if direction == 0:
            # Its silhouette is the top of the roll, so that has to stand up in tufts as well.
            bulge = bulge * (1 + 0.42 * (((a * 5.1 + 0.8 * across + side * 0.3) % 1) - 0.4))
        way_f, way_r = np.cos(a), np.sin(a)
        thick = np.interp(a, [0.42, 0.8, 1.6, np.pi], [0.8, 3.0, 5.0, 6.0]) * size
        return chest.at(np.stack([
            pick(inner_f, outer_f) + bulge * thick * way_f * 0.8,
            side * (pick(inner_r, outer_r) + bulge * thick * way_r * 0.8),
            pick(inner_u, outer_u) + bulge * thick * 0.75], -1))

    # From the left tip around the back to the right one.
    around, across = grid(0.42, 2 * np.pi - 0.42, 0, 1.12, 900, 160)
    seen = see(direction, surface, np.where(around > np.pi, around - 2 * np.pi, around), across, both_sides=True)
    angle, across = seen.u, seen.v
    if direction in (3, 4):
        # From behind, the points on the chest would look out past the shoulders like thorns.
        seen.mask &= np.abs(angle) > 1.25
    strands = noise(angle * 9 + across * 1.5, across * 4, 3) * 0.6 + noise(angle * 17, across * 6, 8) * 0.4
    value = 0.80 + 0.42 * (seen.light - 0.6) + 0.10 * strands * np.interp(across, [0, 0.5, 1], [0.6, 0.5, 1.6])
    value -= np.interp(across, [0, 0.08, 0.18, 0.5, 0.78, 1.05], [0.36, 0.14, 0, 0.02, 0.24, 0.5])
    # Behind, the hood lies folded: a roll around the neck and the hood itself below it.
    behind = np.clip((np.abs(angle) - 1.5) * 2, 0, 1)
    fold = 0.36 + 0.05 * np.cos(angle * 2) + 0.03 * noise(angle * 5, angle * 0, 13)
    value -= behind * 0.42 * np.exp(-(((across - fold) / 0.035) ** 2)) + behind * 0.16 * np.exp(-(((across - fold - 0.07) / 0.05) ** 2))
    # Tufts that throw a small shadow.
    tuft = (noise(angle * 6 + across * 2, across * 5, 51) > 0.80) & (across > 0.15)
    value -= 0.17 * tuft
    if direction in (0, 3, 4):
        # Tufts lie over each other like shingles, each with a dark tip below it.
        rows = across * (2.7 if direction == 0 else 3.2) + 0.5 * noise(angle * 7, across * 3, 53)
        row = np.floor(rows)
        aside = (np.abs(angle) * (5.2 if direction == 0 else 4.4) + 0.5 * (row % 2) + 0.31 * row + 0.4 * noise(angle * 5, row, 54)) % 1
        gap = (rows % 1) - (1 - np.abs(aside - 0.5) * 1.7)
        value -= 0.24 * ((gap > 0) & (gap < 0.20)) - 0.06 * ((gap < 0) & (gap > -0.3))
    colours = tones(fur, np.clip(value, 0.02, 0.99))
    figure.add(seen, colours, HOOD, nearer=nearer)
    return seen


def hood_shell(figure, direction, chest, coat, breath=0.0):
    """The hood itself, of the cloth of the coat, hanging on the back below its edge of fur."""
    def surface(a, b):
        low = np.clip(-np.sin(b), 0, 1)
        # It ends in a blunt point, as a hood does that nobody wears.
        wide = 12.2 * (1 - 0.34 * low**1.6)
        return chest.at(np.stack([
            -9.0 + 7.6 * np.cos(b) * np.cos(a) - 1.5 * low, wide * np.cos(b) ** 0.8 * np.sin(a),
            54.5 + breath + np.where(np.sin(b) > 0, 8.0, 12.5) * np.sin(b)], -1))

    seen = see(direction, surface, *grid(-np.pi, np.pi, -np.pi / 2, np.pi / 2, 260, 170))
    behind = np.where(seen.u > 0, seen.u - np.pi, seen.u + np.pi)
    level = np.interp(seen.v, [-np.pi / 2, -0.62, 0.2, np.pi / 2], [2, 1, 0, -1])
    puff = np.floor(level).astype(int)
    seam = seams(seen, puff) | seams(seen, (behind > 0).astype(int))
    seen.u, seen.v = seen.u * 10, seen.v * 10
    colours = down_filled(seen, puff, level % 1, seam, 71, dim=0.03, ramp=coat)
    figure.add(seen, colours, SHELL, nearer=3.0)


def scarf(figure, direction, chest, wool, breath=0.0):
    def surface(a, b):
        r = 8.4 + 1.2 * np.sin(b * 3.1)
        return chest.at(np.stack([
            5.6 + (r + 0.6) * np.cos(b) * np.cos(a), (r - 0.6) * np.cos(b) * np.sin(a),
            51.5 + breath + 10 * np.sin(b) - 5.0 * np.cos(a) * np.cos(b)], -1))

    seen = see(direction, surface, *grid(-np.pi, np.pi, -1.4, 1.3, 240, 140))
    fold = np.floor(seen.v * 3.2 + 0.25 * np.cos(seen.u)).astype(int)
    value = 0.62 + 0.6 * (seen.light - 0.6) + 0.10 * noise(seen.u * 4, seen.v * 5, 2)
    colours = tones(wool, np.clip(value, 0.05, 0.99))
    colours[seams(seen, fold)] = RAMP[wool][0]
    figure.add(seen, colours, SCARF)


class Head:
    """The head on its neck, turned and bowed on its own."""

    def __init__(self, chest, look=0.0, nod=0.0, breath=0.0):
        self.center = chest.at([2.0, 0, 65.0 + breath])
        c, s = np.cos(look), np.sin(look)
        chest_forward = chest.axes[0] * [1, 1, 0]
        f = unit(chest_forward)
        r = np.array([-f[1], f[0], 0])
        f, r = f * c + r * s, r * c - f * s
        u = np.array([0, 0, 1.0])
        c, s = np.cos(nod), np.sin(nod)
        self.axes = np.stack([f * c - u * s, r, u * c + f * s])

    def at(self, places):
        return self.center, np.asarray(places, float) @ self.axes


def ball(center, radii, square=1.0):
    def surface(a, b):
        p = np.stack([np.cos(b) * np.cos(a), np.cos(b) * np.sin(a), np.sin(b)], -1)
        p = np.sign(p) * np.abs(p) ** square
        return p * radii + center

    return surface, grid(-np.pi, np.pi, -np.pi / 2, np.pi / 2, 260, 160)


def skull(figure, direction, head, beard=True, skin="skin"):
    surface, uv = ball([0.4, 0, -0.5], [9.4, 8.8, 10.5])
    seen = see(direction, lambda a, b: head.at(surface(a, b)), *uv)
    colours = tones(skin, np.clip(0.55 + 0.7 * (seen.light - 0.55), 0.05, 0.95))
    hair = (np.abs(seen.u) > 1.25) | (seen.v < -0.3)
    value = 0.42 + 0.5 * (seen.light - 0.5) + 0.12 * noise(seen.u * 9, seen.v * 4, 4)
    colours[hair] = tones(np.r_[INK, RAMP["dark"][:3]], np.clip(value, 0, 0.99))[hair]
    figure.add(seen, colours, HEAD)
    if beard:
        surface, uv = ball([2.6, 0, -6.8], [8.8, 7.6, 7.4])
        seen = see(direction, lambda a, b: head.at(surface(a, b)), *uv)
        value = 0.45 + 0.6 * (seen.light - 0.5) + 0.15 * noise(seen.u * 8, seen.v * 3, 6)
        colours = tones(np.r_[INK, RAMP["dark"][:3]], np.clip(value, 0, 0.99))
        figure.add(seen, colours, HEAD, nearer=0.3)


FOLD, DOME = 12.0, 11.5


def cap(figure, direction, head):
    """A knitted cap: a dome of six gores and a ribbed edge that is folded up."""
    def dome(a, b):
        gore = np.abs(((a + 0.35) / (np.pi / 3)) % 1 - 0.5) * 2
        r = DOME * (1 - 0.035 * gore**6 * np.cos(b))
        return head.at(np.stack([
            -0.6 + r * np.cos(b) * np.cos(a), r * 0.97 * np.cos(b) * np.sin(a), 10.0 + 7.6 * np.sin(b)], -1))

    seen = see(direction, dome, *grid(-np.pi, np.pi, -0.1, np.pi / 2, 420, 160))
    gores = np.floor((seen.u + 0.35) / (np.pi / 3)).astype(int)
    seam = seams(seen, gores) & (seen.v < 1.42)
    value = 0.50 + 0.62 * (seen.light - 0.62) + 0.09 * noise(seen.u * 6, seen.v * 5, 12)
    colours = tones(RAMP["dark"], np.clip(value, 0.22, 0.85))
    colours[seam] = RAMP["dark"][0]
    figure.add(seen, colours, HEAD)

    def fold(a, b):
        r = FOLD - 0.5 * (b / 3.9) ** 4
        return head.at(np.stack([-0.6 + r * np.cos(a), r * 0.97 * np.sin(a), 7.0 + b], -1))

    seen = see(direction, fold, *grid(-np.pi, np.pi, -4.2, 4.2, 420, 90))
    rib = np.floor(seen.u * FOLD / 2.9).astype(int)
    furrow = seams(seen, rib)
    value = 0.50 + 0.5 * (seen.light - 0.5) + 0.05 * noise(rib, rib * 0, 9)
    colours = tones(RAMP["dark"], np.clip(value, 0.22, 0.75))
    colours[furrow] = np.where(value[furrow] > 0.5, RAMP["dark"][1], RAMP["dark"][0])
    upper = seen.mask & ~shifted(seen.mask, 0, -1, False)
    colours[upper] = tones(RAMP["dark"], np.clip(value + 0.28, 0.4, 0.99))[upper]
    figure.add(seen, colours, FOLD_PART, nearer=3.0)
    rim = seen.mask & (figure.part == FOLD_PART)
    above = shifted(rim, 0, 1, False) & ~rim & (figure.part == HEAD)
    figure.cells[above] = INK


def letters(skin="skin", beard="dark"):
    """What the letters of a drawn face stand for: k and i the lines, a to e the hair, 1 to 5
    the skin, m to p pale metal, x and y dark glass and the light in it."""
    signs = {".": -1, "k": BLACK, "i": INK, "x": RAMP["rim"][0], "y": RAMP["rim"][2], **dict(zip("mnop", RAMP["band"]))}
    return signs | dict(zip("abcde", RAMP[beard])) | dict(zip("12345", RAMP[skin]))


def drawing(text, letters):
    rows = [line.strip() for line in text.strip().splitlines()]
    wide = max(map(len, rows))
    return np.array([[letters[c] for c in row.ljust(wide, ".")] for row in rows])


def face(figure, direction, head, faces, name, colours):
    """Lays a drawn face on the head, under whatever hangs over the brow."""
    if name not in faces:
        return
    dx, dy, text = faces[name]
    x, y, depth = on_screen(direction, *head.at([0.0, 0, 0]))
    x, y = int(round(x)), int(round(y))
    drawn = drawing(text, colours)
    there = figure.part[y + dy : y + dy + drawn.shape[0], x + dx : x + dx + drawn.shape[1]]
    # What hangs over the brow stays. Only from the side the beard lies over the fur.
    covered = np.isin(there, OVER_BROW if name == "right" else OVER_BROW + AROUND_NECK)
    figure.stamp(x + dx, y + dy, np.where(covered, -1, drawn), HEAD, depth + 12)


def closed_eyes(figure, direction, head, forward=9.2):
    """The lids of somebody who lies there, each a short dark line across the face."""
    for side in (-3.4, 3.4):
        for along in np.linspace(-1.4, 1.4, 6):
            x, y, _ = on_screen(direction, *head.at([forward, side + along, 0.6])).astype(int)
            if figure.part[y, x] == HEAD:
                figure.cells[y, x] = RAMP["jacket"][1]


# ---- bag ------------------------------------------------------------------------------------------

def bag(figure, direction, chest, leather):
    turn = 0.92
    way, side = np.array([np.cos(turn), np.sin(turn), 0]), np.array([-np.sin(turn), np.cos(turn), 0])
    center = np.array([11.0, 13.2, 32.5])
    half_wide, half_high, deep = 6.6, 7.4, 3.2
    up = np.array([0, 0, 1.0])

    def flat(out, across, height):
        """A side of the box, its corners a little rounded."""
        slim = 1 - 0.10 * np.abs(height / half_high) ** 6
        return chest.at(center) , (way * out[..., None] + side * (across * slim)[..., None] + up * height[..., None]) @ chest.axes

    ones = lambda a: np.ones_like(a)
    for name, surface, limits in (
        ("side", lambda a, b: flat(a, half_wide * ones(a), b), (-deep, deep, -half_high, half_high)),
        ("inner", lambda a, b: flat(a, -half_wide * ones(a), b), (-deep, deep, -half_high, half_high)),
        ("top", lambda a, b: flat(b, a, half_high * ones(a)), (-half_wide, half_wide, -deep, deep)),
        ("back", lambda a, b: flat(-deep * ones(a), a, b), (-half_wide, half_wide, -half_high, half_high)),
        ("face", lambda a, b: flat(deep * ones(a), a, b), (-half_wide, half_wide, -half_high, half_high)),
    ):
        seen = see(direction, surface, *grid(*limits, 160, 160), both_sides=True)
        a, b = seen.u, seen.v
        grain = 0.12 * noise(a / 3, b / 3, 21)
        ramp = np.r_[RAMP["jacket"][0], RAMP[leather]]
        if name != "face":
            colours = tones(ramp, np.clip({"top": 0.8, "side": 0.32, "inner": 0.3, "back": 0.4}[name] + grain * ones(a), 0.05, 0.99))
        else:
            value = 0.52 + grain + np.where(b > 0, 0.22, 0) + np.interp(a, [-half_wide, half_wide], [0.1, -0.12])
            colours = tones(ramp, np.clip(value, 0.05, 0.99))
            flap = (b > 0.2 - 0.1 * np.abs(a)).astype(int)
            colours[seams(seen, flap)] = INK
        figure.add(seen, colours, BAG, nearer=1.5)
    if direction in (0, 1, 2) and WAYS[direction] @ way[:2] > 0.45:
        x, y, _ = on_screen(direction, chest.at(center), way * deep).round().astype(int)
        light, shade = RAMP["brass"][1], RAMP["brass"][0]
        buckle = np.array([[light, light, light, shade], [light, INK, INK, shade], [light, INK, INK, shade], [shade, shade, shade, shade]])
        spot = figure.part[y - 1 : y + 3, x - 2 : x + 2] == BAG
        figure.stamp(x - 2, y - 1, np.where(spot, buckle, -1))


# Where the one who looks stands, forward and to the right hand of the figure.
WAYS = [(1, 0), (0.7071, 0.7071), (0, 1), (-0.7071, 0.7071), (-1, 0)]


# ---- legs -----------------------------------------------------------------------------------------

THIGH = 11.6


def leg(figure, direction, hip, ankle, knee_toward, part, cloth="dark", bone=THIGH, thick=1.0):
    knee, ankle = bend(hip, ankle, knee_toward, bone, bone)
    surface, length = tube([hip, knee, ankle], lambda u: np.interp(u / 25, [0, 0.3, 0.55, 0.9, 1], [8.6, 8.8, 8.3, 7.6, 6.8]) * thick)
    seen = see(direction, surface, *grid(-8, length + 1, -np.pi, np.pi, 240, 200), both_sides=True)
    # Thick cloth sags in folds over the boot, closer together the lower they are.
    sag = seen.u + 1.6 * np.sin(seen.v + part) + 0.9 * np.sin(2.3 * seen.v)
    fold = np.sin(2 * np.pi * np.interp(sag, [0, 8, 14, 19, 24], [0, 0.7, 1.4, 2.4, 3.6]))
    crease = fold * np.interp(seen.u, [4, 11, 20], [0.25, 0.75, 1]) + 0.45 * noise(seen.u / 3.1, seen.v * 2.2, part)
    value = 0.58 + 0.62 * (seen.light - 0.5) + 0.14 * crease - 0.2 * (seen.u > length - 2)
    colours = tones(np.r_[INK, RAMP[cloth][:4]], np.clip(value, 0.02, 0.99))
    figure.add(seen, colours, part)
    return ankle


def boot(figure, direction, ankle, turn, pitch, part, leather="dark"):
    """A heavy boot: shaft, foot with a welted sole, and the worn toe that shines."""
    c, s = np.cos(turn), np.sin(turn)
    f, r, u = np.array([c, s, 0]), np.array([-s, c, 0]), np.array([0, 0, 1.0])
    c, s = np.cos(pitch), np.sin(pitch)
    f, u = f * c - u * s, u * c + f * s
    axes = np.stack([f, r, u])

    def shaft(a, up):
        rr = np.interp(up, [-6, 0, 3], [6.8, 7.0, 7.3])
        return ankle, np.stack([-0.6 + rr * np.cos(a), rr * 0.95 * np.sin(a), up], -1) @ axes

    seen = see(direction, shaft, *grid(-np.pi, np.pi, -5, 2.6, 260, 90))
    value = 0.42 + 0.6 * (seen.light - 0.5) + 0.10 * noise(seen.u * 4, seen.v / 2.5, 15) + 0.1 * (seen.v > 1)
    colours = tones(np.r_[INK, RAMP[leather][:3]], np.clip(value, 0.02, 0.99))
    colours[seen.mask & (seen.v > 2.3)] = INK
    figure.add(seen, colours, part, nearer=0.6)

    def foot(a, along):
        half = np.interp(along, [-7.6, -6.6, -3, 3, 8, 11, 12.6, 13.2], [0.5, 4.6, 6.2, 6.7, 7.0, 5.6, 3.2, 0.4])
        high = np.interp(along, [-7.6, -6, -2, 3, 7, 10, 12, 13.2], [2.0, 7.0, 9.4, 8.6, 7.6, 6.6, 4.8, 2.0])
        x, z = np.cos(a), np.sin(a)
        side = np.sign(x) * np.abs(x) ** 0.7 * half
        up = np.where(z > 0, np.abs(z) ** 0.85 * high, z * 1.2)
        return ankle, np.stack([along * 1.2, side, -6.6 + up], -1) @ axes

    seen = see(direction, foot, *grid(-np.pi, np.pi, -7.6, 13.2, 300, 260))
    along, high = seen.v, np.sin(seen.u)
    value = 0.44 + 0.6 * (seen.light - 0.5) + 0.10 * noise(seen.u * 4, along / 2.6, 16)
    colours = tones(np.r_[INK, RAMP[leather][:4]], np.clip(value, 0.02, 0.86))
    sole = (high < 0.12).astype(int)
    welt = seen.mask & (high < 0.3) & (high >= 0.12)
    colours[welt] = RAMP[leather][2]
    # Seen from below the sole has treads.
    treads = np.where((np.floor(along / 1.9).astype(int) % 2 == 0) & ((abs(pitch) > 0.3) | isinstance(direction, Lying)), RAMP[leather][0], BLACK)
    colours[seen.mask & (sole == 1)] = np.where(seen.normal[..., 2] > (0.45 if isinstance(direction, Lying) else 0.72), treads, INK)[seen.mask & (sole == 1)]
    x, y = np.meshgrid(np.arange(CELL), np.arange(CELL))
    spot = ((along - 10.0) / 2.2) ** 2 + ((seen.u - 1.5) / 0.5) ** 2 + 0.25 * noise(x, y, 19)
    shine = seen.mask & (spot < 1) & (seen.light > 0.6)
    colours[shine] = RAMP["band"][2]
    colours[shine & (spot < 0.25)] = RAMP["band"][3]
    colours[shine & (spot > 0.75)] = RAMP["band"][1]
    colours[shine & ~shifted(shine, 1, 0, False)] = RAMP["band"][1]
    figure.add(seen, colours, part, nearer=0.6)
