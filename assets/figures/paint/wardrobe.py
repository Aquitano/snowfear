"""Clothes and heads that not everybody has. Each function dresses a `Wearer`."""
from dataclasses import dataclass

import numpy as np

import body
from body import COLLAR, FLAP, WAYS, seams, unit, woven
from colours import BLACK, INK, RAMP
from kit import CELL, grid, noise, on_screen, see, shifted, tones

EPAULETTE, PACK, MAT, APRON, LAMP, TAIL = range(20, 26)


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
        stamp_on(w, [0, side * (shoulder - 3.0), 62.0], [0.5, side * 0.4, 1], np.array([[RAMP["brass"][1]] * 2, [RAMP["brass"][0]] * 2]), -2, 1.0)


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


def ear_flap_hat(w, ramp):
    """A cloth hat with its front turned up and flaps that hang over the ears."""
    surface, uv = body.ball([-0.8, 0, 7.0], [15.0, 14.8, 7.0], 0.72)
    seen = see(w.view, lambda a, b: w.head.at(surface(a, b)), *uv)
    value = 0.50 + 0.62 * (seen.light - 0.62) + 0.06 * noise(seen.u * 4, seen.v * 5, 12)
    colours = tones(ramp, np.clip(value, 0.18, 0.72))
    colours[seams(seen, (seen.u > 0.0).astype(int)) & (np.abs(seen.u) < 2) & (seen.v < 1.45)] = RAMP[ramp][1]
    w.figure.add(seen, colours, body.HEAD)

    # What is turned up stands around the crown: a wide piece in front, one at each side, one behind.
    def turned_up(a, up):
        # Nearly square, seen from above, and wider at its upper edge.
        square = (np.abs(np.cos(a)) ** 3.4 + np.abs(np.sin(a)) ** 3.4) ** (-1 / 3.4)
        r = 14.0 * square ** 0.8 + 0.18 * (up - 2) + 0.6 * np.sin(np.pi * (up - 1.4) / 9.2)
        return w.head.at(np.stack([-0.8 + r * np.cos(a), r * 0.98 * np.sin(a), up + 1.4 * np.cos(a)], -1))

    seen = see(w.view, turned_up, *grid(-np.pi, np.pi, 1.4, 10.6, 420, 130))
    a, up = seen.u, seen.v
    piece = np.digitize(np.abs(a), [0.80, 2.35])
    value = 0.50 + 0.55 * (seen.light - 0.52) + 0.06 * noise(a * 4, up / 3.2, 14)
    colours = tones(ramp, np.clip(value, 0.12, 0.76))
    rim = (up > 9.0) | (np.abs(np.abs(a) - 0.80) < 0.09) & (np.abs(a) < 0.80)
    colours[rim] = tones(ramp, np.clip(value + 0.26, 0.4, 0.99))[rim]
    colours[seams(seen, piece)] = INK
    w.figure.add(seen, colours, body.FOLD_PART, nearer=5.0)
    crown = shifted(seen.mask & (w.figure.part == body.FOLD_PART), 0, 1, False) & (w.figure.part == body.HEAD)
    w.figure.cells[crown] = INK

    for side in (1, -1):
        def flap(f, up):
            # They stand away from the head, the more the lower they hang.
            bulge = np.cos(np.clip(f / 9.0, -1, 1) * 1.2)
            return w.head.at(np.stack([0.86 * f - 7.4, side * (9.0 + 6.2 * bulge + np.interp(up, [-14, -7, 1], [4.6, 3.6, 0.0])), up], -1))

        seen = see(w.view, flap, *grid(-8.6, 8.0, -13.0, 1.6, 180, 170), both_sides=True)
        f, up = seen.u, seen.v
        # Rounded below, narrower than above.
        round_off = (np.abs(f + 0.3) / 8.2) ** 2.6 + (np.clip(-5.0 - up, 0, 20) / 8.6) ** 2.6
        seen.mask &= round_off < 1
        value = 0.50 + 0.55 * (seen.light - 0.5) + 0.07 * noise(f / 3, up / 3, 17 + side)
        colours = tones(ramp, np.clip(value, 0.1, 0.76))
        rim = (round_off > 0.66) & (up < -3)
        colours[rim] = tones(ramp, np.clip(value + 0.2, 0.3, 0.9))[rim]
        w.figure.add(seen, colours, FLAP, nearer=6.0)


def long_beard(w, ramp, down=13.0):
    """A full beard that comes to a point on the chest."""
    def surface(a, b):
        low = np.clip(-np.sin(b), 0, 1)
        slim = 1 - 0.55 * low**1.7
        return w.head.at(np.stack([
            3.4 + 7.4 * np.cos(b) * np.cos(a) * slim + 2.0 * low, 7.4 * np.cos(b) * np.sin(a) * slim,
            -5.5 + np.where(np.sin(b) > 0, 5.0, down) * np.sin(b)], -1))

    seen = see(w.view, surface, *grid(-np.pi, np.pi, -np.pi / 2, np.pi / 2, 240, 170))
    strands = noise(seen.u * 6 + seen.v, seen.v * 2.2, 6)
    value = 0.58 + 0.7 * (seen.light - 0.5) + 0.16 * strands
    w.figure.add(seen, tones(ramp, np.clip(value, 0.02, 0.99)), body.HEAD, nearer=2.0)


