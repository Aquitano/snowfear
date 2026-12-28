"""What people have earned and wear over their clothes: a cape for each boss, and something for the head.

Each function dresses a `Wearer` like those of wardrobe.py. A cape is one piece of cloth that hangs from
the neck. Its designs are drawn in its own pixels: `x` from the middle of the back to his right hand, and
`y` down from the neck. Nothing here may be as quiet as the clothes: one has to see from across a square who
has beaten what."""
from dataclasses import dataclass

import numpy as np

import body
from body import WAYS, WORN, ball, seams, tube, unit
from colours import BLACK, INK, RAMP
from kit import CELL, LIGHT, Seen, grid, noise, on_screen, see, shifted, tones


@dataclass(frozen=True)
class Move:
    """How the cloth moves: how far its hem stays behind and goes up, how far it swings to his right, where its
    folds are in their way around, and whether it lies on the ground."""

    trail: float = 0.0
    lift: float = 0.0
    sway: float = 0.0
    phase: float = 0.0
    lies: bool = False


STANDS = Move()


@dataclass(frozen=True)
class Shape:
    """`hem` is how high it ends, `open` how far round it goes at the neck, the shoulders and the hem, in
    radians from the middle of the back, `flare` how much wider it gets, `folds` how deep they are."""

    hem: float = 9.0
    open: tuple = (2.75, 2.15, 1.6)
    flare: float = 8.0
    folds: float = 1.5


class Cloth:
    """One spot of the cape for each pixel, and what a design needs to know about it."""

    def __init__(self, seen, shape, inside, folds):
        self.seen, self.inside = seen, inside
        self.angle, self.s = seen.u.copy(), seen.v.copy()
        self.x, self.long = self.angle * 25, 66.0 - shape.hem
        self.y = self.s * self.long
        # From its nearest side edge.
        self.from_side = (_open_at(shape, self.s) - np.abs(self.angle)) * 25
        self.folds = folds
        seen.u, seen.v = self.x, self.y

    def value(self, creases=0.17, dim=0.0):
        seen = self.seen
        value = 0.52 + 0.62 * (seen.light - 0.52) + creases * self.folds * np.clip(self.s * 1.6, 0, 1)
        value += 0.05 * noise(self.x / 4.6, self.y / 5.2, 401)
        return np.clip(value - dim - 0.40 * self.inside, 0.0, 0.99)

    def cut(self, where):
        self.seen.mask &= ~where

    def edge(self, wide=2.2):
        """The pixels along everything that has been cut."""
        inner = self.seen.mask.copy()
        for _ in range(round(wide)):
            inner &= np.all([shifted(inner, dx, dy, False) for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))], axis=0)
        return self.seen.mask & ~inner


def _open_at(shape, s):
    return np.interp(s, [0, 0.16, 0.6, 1], [shape.open[0], shape.open[1], shape.open[1], shape.open[2]])


def cape(w, person, shape, design, move=STANDS):
    """A piece of cloth from the neck over the shoulders. design(cloth) cuts it and gives its colours."""
    if isinstance(w, Table):
        return w.spread(shape, design)
    build, sleeve = person.build, 9.4 * person.sleeves.thick
    knots = [0, 0.09, 0.22, 0.5, 1]
    side = build.shoulder
    back = np.array(person.back, float) + [0, 0, 0, 0, shape.flare]
    aside = np.array([9.5, side + 1, side + sleeve + 1.0, side + sleeve + 4.0, side + sleeve + 2.0 + shape.flare])
    front = np.array([12, 15.5, 18.5, 19.5, 19.5 + shape.flare]) * max(build.deep, 0.95)
    neck = person.neck
    ups = [np.array(at, float) for at in (
        [neck, neck - 4, 50, 35, shape.hem], [min(neck, 64), 63, 54, 37, shape.hem], [53, 51, 46, 36, shape.hem])]
    turns = 6.0
    # What sticks out on his back lifts the hem and does not let it fly as far.
    pack = person.back[-1] - 17
    ups[0][-1] += 0.4 * max(pack, 0)
    trail = move.trail * (1 - 0.042 * max(pack, 0))

    def folds(angle, s):
        return np.cos(turns * angle + move.phase + 0.9 * np.sin(2.1 * angle)) * (0.35 + 0.65 * s)

    def surface(share, s):
        angle = share * _open_at(shape, s)
        behind, beside = np.cos(angle), np.sin(angle)
        pick = lambda values: np.interp(s, knots, values)
        near_back, near_front = np.clip(behind, 0, 1) ** 2, np.clip(-behind, 0, 1) ** 2
        out = shape.folds * folds(angle, s) * s**1.2
        f = np.where(behind > 0, -(pick(back) + out) * behind, -(pick(front) + out) * behind)
        r = (pick(aside) + out) * beside
        up = pick(ups[0]) * near_back + pick(ups[1]) * beside**2 + pick(ups[2]) * near_front
        if move.lies:
            # It has fallen flat under him, wider than it hangs.
            return w.back.at(np.stack([-14.5 + 0 * f, np.where(r < 0, np.maximum(2.2 * r, -56), np.minimum(r, 26)) + 3 * np.sin(5 * angle) * s, pick([66, 60, 51, 28, max(shape.hem + 4, 15)]) + 2.5 * np.cos(4 * angle) * s], -1))
        f = f - trail * s**1.6
        r = r + move.sway * s**1.5
        up = up + move.lift * s**1.8 + w.breath * (1 - s)
        return w.back.at(np.stack([f, r, up], -1))

    seen = see(w.view, surface, *grid(-1, 1, 0, 1, 380, 260), both_sides=True)
    seen.u = seen.u * _open_at(shape, seen.v)
    if w.lying:
        inside = np.ones_like(seen.mask)
    else:
        outward = np.stack([-np.cos(seen.u), np.sin(seen.u), 0 * seen.u], -1) @ w.back.axes
        way = WAYS[w.view]
        inside = outward[..., 0] * way[0] + outward[..., 1] * way[1] + 0.22 * (seen.v < 0.2) < 0
    colours = design(Cloth(seen, shape, inside, folds(seen.u, seen.v)))
    w.figure.add(seen, colours, WORN, nearer=4.0)


class Table:
    """Stands in for a person, and gets the cloth of a cape spread out flat: all of it from the left end at the
    neck to the right one, and down to the hem. The view through one's own eyes hangs it on a body."""

    WIDE = 120

    def __init__(self, inside):
        self.inside, self.lying = inside, True
        self.cells, self.shape = np.full((CELL, CELL), -1), None

    def spread(self, shape, design):
        self.shape = shape
        across, down = np.meshgrid(np.arange(CELL) + 0.5, np.arange(CELL) + 0.5)
        angle, s = (across / self.WIDE * 2 - 1) * shape.open[0], down / (66.0 - shape.hem)
        folds = np.cos(6 * angle + 0.9 * np.sin(2.1 * angle)) * (0.35 + 0.65 * s)
        # Turned to the light as far as cloth on a back is.
        bright = 0.60 + 0.14 * folds
        there = (across < self.WIDE) & (s < 1) & (np.abs(angle) < _open_at(shape, s))
        seen = Seen(there, angle, s, bright[..., None] * LIGHT, np.zeros((CELL, CELL)), True)
        cloth = Cloth(seen, shape, np.full((CELL, CELL), self.inside), folds)
        # However far it goes round, the picture is as wide.
        colours = design(cloth)
        self.cells = np.where(seen.mask, colours, -1)


def standing_collar(w, person, ramp, high=9.0, trim=None, around=1.9, spread=4.0):
    """Stiff cloth that stands up around the back of the neck."""
    if w.lying:
        return
    root = person.neck - 4.5
    deep, wide = np.clip(person.back[0] - 1.0, 12.0, 17.0), 12.5

    def surface(angle, up):
        share = up / high
        d, r = deep + spread * share, wide + spread * share
        return w.back.at(np.stack([-d * np.cos(angle) - 0.5, r * np.sin(angle), root + up * (1 - 0.30 * (np.abs(angle) / around) ** 3)], -1))

    seen = see(w.view, surface, *grid(-around, around, 0, high, 260, 80), both_sides=True)
    outward = np.stack([-np.cos(seen.u), np.sin(seen.u), 0 * seen.u], -1) @ w.back.axes
    way = WAYS[w.view]
    inside = outward[..., 0] * way[0] + outward[..., 1] * way[1] < 0
    colours = tones(ramp, np.clip(0.55 + 0.5 * (seen.light - 0.5) - 0.28 * inside, 0, 0.99))
    if trim:
        edge = seen.v > high - 2.6
        colours[edge] = tones(trim, np.clip(0.75 - 0.3 * inside, 0, 0.99))[edge]
    w.figure.add(seen, colours, WORN, nearer=2.0)