def hood_up(w, ramp, opening=(0.86, 0.74, -0.16), radii=(11.6, 11.4, 13.6), lift=2.2, mantle=True, peak=1.5, lining=None):
    """A hood that is worn. `opening` is how far it is open to the sides, up and down, and its middle."""
    surface, uv = body.ball([0.4, 0, lift], np.array(radii) - 1.3, 1.0)
    seen = see(w.view, lambda a, b: w.head.at(surface(a, b)), *uv)
    if w.lying:
        body.skull(w.figure, w.view, w.head)
    else:
        w.figure.add(seen, np.full((CELL, CELL), BLACK), body.HEAD, nearer=-1.0)

    def shell(a, b):
        p = np.stack([np.cos(b) * np.cos(a), np.cos(b) * np.sin(a), np.sin(b)], -1)
        # The brow juts out, and behind the cloth falls in a blunt point.
        jut = peak * np.exp(-(((b - 0.62) / 0.42) ** 2)) * np.clip(np.cos(a), 0, 1) ** 2
        sag = 1.8 * np.exp(-(((b - 0.25) / 0.6) ** 2)) * np.clip(-np.cos(a), 0, 1)
        return w.head.at(p * radii + np.stack([jut - sag, 0 * a, lift + 0 * a], -1))

    seen = see(w.view, shell, *grid(-np.pi, np.pi, -1.25, np.pi / 2, 460, 280))
    a, b = seen.u, seen.v
    wide, high, middle = opening
    edge = np.sqrt((a / wide) ** 2 + ((b - middle) / high) ** 2)
    seen.mask &= edge > 1
    seen.u, seen.v = a * 11, b * 12
    fold = -0.8 * np.exp(-(((np.abs(a) - 1.75 - 0.25 * b) / 0.09) ** 2)) * (b < 0.9)
    # The side pieces lie in shade.
    colours = woven(seen, 131, ramp, fold=fold, dim=0.11 * ((np.abs(a) < 1.75 + 0.25 * b) & (np.abs(a) > 0.5) & (b < 0.95)))
    rim = (edge < 1.34) & (np.cos(a) > 0)
    value = 0.62 + 0.55 * (seen.light - 0.5)
    colours[rim] = tones(lining or ramp, np.clip(value, 0.2, 0.97))[rim]
    colours[seams(seen, rim.astype(int))] = INK
    colours[seams(seen, (np.abs(a) > 1.75 + 0.25 * b).astype(int)) & (b < 0.95) & ~rim] = RAMP[ramp][0]
    w.figure.add(seen, colours, body.FOLD_PART, nearer=1.0)
    if mantle:
        def cloth(seen, angle, across):
            colours = woven(seen, 133, ramp, fold=0.35 * np.cos(angle * 5), dim=0.05)
            colours[across > 0.93] = INK
            return colours

        loft(w, [0.05, 0.6, 1.1, 1.6, 2.2, np.pi],
             [(9.0, 0.4, 52), (8.0, 4.5, 54), (5.0, 7.5, 57), (0.0, 8.8, 60), (-5.0, 7.0, 62), (-7.5, 0, 63)],
             [(13.4, 0.5, 48), (11.8, 7.5, 50.5), (8.5, 13.2, 53), (0.0, 15.6, 55), (-8.0, 11.0, 53), (-13.0, 0, 49)],
             cloth, thick=1.5, nearer=2.5, behind_from=0.9)


def apron(w, cut, ramp):
    """A leather apron, narrower above, burnt dark in the middle."""
    def half(up):
        return np.interp(up, [cut.hem, 24, 38, 46], [1.02, 1.0, 0.88, 0.56])

    def leather(seen, angle, up):
        over = np.abs(angle) - half(up)
        seen.mask &= over < 0
        value = 0.60 + 0.5 * (seen.light - 0.5) + 0.09 * noise(seen.u / 3.4, up / 3.2, 141) + 0.05 * noise(seen.u / 7, up / 8, 142)
        colours = tones(ramp, np.clip(value, 0.05, 0.99))
        burnt = ((angle - 0.10) / 0.62) ** 2 + ((up - 33) / 10.5) ** 2 + 0.35 * noise(angle * 4, up / 4, 143)
        colours[burnt < 1] = np.where(burnt < 0.45, RAMP["dark"][1], RAMP["dark"][2])[burnt < 1]
        hem = (over > -0.13) | (up > 44.4) | (up < cut.hem + 1.6)
        colours[hem] = tones(ramp, np.clip(value + 0.12, 0.3, 0.99))[hem]
        colours[(over > -0.17) & (over < -0.12) & (up < 44)] = RAMP[ramp][0]
        return colours

    garment(w, cut, leather, APRON, (-1.1, 1.1), (cut.hem, 46), 1.3, 0.8)


def crossed_straps(w, cut, ramp, buckles="brass"):
    """From the corners of a bib over the shoulders and crossing on the back."""
    for side in (1, -1):
        band_over(w, cut, (side * 0.52, 45), (side * 0.80, 58), ramp, 2.2, 1.6, APRON, nearer=1.4)
        band_over(w, cut, (np.pi - side * 0.80, 57), (np.pi + side * 0.80, 29), ramp, 2.2, 0.9, APRON, nearer=1.0)
        if buckles and not w.under:
            buckle(w, cut, side * 0.52, 45.5, 6, 6, buckles)