def clasp(w, person, ramp, links="dark"):
    """What holds it together below the throat."""
    if w.lying:
        return
    at = 14.8 * max(person.build.deep, 0.95) + 3.6
    points = [[at - 4.5, side * 9.5, 52.5] for side in (-1, 1)]
    line, length = tube(np.array([points[0], [at, 0, 48.5], points[1]]), lambda u: 1.5 + 0 * u)

    def chain(u, v):
        center, around = line(u, v)
        return w.back.at(center + around)

    seen = see(w.view, chain, *grid(0, length, -np.pi, np.pi, 120, 40), both_sides=True)
    colours = tones(links, np.clip(0.5 + 0.7 * (seen.light - 0.5), 0, 0.99))
    w.figure.add(seen, colours, WORN, nearer=5.0)
    for place in points:
        surface, uv = ball(place, [2.6, 2.8, 2.8])
        seen = see(w.view, lambda a, b: w.back.at(surface(a, b)), *uv)
        w.figure.add(seen, tones(ramp, np.clip(0.6 + 0.7 * (seen.light - 0.5), 0, 0.99)), WORN, nearer=6.0)


# ---- the capes ----------------------------------------------------------------------------------------

def teeth(x, wide, seed):
    """Long and short points along a torn hem, 0 to 1."""
    row = x / wide + 0.35 * noise(x / 9, 0 * x, seed)
    point = 1 - np.abs((row % 1) - 0.5) * 2
    return point * (0.55 + 0.45 * np.sin(np.floor(row) * 2.4 + seed))


def cinder(w, person, move):
    """Burnt from below. The edge still glows."""
    def design(c):
        left = c.long - 15 * (1 - teeth(c.x, 8.5, 3)) - 2
        hole = np.full_like(c.x, -99.0)
        for x, y, r in ((-13, 31, 4.6), (10, 38, 5.4), (24, 26, 3.6), (-30, 36, 4.2), (2, 20, 2.8)):
            hole = np.maximum(hole, r - np.hypot(c.x - x, (c.y - y) * 0.9) + 1.1 * noise(c.x / 2, c.y / 2, 7))
        c.cut((c.y > left) | (hole > 1.6))
        colours = tones("cinder", c.value(0.20))
        near = np.maximum(1 - (left - c.y) / 7.5, np.where(hole > -2.2, (hole + 2.2) / 3.8, 0))
        glow = near + 0.20 * noise(c.x / 2.2, c.y / 2.6, 11) - 0.12 * c.inside
        colours[glow > 0.10] = RAMP["cinder"][0]
        burns = glow > 0.34
        colours[burns] = tones("ember", np.clip((glow - 0.26) * 1.15, 0, 0.99))[burns]
        return colours

    cape(w, person, Shape(hem=7, folds=1.8), design, move)
    clasp(w, person, "ember")


def resin(w, person, move):
    """A short poncho of a lumberjack's checked blanket, with a fringe. It is closed in front."""
    def design(c):
        # Its corners hang down before and behind.
        point = np.minimum(np.abs(c.angle), np.pi - np.abs(c.angle)) / (np.pi / 2)
        left = c.long * (1.0 - 0.30 * point)
        fringe = c.y > left - 5
        c.cut((c.y > left) | (fringe & ((c.x / 3.4) % 1 < 0.38) & ~(c.y < left - 4)))
        a, b = np.floor((c.x + 5) / 10.5) % 2, np.floor((c.y + 1) / 9.5) % 2
        value = c.value(0.12)
        colours = tones("amber", np.clip(value + 0.22, 0.35, 0.99))
        half, both = (a + b) == 1, (a + b) == 2
        colours[half] = tones(RAMP["amber"][:3], value)[half]
        colours[both] = tones("pitch", value)[both]
        colours[fringe] = tones("amber", np.clip(value + 0.2, 0.4, 0.99))[fringe]
        colours[(np.abs(c.y - (left - 5.5)) < 1.0)] = RAMP["pitch"][0]
        return colours

    cape(w, person, Shape(hem=23, open=(np.pi, np.pi, np.pi), flare=4, folds=0.8), design, move)


STARS = [(-24, 17, 1), (-14, 29, 0), (15, 34, 1), (24, 20, 0), (-29, 35, 0), (-7, 44, 1), (30, 43, 1), (8, 50, 0), (-20, 49, 1), (20, 52, 0), (-34, 51, 0), (35, 30, 0), (1, 34, 0)]


def midnight(w, person, move):
    """The sky over the observatory: a moon, stars, and a high collar."""
    def design(c):
        value = c.value(0.16)
        colours = tones("midnight", np.clip(value + 0.04, 0, 0.99))
        outside = ~c.inside
        for x, y, large in STARS:
            dx, dy = np.abs(c.x - x), np.abs(c.y - y)
            star = (dx + dy < (3.6 if large else 2.1)) & ((dx < 1.1) | (dy < 1.1) | (not large))
            colours[star & outside] = RAMP["starlight"][1 if large else 0]
        moon = (np.hypot(c.x, c.y - 21) < 8.2) & (np.hypot(c.x - 4.4, c.y - 18.6) > 6.6)
        colours[moon & outside] = RAMP["starlight"][1]
        hem = (c.y > c.long - 4.4) & (c.y < c.long - 1.6)
        colours[hem] = RAMP["starlight"][0]
        return colours

    cape(w, person, Shape(hem=6, open=(2.75, 2.2, 1.75), flare=9, folds=1.6), design, move)
    standing_collar(w, person, "midnight", 11, "starlight")
    clasp(w, person, "starlight")


def harbour(w, person, move):
    """Broad stripes, two tails like a pennant, and the square collar of a sailor."""
    def design(c):
        across = np.clip(np.abs(c.angle) / 1.35, 0, 1)
        c.cut(c.y > c.long - 17 * (1 - across))
        value = c.value(0.14)
        colours = tones("sailcloth", np.clip(value + 0.22, 0.2, 0.99))
        stripe = ((c.y - 3) / 8.6) % 2 < 1
        colours[stripe] = tones("harbour", np.clip(value + 0.06, 0, 0.99))[stripe]
        flap = (np.abs(c.x) < 17) & (c.y < 21)
        colours[flap] = tones("harbour", np.clip(value + 0.02, 0, 0.99))[flap]
        line = flap & ((np.abs(c.x) > 12.6) & (np.abs(c.x) < 15) | (c.y > 16.6) & (c.y < 19) & (np.abs(c.x) < 15))
        colours[line] = RAMP["sailcloth"][3]
        colours[seams(c.seen, flap.astype(int))] = INK
        return colours

    cape(w, person, Shape(hem=7, open=(2.75, 2.2, 1.6), flare=8, folds=1.0), design, move)
    clasp(w, person, "sailcloth", "harbour")


def drowned(w, person, move):
    """Weed that has grown together on the shoulders and hangs down in strands."""
    def design(c):
        row = c.x / 7.0 + 0.30 * np.sin(c.y / 7.0 + np.floor(c.x / 7.0) * 2)
        strand, aside = np.floor(row), np.abs((row % 1) - 0.5) * 2
        ends = c.long * (0.74 + 0.26 * np.sin(strand * 2.7 + 1))
        gap = np.interp(c.y, [15, 30, c.long], [1.1, 0.84, 0.66])
        c.cut((c.y > ends - 5 * aside) | (aside > gap))
        value = c.value(0.0) + 0.20 * np.sin(strand * 1.9) - 0.20 * aside * (c.y > 14)
        colours = tones("kelp", np.clip(value + 0.06, 0, 0.99))
        colours[(aside > 0.86) & (c.y > 8)] = RAMP["kelp"][0]
        # Bladders with air in them.
        beads = np.hypot((row % 1 - 0.5) * 7.0, ((c.y + strand * 5.3) % 13) - 6.5) < 2.1
        colours[beads & (c.y > 10) & ~c.inside] = RAMP["kelp"][4]
        return colours

    cape(w, person, Shape(hem=5, open=(2.75, 2.25, 1.9), flare=6, folds=0.8), design, move)
    clasp(w, person, "kelp", "kelp")