def pouch(w, cut, angle, up, ramp, wide=8, high=13):
    """A small bag on the belt, drawn as it is seen from the front."""
    drawn = np.full((high, wide), RAMP[ramp][1])
    drawn[: high // 2, :] = RAMP[ramp][-1]
    drawn[1 : high // 2 - 1, 1 : wide // 2] = RAMP[ramp][-2]
    drawn[high // 2, :] = INK
    drawn[-2:, :] = RAMP[ramp][0]
    drawn[:, -1] = RAMP[ramp][0]
    drawn = np.pad(drawn, 1, constant_values=BLACK)
    drawn[[0, 0, -1, -1], [0, -1, 0, -1]] = -1
    stamp_on(w, cut.at(np.float64(angle), np.float64(up), 2.5), [np.cos(angle), np.sin(angle), 0], drawn, 0.15, 8.0)


LENS = """
    .kkkk.
    koppnk
    kpxxnk
    kpxynk
    konnmk
    .kkkk."""


def goggles_of_the_fallen(w):
    """Seen from above the two glasses lie beside each other across the face."""
    for side in (4.2, -4.2):
        x, y, depth = on_screen(w.view, *w.head.at([11.0, side, 1.0])).astype(int)
        w.figure.stamp(x - 3, y - 3, body.drawing(LENS, body.letters()), body.HEAD, depth + 20)


def untidy_hair(w, ramp="dark"):
    """Thick hair that has not seen a comb: pointed locks that fall from the crown and stand off at their ends."""
    middle, radii = np.array([-0.8, 0, 2.6]), np.array([10.0, 9.8, 9.6])
    surface, uv = body.ball(middle, radii)
    seen = see(w.view, lambda a, b: w.head.at(surface(a, b)), *uv)
    seen.mask &= ~((np.abs(seen.u) < 1.05) & (seen.v < 0.6)) & (seen.v > -0.75)
    w.figure.add(seen, tones(ramp, np.clip(0.22 + 0.4 * (seen.light - 0.5), 0, 0.9)), body.FOLD_PART, nearer=0.6)

    crown = np.array([-0.45, 0.12])
    chance = np.random.default_rng(23)
    for layer, count, thick, off in ((0, 23, 2.7, 0.03), (1, 17, 2.5, 0.12), (2, 9, 2.2, 0.20)):
        for number in range(count):
            a = -np.pi + 2 * np.pi * (number + 0.5 * layer + chance.uniform(-0.25, 0.25)) / count
            around = abs((a + np.pi) % (2 * np.pi) - np.pi)
            low = np.interp(around, [0, 0.8, 1.2, 1.7, 2.4, np.pi], [0.56, 0.46, 0.02, -0.34, -0.50, -0.50]) + 0.36 * layer + chance.uniform(-0.17, 0.17)
            sweep, lift, shade = chance.uniform(0.2, 0.9), chance.uniform(0.08, 0.30) + 0.17 * layer * (around > 0.7), chance.uniform(-0.10, 0.10)
            t = np.linspace(0, 1, 7)
            at = a + sweep * (t - 0.4) ** 2 * np.sign(t - 0.4) * 1.6
            fall = 1.42 + (low - 1.42) * t
            out = 1 + off + lift * t**3
            way = np.stack([np.cos(fall) * np.cos(at) + crown[0] * (1 - t) ** 2, np.cos(fall) * np.sin(at) + crown[1] * (1 - t) ** 2, np.sin(fall)], -1)
            points = (middle + way * radii * out[:, None]) @ w.head.axes
            long = np.linalg.norm(np.diff(points, axis=0), axis=1).sum()
            line, length = body.tube(points, lambda u, thick=thick, long=long: thick * np.interp(u / long, [0, 0.4, 0.7, 1], [0.7, 1, 0.8, 0.2]))

            def lock(u, v):
                center, wide = line(u, v)
                return w.head.center, center + wide

            seen = see(w.view, lock, *grid(0, length, -np.pi, np.pi, 90, 56), both_sides=True)
            value = 0.31 + shade + 0.75 * (seen.light - 0.55) - 0.16 * (seen.u / length < 0.2)
            w.figure.add(seen, tones(ramp, np.clip(value, 0.02, 0.85)), body.FOLD_PART, nearer=1.0)


def wound_scarf(w, wool, neck=7.2, wide=12.6, low=50.0):
    """A long scarf wound around the neck."""
    def knit(seen, angle, across):
        turn = np.floor(across * 3 + 0.35 * np.sin(angle) + 0.25 * np.sin(angle * 2 + 1)).astype(int)
        inside = (across * 3 + 0.35 * np.sin(angle) + 0.25 * np.sin(angle * 2 + 1)) % 1
        value = 0.44 + 0.5 * (seen.light - 0.5) + np.interp(inside, [0, 0.3, 0.7, 1], [-0.08, 0.10, 0.02, -0.2]) + 0.05 * noise(angle * 9, across * 9, 161)
        colours = tones(wool, np.clip(value, 0.02, 0.97))
        colours[seams(seen, turn)] = RAMP[wool][0]
        return colours

    loft(w, [0, 0.6, 1.2, 1.9, 2.6, np.pi],
         [(neck + 3.4, 0, 57.0), (neck + 2.0, neck * 0.55, 58.5), (2.5, neck * 0.95, 61.5), (-3.0, neck * 0.95, 65.0), (-6.0, neck * 0.5, 67.0), (-7.0, 0, 67.5)],
         [(wide + 2.4, 0, low - 2), (wide, wide * 0.58, low), (4.4, wide * 0.98, low + 4), (-4.6, wide * 0.94, low + 6.5), (-9.6, wide * 0.5, low + 6), (-11.4, 0, low + 5.5)],
         knit, thick=3.0, nearer=4.0)


def scarf_end(w, cut, wool, angle=-0.12, top=51.0, bottom=23.0, half=4.4):
    """The end of the scarf that hangs down in front, with a torn fringe."""
    def knit(seen, a, up):
        across = (a - angle) * 13
        teeth = np.abs(((across / 2.9) % 1) - 0.5) * 2 + 0.5 * noise(across / 1.5, 0 * across, 171)
        seen.mask &= (np.abs(across) < half + 0.4 * noise(0 * up, up / 4, 172)) & (up > bottom + 4.0 * np.clip(teeth, 0, 1.3))
        value = 0.52 + 0.5 * (seen.light - 0.5) + 0.12 * np.sin(across * 1.5) + 0.05 * noise(across / 2, up / 4, 173)
        return tones(wool, np.clip(value, 0.05, 0.95))

    garment(w, cut, knit, TAIL, (angle - 0.5, angle + 0.5), (bottom, top), 2.2, 2.0)


def helmet(w, ramp, lens):
    """A hard hat with a ridge from front to back, a brim all around, and a lamp in front."""
    surface, uv = body.ball([-0.4, 0, 7.4], [12.6, 11.8, 10.4], 0.94)
    seen = see(w.view, lambda a, b: w.head.at(surface(a, b)), *uv)
    seen.mask &= seen.v > -0.05
    aside = np.abs(np.cos(seen.v) * np.sin(seen.u))
    ridge = np.digitize(aside, [0.22, 0.66])
    value = 0.50 + 0.80 * (seen.light - 0.62) + 0.10 * (ridge == 0) + 0.04 * noise(seen.u * 4, seen.v * 5, 201)
    colours = tones(ramp, np.clip(value, 0.12, 0.99))
    colours[seams(seen, (ridge == 0).astype(int))] = RAMP[ramp][0]
    colours[seams(seen, (ridge == 2).astype(int)) & (np.abs(np.cos(seen.u)) > 0.25)] = RAMP[ramp][1]
    w.figure.add(seen, colours, body.FOLD_PART)

    def brim(a, s):
        r = 11.6 + (2.8 + 1.8 * np.clip(np.cos(a), 0, 1) ** 2) * s
        return w.head.at(np.stack([-0.4 + r * 1.05 * np.cos(a), r * np.sin(a), 7.4 - 2.0 * s], -1))

    seen = see(w.view, brim, *grid(-np.pi, np.pi, 0, 1, 420, 60), both_sides=True)
    value = 0.62 + 0.5 * (seen.light - 0.55) + 0.12 * (seen.v > 0.6)
    colours = tones(ramp, np.clip(value, 0.2, 0.99))
    colours[seen.v < 0.16] = RAMP[ramp][0]
    w.figure.add(seen, colours, body.FOLD_PART, nearer=1.0)

    points = np.array([[9.0, 0, 10.6], [14.6, 0, 10.2]]) @ w.head.axes
    line, length = body.tube(points, lambda u: 4.5 + 0 * u)

    def housing(u, v):
        center, around = line(u, v)
        return w.head.center, center + around

    seen = see(w.view, housing, *grid(0, length, -np.pi, np.pi, 60, 160), both_sides=True)
    w.figure.add(seen, tones("dark", np.clip(0.45 + 0.8 * (seen.light - 0.55), 0.05, 0.99)), LAMP, nearer=2.0)

    def glass(r, a):
        return w.head.at(np.stack([14.8 + 0 * r, r * np.cos(a), 10.2 + r * np.sin(a)], -1))

    seen = see(w.view, glass, *grid(0, 4.5, -np.pi, np.pi, 60, 160))
    colours = tones(lens, np.clip(0.75 - 0.10 * (seen.u - 1.0) + 0.3 * np.sin(seen.v - 0.6) * seen.u / 4, 0, 0.99))
    colours[seen.u > 3.2] = RAMP["dark"][1]
    w.figure.add(seen, colours, LAMP, nearer=2.4)


WRENCH = """
    ..kkk......
    .kpokk.kkk.
    .konk.kpokk
    .konnkkoonk
    .kkoopoonnk
    ..kkonnnmk.
    ...konnmk..
    ...konmkk..
    ...konmk...
    ..konmk....
    ..konmk....
    ..konmk....
    .konmk.....
    .konmk.....
    .kopnnk....
    kpokonk....
    kokknmk....
    .kknmmk....
    ..kkkk....."""


def wrench(w, cut, angle, up):
    """An open wrench that hangs from a loop at the hip."""
    drawn = body.drawing(WRENCH, body.letters())
    stamp_on(w, cut.at(np.float64(angle), np.float64(up), 2.0), [np.cos(angle), np.sin(angle), 0], drawn, 0.05, 8.0)


def lock_of_hair(w, points, thick, ramp, shade, part=body.FOLD_PART, nearer=1.0):
    """One matted lock along a line given in the coordinates of the head."""
    points = np.asarray(points, float) @ w.head.axes
    line, length = body.tube(points, lambda u: np.interp(u, [0, 3], [thick * 0.8, thick]))

    def surface(u, v):
        center, around = line(u, v)
        return w.head.center, center + around

    seen = see(w.view, surface, *grid(-1, length + 1.5, -np.pi, np.pi, 130, 60), both_sides=True)
    value = 0.42 + shade + 0.8 * (seen.light - 0.55) + 0.05 * np.sin(seen.u * 1.1 + 40 * shade)
    colours = tones(ramp, np.clip(value, 0.02, 0.95))
    # The gap to the next lock, on the side that lies in shade.
    # From the front they run away from the eye and would be nothing but gaps.
    colours[(seen.normal[..., 2] < (0.47 if w.view == 0 else 0.58)) & (seen.light < 0.80)] = BLACK
    w.figure.add(seen, colours, part, nearer)


def dreadlocks(w, ramp="dark"):
    """Matted locks in tight rows close to the skull, tied behind the crown into a short bunch that stands up."""
    tie = unit(np.array([-0.88, 0, 0.56]))
    aside, over = np.array([0.0, 1, 0]), np.cross(np.array([0.0, 1, 0]), tie)
    middle, radii = np.array([0.4, 0, 3.2]), np.array([9.7, 9.1, 12.0])
    surface, uv = body.ball(middle, radii)
    seen = see(w.view, lambda a, b: w.head.at(surface(a, b)), *uv)
    # High over the brow, around the ear, down into the neck.
    hairline = np.interp(np.abs(seen.u), [0, 0.7, 1.05, 1.25, 1.40, 1.85, 2.0, np.pi], [0.76, 0.68, 0.48, 0.16, 0.30, 0.22, -0.55, -0.8])
    seen.mask &= seen.v > hairline
    way = np.stack([np.cos(seen.v) * np.cos(seen.u), np.cos(seen.v) * np.sin(seen.u), np.sin(seen.v)], -1)
    around, far = np.arctan2(way @ aside, way @ over), np.arccos(np.clip(way @ tie, -1, 1))
    row = around / (2 * np.pi) * 18
    inside = np.abs((row % 1) - 0.5) * 2
    value = 0.44 + 0.75 * (seen.light - 0.55) + 0.17 * (1 - inside) + 0.06 * np.sin(far * 13 + np.floor(row) * 2.4)
    colours = tones(ramp, np.clip(value, 0.05, 0.95))
    colours[(inside > 0.62) & (far > 0.25)] = BLACK
    w.figure.add(seen, colours, body.FOLD_PART, nearer=0.8)

    root = middle + tie * radii * 0.94
    chance = np.random.default_rng(5)
    for f, r, u in ((-6.5, 0.5, 5.0), (-4.0, 4.6, 5.2), (-3.5, -3.6, 6.6), (-8.0, -4.6, 2.0), (-8.2, 4.8, 1.4), (-1.5, 1.2, 5.6), (-8.0, 0.4, -1.6)):
        tip = root + [f, r, u]
        lock_of_hair(w, [root, root + np.array([f * 0.35, r * 0.6, u * 0.75]), tip], 1.75, ramp, chance.uniform(-0.05, 0.14), nearer=1.4)


def backpack(w, ramp, middle=(-21.5, 0, 41.0), radii=(8.8, 13.4, 14.6)):
    """A big canvas pack with a flap that two straps hold down, and a pocket below."""
    def boxy(a, b):
        way = np.stack([np.cos(b) * np.cos(a), np.cos(b) * np.sin(a), np.sin(b)], -1)
        return way / ((np.abs(way) ** 3.4).sum(-1, keepdims=True) ** (1 / 3.4))

    around = grid(-np.pi, np.pi, -np.pi / 2, np.pi / 2, 320, 200)
    seen = see(w.view, lambda a, b: w.back.at(boxy(a, b) * radii + middle), *around)
    _, aside, high = np.moveaxis(boxy(seen.u, seen.v), -1, 0)
    behind = np.cos(seen.u) < 0.35
    flap, pocket = (high > 0.12) & behind, (high < -0.22) & (np.abs(aside) < 0.62) & behind
    seen.u, seen.v = seen.u * 13, seen.v * 13
    value = 0.50 + 0.6 * (seen.light - 0.52) + 0.07 * noise(seen.u / 4, seen.v / 4, 221) + 0.10 * flap + 0.05 * pocket
    colours = tones(ramp, np.clip(value, 0.03, 0.97))
    tied = behind & (np.abs(np.abs(aside) - 0.42) < 0.085) & (high > -0.30)
    colours[tied] = RAMP["dark"][2]
    colours[seams(seen, tied.astype(int)) & behind] = INK
    for piece in (flap, pocket):
        colours[seams(seen, piece.astype(int)) & ~tied] = INK
    colours[tied & (np.abs(high + 0.10) < 0.07)] = RAMP["brass"][1]
    w.figure.add(seen, colours, PACK)


def rolled_mat(w, ramp, middle=(-17.0, 0, 62.5), half=15.0, radius=7.2):
    """A sleeping mat rolled up and tied across the top of the pack."""
    points = np.array([[middle[0], -half, middle[2]], [middle[0], half, middle[2]]])
    line, length = body.tube(points, lambda u: radius + 0 * u)

    def roll(u, v):
        center, around = line(u, v)
        return w.back.at(center + around)

    seen = see(w.view, roll, *grid(0, length, -np.pi, np.pi, 220, 180), both_sides=True)
    tied = np.abs(np.abs(seen.u - length / 2) - 8.0) < 1.3
    value = 0.62 + 0.62 * (seen.light - 0.55) + 0.05 * noise(seen.u / 4, seen.v * 3, 231)
    colours = tones(ramp, np.clip(value, 0.05, 0.99))
    colours[tied] = RAMP["dark"][1]
    w.figure.add(seen, colours, MAT, nearer=1.0)
    for side in (1, -1):
        def end(r, a):
            return w.back.at(np.stack([middle[0] + r * np.cos(a), side * half + 0 * r, middle[2] + r * np.sin(a)], -1))

        seen = see(w.view, end, *grid(0, radius, -np.pi, np.pi, 70, 200), both_sides=True)
        if not faces_viewer(w, [0, side, 0], 0.1):
            continue
        colours = tones(ramp, np.clip(0.55 + 0.4 * (seen.light - 0.5) + 0.05 * (seen.u / radius), 0.05, 0.99))
        colours[((seen.u / 2.7 + seen.v / (2 * np.pi)) % 1 < 0.34) & (seen.u > 0.8)] = RAMP[ramp][0]
        w.figure.add(seen, colours, MAT, nearer=1.6)


def ragged_coat(w, cut, ramp, seed, torn=6.0, out=0.0, nearer=0.0):
    """Cloth around the trunk that ends in long torn strips."""
    def cloth(seen, angle, up):
        strip = angle * 13 / 7.4 + 0.3 * noise(0 * up, up / 9, seed) + seed
        teeth = np.abs((strip % 1) - 0.5) * 2
        depth = 0.45 + 0.55 * np.abs(np.sin(np.floor(strip) * 2.4 + seed))
        seen.mask &= up > cut.hem + torn * (1 - depth) + torn * 1.5 * teeth**1.6 * depth
        colours = woven(seen, seed, ramp, fold=0.45 * np.cos(strip * 2 * np.pi) * np.clip((cut.hem + 24 - up) / 14, 0, 1), dim=0.02)
        slit = (teeth > 0.93) & (up < cut.hem + torn + 7 * depth)
        colours[slit] = BLACK
        colours[shifted(slit, 1, 0, False) & ~slit] = RAMP[ramp][0]
        return colours

    garment(w, cut, cloth, body.TORSO, out=out, nearer=nearer)


def torn_cape(w, ramp):
    """What hangs from a hood over the shoulders, in tatters."""
    def cloth(seen, angle, across):
        return woven(seen, 251, ramp, fold=0.4 * np.cos(angle * 6 + 0.5), dim=0.04)

    loft(w, [0.05, 0.6, 1.1, 1.6, 2.2, np.pi],
         [(9.0, 0.4, 53), (8.0, 4.5, 55), (5.0, 7.5, 58), (0.0, 8.8, 61), (-5.0, 7.0, 62), (-7.5, 0, 63)],
         [(14.2, 0.5, 45), (13.2, 8.5, 47), (9.5, 15.5, 49), (0.0, 19.0, 50.5), (-10.0, 13.0, 47), (-14.6, 0, 43)],
         cloth, thick=1.6, nearer=3.0, ragged=0.30, reach=1.15)


# ---- the four who came later ------------------------------------------------------------------------------

def features(w, ramp, size=1.0, lift=2.0, hair=None):
    """A head with a face of its own on it, so that it is right from every side. What counts most is then set
    by hand."""
    surface, uv = body.ball([0.6, 0, lift], [9.3 * size, 8.7 * size, 10.4 * size], 0.86)
    seen = see(w.view, lambda a, b: w.head.at(surface(a, b)), *uv)
    value = 0.54 + 0.80 * (seen.light - 0.60) + 0.04 * noise(seen.u * 5, seen.v * 5, 4)
    colours = tones(ramp, np.clip(value, 0.12, 0.99))
    a, up = seen.u, 10.4 * size * np.sin(seen.v) + lift
    aside = np.abs(a) * 9.0
    colours[(np.abs(aside - 4.0) < 1.3) & (np.abs(up - 0.4) < 1.2)] = BLACK
    colours[(np.abs(aside - 4.0) < 2.2) & (np.abs(up - 3.0) < 0.9)] = tones(ramp, 0.0 * value)[(np.abs(aside - 4.0) < 2.2) & (np.abs(up - 3.0) < 0.9)]
    if hair:
        there = (np.abs(a) > 1.15) | (up > 7.5)
        colours[there] = tones(hair, np.clip(0.45 + 0.6 * (seen.light - 0.5), 0, 0.99))[there]
    w.figure.add(seen, colours, body.HEAD)
    if not w.lying:
        nose, uv = body.ball([9.8 * size, 0, lift - 3.4], [1.9, 1.7, 2.2])
        seen = see(w.view, lambda a, b: w.head.at(nose(a, b)), *uv)
        w.figure.add(seen, tones(ramp, np.clip(0.75 + 0.5 * (seen.light - 0.5), 0, 0.99)), body.HEAD, nearer=0.6)


def whiskers(w, ramp):
    """A broad moustache."""
    for side in (1, -1):
        line = np.array([[9.8, 0, -4.6], [9.6, side * 3.6, -5.6], [7.6, side * 6.8, -7.4]]) @ w.head.axes
        path, length = body.tube(line, lambda u: np.interp(u, [0, 4, 9], [2.3, 2.3, 1.0]))

        def surface(u, v):
            center, around = path(u, v)
            return w.head.center, center + around

        seen = see(w.view, surface, *grid(-1, length + 0.8, -np.pi, np.pi, 80, 60), both_sides=True)
        w.figure.add(seen, tones(ramp, np.clip(0.62 + 0.7 * (seen.light - 0.5), 0, 0.99)), body.HEAD, nearer=1.6)


def souwester(w, ramp):
    """A hat of oiled cloth. Its brim is short in front and falls far down the neck behind."""
    def dome(a, b):
        gore = np.abs(((a + 0.4) / (np.pi / 3)) % 1 - 0.5) * 2
        r = 12.4 * (1 - 0.03 * gore**6)
        return w.head.at(np.stack([-0.4 + r * np.cos(b) ** 0.8 * np.cos(a), r * 0.97 * np.cos(b) ** 0.8 * np.sin(a), 7.0 + 10.6 * np.sin(b)], -1))

    seen = see(w.view, dome, *grid(-np.pi, np.pi, 0, np.pi / 2, 420, 170))
    gores = np.floor((seen.u + 0.4) / (np.pi / 3)).astype(int)
    colours = tones(ramp, np.clip(0.52 + 0.75 * (seen.light - 0.60) + 0.04 * noise(seen.u * 5, seen.v * 5, 501), 0.1, 0.99))
    colours[seams(seen, gores) & (seen.v < 1.35)] = RAMP[ramp][0]
    w.figure.add(seen, colours, body.FOLD_PART)

    def brim(a, s):
        behind = np.clip(0.5 - 0.62 * np.cos(a), 0, 1)
        r = 12.0 + s * (2.6 + 7.6 * behind)
        return w.head.at(np.stack([-0.4 + r * np.cos(a), r * 0.95 * np.sin(a), 7.6 - s * (8.0 * behind**1.3 - 2.6 * np.clip(np.cos(a), 0, 1))], -1))

    seen = see(w.view, brim, *grid(-np.pi, np.pi, 0, 1, 460, 90), both_sides=True)
    colours = tones(ramp, np.clip(0.60 + 0.55 * (seen.light - 0.5) + 0.10 * (seen.v > 0.8), 0.1, 0.99))
    colours[seen.v < 0.10] = INK
    colours[np.abs(seen.v - 0.76) < 0.05] = RAMP[ramp][1]
    w.figure.add(seen, colours, body.FOLD_PART, nearer=1.4)


GLASSES = np.array([[1.0, 0, -0.04], [0, 1.0, 0.10], [0, -1.0, 0.10], [0.62, 0, 1.0]])


def diving_helmet(w, ramp):
    """A ball of copper with a round window in front, one at each side and one above."""
    surface, uv = body.ball([0.6, 0, 3.0], [15.0, 14.8, 14.6])
    seen = see(w.view, lambda a, b: w.head.at(surface(a, b)), *body.ball([0, 0, 0], [1, 1, 1])[1])
    way = np.stack([np.cos(seen.v) * np.cos(seen.u), np.cos(seen.v) * np.sin(seen.u), np.sin(seen.v)], -1)
    value = 0.50 + 0.95 * (seen.light - 0.60) + 0.05 * noise(seen.u * 5, seen.v * 6, 511)
    colours = tones(ramp, np.clip(value, 0.04, 0.99))
    # The seam where the two halves have been soldered.
    colours[(np.abs(seen.u) > 1.9) & (np.abs(np.abs(seen.u) - 2.3) < 0.05)] = RAMP[ramp][0]
    for number, glass in enumerate(GLASSES):
        far = np.arccos(np.clip(way @ unit(glass), -1, 1))
        wide = (0.58, 0.40, 0.40, 0.24)[number]
        frame = (far < wide + 0.19) & (far >= wide)
        colours[frame] = tones(ramp, np.clip(value + 0.30, 0.55, 0.99))[frame]
        colours[(far >= wide + 0.19) & (far < wide + 0.26)] = RAMP[ramp][0]
        pane = far < wide
        colours[pane] = RAMP["rim"][0]
        # The light lies in the upper left of each.
        side = unit(np.cross([0, 0, 1.0], unit(glass)))
        across, up = way @ side, way @ np.cross(unit(glass), side)
        glint = pane & (np.hypot(across - 0.34 * wide, up - 0.38 * wide) < 0.42 * wide)
        colours[glint] = RAMP["rim"][3]
    w.figure.add(seen, colours, body.FOLD_PART)

    def ring(a, up):
        return w.chest.at(np.stack([1.0 + 13.4 * np.cos(a), 13.8 * np.sin(a), up + 0 * a], -1))

    seen = see(w.view, ring, *grid(-np.pi, np.pi, 51.5, 56.0, 420, 60), both_sides=True)
    bolts = np.abs(((seen.u / (2 * np.pi) * 12) % 1) - 0.5) < 0.16
    colours = tones(ramp, np.clip(0.42 + 0.5 * (seen.light - 0.5) + 0.35 * bolts, 0, 0.99))
    w.figure.add(seen, colours, COLLAR, nearer=2.0)


def breastplate(w, cut, ramp, bolts):
    """The collar of metal that lies on the shoulders of the suit, with the bolts that hold the helmet."""
    def metal(seen, angle, up):
        colours = tones(ramp, np.clip(0.50 + 0.7 * (seen.light - 0.52) + 0.04 * noise(angle * 6, up / 3, 521), 0.02, 0.99))
        low = 45.0
        seen.mask &= up > low
        colours[(up < low + 2.0)] = RAMP[ramp][0]
        bolt = (np.abs(((angle / (2 * np.pi) * 10) % 1) - 0.5) < 0.17) & (np.abs(up - low - 5.0) < 1.8)
        colours[bolt] = RAMP[bolts][4]
        return colours

    garment(w, cut, metal, COLLAR, ups=(42, 58), out=2.4, nearer=3.0)


def bottle(w, ramp, cap, middle=-19.5, low=29.0, high=54.0, radius=8.0):
    """The air he takes along, upright on the back and strapped down, with a hose to the helmet."""
    def shell(a, up):
        end = np.clip(np.minimum(up - low, high - up) / 5.0, 0, 1)
        r = radius * np.sqrt(np.clip(1 - (1 - end) ** 2, 0.02, 1))
        return w.back.at(np.stack([middle + r * np.cos(a), r * np.sin(a), up], -1))

    seen = see(w.view, shell, *grid(-np.pi, np.pi, low, high, 300, 150))
    colours = tones(ramp, np.clip(0.52 + 0.8 * (seen.light - 0.55), 0.03, 0.99))
    for up in (35.0, 46.0):
        colours[np.abs(seen.v - up) < 1.5] = INK
    w.figure.add(seen, colours, PACK)
    path, length = body.tube([[middle, 0, high - 1], [middle - 3, 0, high + 6], [-13, 0, 66]], lambda u: 2.1 + 0 * u)

    def hose(u, v):
        center, around = path(u, v)
        return w.back.at(center + around)

    seen = see(w.view, hose, *grid(0, length, -np.pi, np.pi, 90, 50), both_sides=True)
    colours = tones(cap, np.clip(0.55 + 0.7 * (seen.light - 0.5), 0, 0.99))
    colours[(seen.u / 2.8) % 1 < 0.3] = INK
    w.figure.add(seen, colours, MAT, nearer=1.0)


def kerchief(w, ramp, cross):
    """White cloth over the hair that falls on the shoulders, with a cross on the brow."""
    radii, middle = np.array([11.2, 10.8, 11.8]), np.array([-0.6, 0, 3.6])
    surface, uv = body.ball(middle, radii)
    seen = see(w.view, lambda a, b: w.head.at(surface(a, b)), *uv)
    edge = np.interp(np.abs(seen.u), [0, 0.7, 1.15, 1.45, np.pi], [0.42, 0.34, -0.05, -0.9, -1.2])
    seen.mask &= seen.v > edge
    value = 0.56 + 0.7 * (seen.light - 0.56) + 0.10 * np.cos(seen.u * 5) * (seen.v < 0.4)
    colours = tones(ramp, np.clip(value, 0.05, 0.99))
    colours[(seen.v < edge + 0.16)] = tones(ramp, np.clip(value + 0.2, 0.3, 0.99))[(seen.v < edge + 0.16)]
    x, up = seen.u * 10.5, (seen.v - 0.74) * 11
    colours[((np.abs(x) < 1.3) & (np.abs(up) < 3.4) | (np.abs(x) < 3.4) & (np.abs(up) < 1.3))] = RAMP[cross][2]
    w.figure.add(seen, colours, body.FOLD_PART, nearer=0.8)

    def veil(angle, s):
        # Gathered in the neck, and spread out on the back.
        a = np.pi + angle
        r = np.interp(s, [0, 0.25, 1], [10.6, 11.2, 16.0])
        f = np.interp(s, [0, 0.25, 1], [9.8, 11.5, 15.4])
        return w.chest.at(np.stack([0.4 + f * np.cos(a), -r * np.sin(a), np.interp(s, [0, 0.25, 1], [70, 61, 41 + 0.0]) + 5 * np.abs(angle) ** 2 * s * 0.6], -1))

    seen = see(w.view, veil, *grid(-1.45, 1.45, 0, 1, 320, 150), both_sides=True)
    folds = 0.16 * np.cos(seen.u * 7)
    colours = tones(ramp, np.clip(0.54 + 0.6 * (seen.light - 0.52) + folds * seen.v, 0.05, 0.99))
    colours[seen.v > 0.94] = RAMP[ramp][0]
    w.figure.add(seen, colours, COLLAR, nearer=2.0)


def white_apron(w, cut, ramp, cross):
    """Starched, with a bib and a cross on it, tied behind."""
    def cloth(seen, angle, up):
        half = np.interp(up, [cut.hem, 30, 33, 46], [1.05, 0.80, 0.60, 0.50])
        over = np.abs(angle) - half
        seen.mask &= (over < 0) & (up > cut.hem + 4)
        value = 0.60 + 0.55 * (seen.light - 0.5) + 0.12 * np.cos(angle * 9) * (up < 31)
        colours = tones(ramp, np.clip(value, 0.05, 0.99))
        colours[over > -0.07] = RAMP[ramp][0]
        x, y = angle * 13.5, up - 41
        colours[((np.abs(x) < 1.3) & (np.abs(y) < 3.5) | (np.abs(x) < 3.5) & (np.abs(y) < 1.3))] = RAMP[cross][2]
        return colours

    garment(w, cut, cloth, APRON, (-1.15, 1.15), (cut.hem, 47), 1.2, 0.8)
    belt(w, cut, 31.5, 3.6, ramp)
    # The bow behind.
    if faces_viewer(w, [-1, 0, 0], 0.3) and not w.lying:
        light, shade = RAMP[ramp][4], RAMP[ramp][1]
        bow = np.array([[-1, light, light, -1, -1, -1, -1, light, light, -1], [light, light, shade, light, INK, INK, light, shade, light, light],
                        [light, shade, light, light, INK, INK, light, light, shade, light], [-1, light, light, INK, light, light, INK, light, light, -1],
                        [-1, -1, INK, light, light, light, light, INK, -1, -1], [-1, -1, light, light, INK, INK, light, light, -1, -1],
                        [-1, light, light, INK, -1, -1, INK, light, light, -1], [-1, light, light, INK, -1, -1, INK, light, light, -1]])
        stamp_on(w, cut.at(np.float64(np.pi), np.float64(29.0), 2.0), [-1, 0, 0], bow, 0.3, 8.0)


def peaked_cap(w, ramp, trim):
    """The stiff cap of a railway, with a braid and a badge over the peak."""
    def wall(a, up):
        r = np.interp(up, [6.0, 9.6, 14.2, 15.0], [11.2, 11.6, 13.8, 13.0])
        return w.head.at(np.stack([-0.4 + r * np.cos(a), r * 0.97 * np.sin(a), up + 1.0 * np.cos(a) * (up > 9)], -1))

    seen = see(w.view, wall, *grid(-np.pi, np.pi, 6.0, 15.0, 420, 130), both_sides=True)
    value = 0.52 + 0.7 * (seen.light - 0.52)
    colours = tones(ramp, np.clip(value, 0.05, 0.99))
    band = seen.v < 10.2
    colours[band] = tones("dark", np.clip(value, 0, 0.8))[band]
    braid = np.abs(seen.v - 9.6) < 1.1
    colours[braid] = tones(trim, np.clip(value + 0.2, 0.2, 0.99))[braid]
    badge = (np.abs(seen.u) * 11 < 2.6) & (np.abs(seen.v - 12.2) < 2.0)
    colours[badge] = RAMP["crown"][2]
    w.figure.add(seen, colours, body.FOLD_PART)

    def lid(r, a):
        return w.head.at(np.stack([-0.4 + r * np.cos(a), r * 0.97 * np.sin(a), 15.2 + 1.0 * np.cos(a) - 0.6 * (r / 13) ** 4], -1))

    seen = see(w.view, lid, *grid(0, 13.4, -np.pi, np.pi, 120, 300), both_sides=True)
    colours = tones(ramp, np.clip(0.70 + 0.5 * (seen.light - 0.6) + 0.04 * noise(seen.u / 4, seen.v * 3, 531), 0.1, 0.99))
    colours[seen.u > 12.0] = RAMP[ramp][1]
    w.figure.add(seen, colours, body.FOLD_PART, nearer=0.4)

    def peak(a, s):
        r = 11.4 + s * 4.6 * np.cos(a * 1.25) ** 0.6
        return w.head.at(np.stack([-0.4 + r * np.cos(a), r * 0.97 * np.sin(a), 7.0 - 0.6 * s], -1))

    seen = see(w.view, peak, *grid(-1.2, 1.2, 0, 1, 260, 60), both_sides=True)
    colours = tones("dark", np.clip(0.36 + 0.7 * (seen.light - 0.5) + 0.3 * (seen.v > 0.75), 0, 0.99))
    colours[seen.v < 0.12] = BLACK
    w.figure.add(seen, colours, body.FOLD_PART, nearer=1.6)