def neon(w, person, move):
    """Two sharp tails, black as the sky between the towers, with their signs along every edge."""
    def design(c):
        aside = np.abs(c.x)
        split = (c.y > 27) & (aside < 1.2 + (c.y - 27) * 0.30)
        # Outside the tails are cut away to a point.
        slant = c.y > c.long - np.clip(aside - 21, 0, 99) * 1.05
        c.cut(split | slant)
        value = c.value(0.13)
        colours = tones("night", np.clip(value, 0, 0.99))
        for at, tone in ((7, 2), (14, 1)):
            # Arrows on the back, one below the other.
            arrow = (np.abs(c.y - at - 0.7 * aside) < 1.9) & (aside < 16)
            colours[arrow & ~c.inside] = RAMP["cyan"][tone]
        bars = (np.abs(aside - 26) < 1.2) & (c.y > 13) & (c.y < c.long - 8)
        colours[bars] = RAMP["cyan"][1]
        colours[c.edge(2.4)] = RAMP["neon"][2]
        colours[c.edge(2.4) & c.inside] = RAMP["neon"][1]
        return colours

    cape(w, person, Shape(hem=6, open=(2.6, 2.1, 1.6), flare=9, folds=0.5), design, move)
    standing_collar(w, person, "night", 9, "neon", 1.8, 5)
    clasp(w, person, "cyan", "neon")


def glacier(w, person, move):
    """Broken off in one piece: sharp planes, a hem of icicles, and spikes on the shoulders."""
    def design(c):
        left = c.long * (0.80 + 0.20 * np.clip(1 - np.abs(c.angle) / 1.2, 0, 1)) - 13 * (1 - teeth(c.x + 4, 9.5, 1) ** 0.8)
        c.cut(c.y > left)
        a, b = np.floor((c.x + 0.6 * c.y) / 19), np.floor((c.y - 0.55 * c.x) / 21)
        plane = noise(a, b, 431)
        value = c.value(0.0) + 0.24 * plane + 0.16
        colours = tones("glacier", np.clip(value, 0.05, 0.99))
        ridge = seams(c.seen, (a * 31 + b).astype(int))
        colours[ridge & ~c.inside] = RAMP["glacier"][4]
        tip = c.y > left - 4
        colours[tip & ~c.inside] = RAMP["glacier"][4]
        return colours

    cape(w, person, Shape(hem=5, open=(2.7, 2.2, 1.6), flare=8, folds=0.4), design, move)
    if not w.lying:
        reach = person.build.shoulder + 3
        for side in (1, -1):
            for f, r, up, long, out, thick in ((-5, reach - 3, 58, 21, 0.45, 5.0), (-3, reach + 5, 53, 14, 1.1, 4.4)):
                root = np.array([f, side * r, up], float)
                spike(w, root, root + unit([-0.35, side * out, 1.0]) * long, thick)
    clasp(w, person, "glacier", "glacier")


def spike(w, root, tip, thick, ramp="glacier", at=None):
    """A crystal that comes to a point."""
    line, length = tube(np.array([root, tip]), lambda u: thick * np.interp(u, [0, 1], [1, 1]) * np.clip(1 - u / (np.linalg.norm(tip - root) + 0.6), 0.04, 1) ** 0.8)

    def surface(u, v):
        center, around = line(u, v)
        return at(center + around) if at else w.back.at(center + around)

    seen = see(w.view, surface, *grid(0, length, -np.pi, np.pi, 70, 60), both_sides=True)
    # Two planes: one in the light, one not.
    colours = np.where(seen.light > 0.52, RAMP[ramp][4], RAMP[ramp][2])
    w.figure.add(seen, colours, WORN, nearer=3.0)


def quarantine(w, person, move):
    """Stiff yellow sheeting with a warning on it and stripes along the hem."""
    def design(c):
        value = c.value(0.07)
        colours = tones("hazard", np.clip(value + 0.10, 0, 0.99))
        # Struck out with two broad strokes, as on the doors of the institute.
        x, y = np.abs(c.x), np.abs(c.y - 23)
        colours[(np.abs(x - y) < 3.4) & (x < 11.5) & (y < 11.5) & ~c.inside] = BLACK
        band = c.y > c.long - 13
        stripes = band & (((c.x + c.y * 1.0) / 6.2) % 2 < 1)
        colours[stripes] = INK
        colours[np.abs(c.y - (c.long - 13)) < 0.9] = INK
        return colours

    cape(w, person, Shape(hem=13, open=(2.8, 2.35, 2.0), flare=10, folds=0.3), design, move)
    standing_collar(w, person, "hazard", 12, "line", 2.2, 3)
    clasp(w, person, "line")


# ---- for the head -------------------------------------------------------------------------------------

def piece(w, line, thick, paint, nearer=3.0, steps=(90, 70)):
    """Something round along a line that is given in the coordinates of the head."""
    path, length = tube(np.asarray(line, float) @ w.head.axes, thick if callable(thick) else lambda u: thick + 0 * u)

    def surface(u, v):
        center, around = path(u, v)
        return w.head.center, center + around

    seen = see(w.view, surface, *grid(-0.5, length + 0.8, -np.pi, np.pi, *steps), both_sides=True)
    w.figure.add(seen, paint(seen, seen.u / length), WORN, nearer)


def lump(w, middle, radii, paint, nearer=3.0):
    surface, uv = ball(middle, radii)
    seen = see(w.view, lambda a, b: w.head.at(surface(a, b)), *uv)
    w.figure.add(seen, paint(seen, seen.v), WORN, nearer)


def plain(ramp, dim=0.0):
    return lambda seen, along: tones(ramp, np.clip(0.55 + 0.75 * (seen.light - 0.5) - dim, 0, 0.99))


def crown(w, person, move=None):
    """A gold one with red stones, for whoever has beaten all of them."""
    wide, _, top = person.crown
    wide, low = wide * 0.94, top - 6.0

    def ring(angle, share):
        point = np.abs(((angle / (2 * np.pi) * 6) % 1) - 0.5) * 2
        up = low + share * (5.0 + 9.5 * point**1.2)
        r = wide + 1.6 * share
        return w.head.at(np.stack([-0.6 + r * np.cos(angle), r * np.sin(angle), up], -1))

    seen = see(w.view, ring, *grid(-np.pi, np.pi, 0, 1, 460, 120), both_sides=True)
    outward = np.stack([np.cos(seen.u), np.sin(seen.u), 0 * seen.u], -1) @ w.head.axes
    way = (0.3, 0) if w.lying else WAYS[w.view]
    inside = outward[..., 0] * way[0] + outward[..., 1] * way[1] < -0.1
    turn = (seen.u / (2 * np.pi) * 6) % 1
    point = np.abs(turn - 0.5) * 2
    up = seen.v * (5.0 + 9.5 * point**1.2)
    value = 0.70 + 0.5 * (seen.light - 0.5) + 0.2 * (up > 10) - 0.45 * inside
    colours = tones("crown", np.clip(value, 0.1, 0.99))
    stone = (point > 0.72) & (up > 2.0) & (up < 5.4)
    colours[stone & ~inside] = RAMP["signal"][2]
    w.figure.add(seen, colours, WORN, nearer=4.0)
    # Velvet, so that no other hat looks out of it.
    lump(w, [-0.6, 0, low + 2], [wide * 0.96, wide * 0.96, 7.5], plain("signal", 0.12), nearer=3.0)


def antlers(w, person, move=None):
    """Tied on with a strap, by whoever goes at them with bare hands."""
    wide, band, top = person.crown
    for side in (1, -1):
        # Whoever lies there has broken a little off them.
        long = 0.62 if w.lying else 1.0
        at = lambda f, r, up: [f, side * r * long, top + up * long]
        horn = lambda u: np.interp(u, [0, 18, 36], [2.6, 2.3, 1.4])
        piece(w, [at(-1, 4.5, -3), at(-3, 12, 1), at(-5, 19, 6), at(-3, 18.5, 15)], horn, plain("antler"))
        piece(w, [at(-3, 11.5, 1), at(3, 9.5, 12)], 1.8, plain("antler", -0.10))
        piece(w, [at(-5, 18.5, 6), at(-7, 25.5, 9)], 1.7, plain("antler", -0.05))
        lump(w, [-1, side * 4.5, top - 2.5], [3.4, 3.4, 2.6], plain("pitch"))


def ear_warmers(w, person, move=None):
    """Red and as thick as a fist. No sound gets in, and none has come out."""
    wide, band, top = person.crown
    arc = [[-0.5, (wide + 1.5) * np.sin(t), 1.0 + (top + 0.6) * np.cos(t)] for t in np.linspace(-1.5, 1.5, 9)]
    piece(w, arc, 1.5, plain("blade"), nearer=2.0, steps=(200, 50))

    def wool(seen, along):
        tuft = noise(seen.u * 4, seen.v * 5, 441)
        return tones("signal", np.clip(0.62 + 0.75 * (seen.light - 0.5) + 0.14 * tuft, 0, 0.99))

    for side in (1, -1):
        lump(w, [-0.5, side * (wide + 2.2), 1.0], [6.4, 4.4, 7.0], wool, nearer=5.0)


def halo(w, person, move=None):
    """Shards of ice that stand in the air around the head."""
    wide, _, top = person.crown
    for number in range(9):
        angle = 2 * np.pi * (number + 0.5) / 9
        long = 6.6 if number % 2 else 4.4
        middle = np.array([-1 + (wide + 5.5) * np.cos(angle), (wide + 5.5) * np.sin(angle), top + 11.0])
        at = lambda places: w.head.at(places)
        spike(w, middle, middle + [0, 0, long], 2.7, at=at)
        spike(w, middle, middle - [0, 0, long * 0.7], 2.7, at=at)


def plumes(w, person, move=None):
    """One for each head. They bend back in the wind."""
    wide, band, top = person.crown
    sway = 0 if move is None else move.sway * 0.7
    for number, (aside, long, ramp) in enumerate(((-6.5, 17, "signal"), (6.5, 17, "signal"), (0, 22, "sailcloth"))):
        root = [-wide * 0.62, aside * 0.45, top - 4]
        line = [root, [root[0] - 2.5, aside * 0.9, top + long * 0.42], [root[0] - 5.5, aside * 1.35 + sway * 0.5, top + long * 0.82], [root[0] - 11.5, aside * 1.7 + sway, top + long * 0.86]]
        thick = lambda u: np.interp(u, [0, 5, 13, 22, 29], [1.2, 2.8, 4.2, 3.6, 1.5])

        def vane(seen, along, ramp=ramp):
            barbs = np.sin(seen.u * 2.1 + 1.2 * np.abs(np.sin(seen.v)))
            colours = tones(ramp, np.clip(0.62 + 0.6 * (seen.light - 0.5) - 0.14 * (barbs > 0.6), 0, 0.99))
            colours[along > 0.86] = RAMP[ramp][-1]
            return colours

        piece(w, line, thick, vane, steps=(130, 80))
    lump(w, [-wide * 0.62, 0, top - 4], [3.4, 5.4, 3.4], plain("gold", -0.1), nearer=5.0)


def coil(w, person, move=None):
    """Copper wire wound around a rod, with a light on top that has jumped through four bodies."""
    _, _, top = person.crown
    lump(w, [-1, 0, top - 1.0], [7.0, 7.0, 3.2], plain("iron"))

    def wire(seen, along):
        colours = tones("copper", np.clip(0.60 + 0.8 * (seen.light - 0.5), 0, 0.99))
        colours[(seen.u / 3.9 + seen.v * 0.06) % 1 < 0.34] = RAMP["copper"][0]
        return colours

    piece(w, [[-1, 0, top], [-1, 0, top + 14]], 3.6, wire)
    lump(w, [-1, 0, top + 18], [5.2, 5.2, 5.2], lambda seen, up: tones("cyan", np.clip(0.75 + 0.9 * (seen.light - 0.5), 0, 0.99)))
    if not w.lying:
        # It jumps off to both sides.
        x, y, depth = on_screen(w.view, *w.head.at([-1.0, 0, top + 18])).round().astype(int)
        for side in (1, -1):
            # In whole pixels of the world, or nothing would be left of them.
            for dx, dy in ((4, 0), (5, -1), (6, -1), (7, 0), (8, -1), (9, -2)):
                row, column = (y // 2 + dy * side) * 2, (x // 2 + side * dx) * 2
                spot = np.s_[row : row + 2, column : column + 2]
                w.figure.cells[spot], w.figure.part[spot], w.figure.depth[spot] = RAMP["cyan"][2 if dx % 2 else 1], WORN, depth + 30


# The keys are those under which the game keeps them: the bosses, and what one has achieved.
CAPES = {"foundry": cinder, "sawmill": resin, "observatory": midnight, "breakwater": harbour, "flooded": drowned, "skyline": neon, "crevasse": glacier, "vault": quarantine}
HATS = {"three": plumes, "quiet": ear_warmers, "bar": antlers, "freezing": halo, "chain": coil, "all": crown}
