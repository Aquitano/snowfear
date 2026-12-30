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
from kit import CELL, LIGHT, Seen, grid, noise, on_screen, see, tones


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
        return np.clip(value - dim - 0.40 * self.inside, 0.0, 0.99)

    def cut(self, where):
        self.seen.mask &= ~where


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


def buckles(w, person, ramp, straps=((52.5, 52.5),), strap="soot"):
    """Straps across the chest, each from so high on his left to so high on his right, with a buckle in the middle."""
    if w.lying:
        return
    at = 14.8 * max(person.build.deep, 0.95) + 3.6
    for left, right in straps:
        middle = np.array([at, 0, (left + right) / 2 - 2.5])
        line, length = tube(np.array([[at - 4.5, -10.5, left], middle, [at - 4.5, 10.5, right]]), lambda u: 1.7 + 0 * u)

        def web(u, v):
            center, around = line(u, v)
            return w.back.at(center + around)

        seen = see(w.view, web, *grid(0, length, -np.pi, np.pi, 120, 40), both_sides=True)
        w.figure.add(seen, tones(strap, np.clip(0.55 + 0.7 * (seen.light - 0.5), 0, 0.99)), WORN, nearer=5.0)
        surface, uv = ball(middle, [2.2, 3.6, 2.6])
        seen = see(w.view, lambda a, b: w.back.at(surface(a, b)), *uv)
        w.figure.add(seen, tones(ramp, np.clip(0.7 + 0.7 * (seen.light - 0.5), 0, 0.99)), WORN, nearer=6.0)


# ---- the capes ----------------------------------------------------------------------------------------

def piped(c, colours, ramp, left, wide=3.0):
    """A cord that glows along the hem, which is at `left`, and up both sides. Its light is duller inside."""
    cord = (left - c.y < wide) | (c.from_side < wide)
    colours[cord] = np.where(c.inside, RAMP[ramp][0], RAMP[ramp][-1])[cord]


def cinder(w, person, move):
    """A heat shield, cut on the slant. The grate on its back and the slits above the hem still glow."""
    def design(c):
        left = c.long * (0.60 + 0.40 * np.clip((c.x + 30) / 62, 0, 1))
        c.cut(c.y > left)
        colours = tones("soot", c.value(0.12, 0.04))
        colours[c.inside] = RAMP["burnt"][0]
        yoke = (c.y < 11) & ~c.inside
        colours[yoke] = tones("iron", c.value(0.0, 0.10))[yoke]
        colours[(np.abs(c.y - 11.5) < 1.1) & ~c.inside] = INK
        slot = (np.abs(c.x) < 15 - 0.25 * (c.y - 16)) & (c.y > 16) & (c.y < 36) & ((c.y - 16) % 8 < 3.0) & ~c.inside
        colours[slot] = RAMP["ember"][np.where(np.abs(c.x) < 8, 3, 2)][slot]
        up = left - c.y
        slit = (np.abs((c.x % 11) - 5.5) < 1.5) & (up < 15) & ~c.inside
        colours[slit] = RAMP["ember"][np.where(up < 8, 2, 1)][slit]
        hem = up < 3.0
        colours[hem] = RAMP["ember"][np.where(c.inside, 1, 2)][hem]
        return colours

    cape(w, person, Shape(hem=5, open=(2.7, 2.15, 1.7), flare=8, folds=0.7), design, move)
    standing_collar(w, person, "soot", 11, "ember", 2.0, 4)
    buckles(w, person, "ember")


def resin(w, person, move):
    """What foresters wear so that nobody fells a tree on them. Its hem has the teeth of a saw."""
    def design(c):
        # Eight of them fit around it, so that it has no seam.
        tooth = (c.x / (np.pi * 6.25)) % 1
        left = c.long - 15 * tooth
        c.cut(c.y > left)
        value = c.value(0.10)
        colours = tones("buoy", np.clip(value + 0.22, 0.34, 0.99))
        yoke = c.y < 13
        colours[yoke] = tones("soot", value)[yoke]
        colours[c.inside] = RAMP["buoy"][0]
        shine = (np.abs(c.y - 15) < 2.2) | (left - c.y < 5.0)
        colours[shine] = tones("silver", np.clip(value + 0.25, 0, 0.99))[shine]
        return colours

    cape(w, person, Shape(hem=20, open=(np.pi, np.pi, np.pi), flare=6, folds=0.5), design, move)


def midnight(w, person, move):
    """Long and narrow, with a vent behind. On its back a planet goes round the lens of the observatory."""
    def design(c):
        vent = (c.y > 38) & (np.abs(c.x) < 0.8 + 0.13 * (c.y - 38))
        c.cut(vent)
        value = c.value(0.14)
        colours = tones("midnight", np.clip(value - 0.12, 0, 0.59))
        far = np.hypot(c.x, c.y - 22)
        outside = ~c.inside
        colours[(far < 13) & outside] = RAMP["midnight"][0]
        colours[(np.abs(far - 12) < 1.5) & outside] = RAMP["starlight"][0]
        colours[(far < 3.4) & outside] = RAMP["starlight"][1]
        planet = np.hypot(c.x - 9.5, c.y - 13.5) < 3.4
        colours[planet & outside] = RAMP["starlight"][1]
        # Lamps down the side, as on the stairs of the dome.
        lamps = (np.abs(np.abs(c.x) - 36) < 1.8) & ((c.y - 16) % 9 < 3.6) & (c.y > 16) & (c.y < 50)
        colours[lamps & outside] = RAMP["cyan"][2]
        colours[c.y > c.long - 2.6] = RAMP["starlight"][0]
        colours[c.from_side < 2.6] = RAMP["midnight"][3]
        colours[(np.abs(c.x) < 3.4 + 0.13 * (c.y - 38)) & (c.y > 38)] = RAMP["midnight"][3]
        return colours

    cape(w, person, Shape(hem=3, open=(2.7, 2.1, 1.7), flare=5, folds=0.9), design, move)
    standing_collar(w, person, "midnight", 14, "starlight", 2.1, 3)
    buckles(w, person, "starlight", strap="midnight")


def harbour(w, person, move):
    """For a lifeboat in a storm: blocks of colour like a signal flag, two tails, and a lining one finds at sea."""
    def design(c):
        left = c.long - 24 * np.clip(1 - np.abs(c.x) / 27, 0, 1)
        c.cut(c.y > left)
        value = c.value(0.12)
        colours = tones("harbour", np.clip(value - 0.04, 0, 0.99))
        slant = c.y - 0.62 * c.x
        white = (slant > 14) & (slant < 31)
        colours[white] = tones("sailcloth", np.clip(value + 0.26, 0.3, 0.99))[white]
        low = slant >= 31
        colours[low] = tones("buoy", np.clip(value + 0.22, 0.34, 0.99))[low]
        colours[c.inside] = tones("buoy", np.clip(value + 0.34, 0, 0.6))[c.inside]
        side = (c.from_side < 3.0) & ~c.inside
        colours[side] = RAMP["silver"][2]
        return colours

    cape(w, person, Shape(hem=6, open=(2.75, 2.2, 1.6), flare=9, folds=0.7), design, move)
    standing_collar(w, person, "harbour", 9, "buoy", 2.1, 5)
    buckles(w, person, "buoy", ((50, 50),), "sailcloth")


def drowned(w, person, move):
    """A diver's harness, from which broad wet straps hang. Something in their ends gives light."""
    def design(c):
        # Three straps behind, and a broad one at each side that goes round to the front.
        strap = np.clip(np.floor(c.x / 13.0 + 0.5), -2, 2)
        over = c.x - 13.0 * strap
        middle = np.abs(strap) < 2
        ends = c.long * np.array([0.86, 0.70, 1.0, 0.78, 0.94])[strap.astype(int)] - 0.35 * over
        gap = np.interp(c.y, [16, 20, c.long], [0.0, 1.0, 2.2])
        c.cut((c.y > ends) | (np.where(middle, 6.5 - np.abs(over), 6.5 + over * np.sign(strap)) < gap))
        value = c.value(0.0) + 0.16 * np.where(strap % 2 == 0, 1, -1)
        colours = tones("kelp", np.clip(value - 0.10, 0, 0.7))
        yoke = c.y < 15
        colours[yoke] = tones("soot", c.value(0.08))[yoke]
        colours[np.abs(c.y - 15.5) < 1.6] = RAMP["silver"][0]
        colours[c.inside] = RAMP["kelp"][0]
        colours[(c.from_side < 2.6) & (c.y > 15)] = RAMP["silver"][0]
        lamp = ends - c.y < 3.4
        colours[lamp] = np.where(c.inside, RAMP["cyan"][0], RAMP["cyan"][2])[lamp]
        return colours

    cape(w, person, Shape(hem=4, open=(2.75, 2.25, 1.9), flare=8, folds=0.6), design, move)
    # The ring on which the helmet sat.
    standing_collar(w, person, "brazen", 9, "brazen", 2.3, 4)
    buckles(w, person, "cyan", ((54, 54), (42, 54)))


TOWERS = np.array([0.82, 1.0, 0.74, 0.90, 0.72, 0.70, 0.92, 0.62])


def neon(w, person, move):
    """The towers upside down: a hem of roofs, and behind some windows somebody is still awake."""
    def design(c):
        house = np.floor(c.x / 16.0 + 0.5).astype(int)
        left = c.long * TOWERS[house % len(TOWERS)]
        c.cut(c.y > left)
        value = c.value(0.06)
        colours = tones("night", np.clip(value + np.where(house % 2, 0.12, -0.12), 0, 0.99))
        a, b = c.x / 8.0, c.y / 8.0
        window = (np.abs(a % 1 - 0.5) < 0.27) & (b % 1 < 0.52) & (c.y > 15) & (left - c.y > 5) & ~c.inside
        awake = noise(a, b, 53)
        colours[window] = RAMP["night"][0]
        colours[window & (awake > -0.2)] = RAMP["lamp"][2]
        piped(c, colours, "cyan", left, 3.0)
        return colours

    cape(w, person, Shape(hem=5, open=(2.6, 2.1, 1.6), flare=8, folds=0.3), design, move)
    standing_collar(w, person, "night", 11, "cyan", 1.9, 5)
    buckles(w, person, "lamp")


def glacier(w, person, move):
    """A shell of ice plates that ends in one long point. A crack runs down it with cold light inside."""
    def design(c):
        tip = 7
        side = np.abs(c.x - tip)
        left = np.maximum(c.long - 1.1 * side, c.long * 0.62 - 9 * np.abs((c.x / 17) % 1 - 0.5) * 2)
        c.cut(c.y > left)
        crack = c.x - tip * np.clip(c.y / 30, 0, 1) - 5 * (np.abs((c.y / 15) % 2 - 1) - 0.5)
        plate = np.floor((c.y + 0.55 * np.abs(crack)) / 15).astype(int)
        lit = np.where(crack < 0, 0.18, -0.10) + 0.12 * (plate % 2)
        colours = tones("glacier", np.clip(c.value(0.0) + lit - 0.06, 0, 0.79))
        rim = seams(c.seen, plate * 2 + (crack < 0))
        colours[rim] = RAMP["glacier"][0]
        colours[c.inside] = RAMP["glacier"][0]
        colours[(np.abs(crack) < 3.2) & ~c.inside] = RAMP["glacier"][0]
        colours[(np.abs(crack) < 1.6) & ~c.inside] = RAMP["cyan"][2]
        piped(c, colours, "glacier", left, 2.6)
        return colours

    cape(w, person, Shape(hem=3, open=(2.7, 2.2, 1.6), flare=8, folds=0.2), design, move)
    if not w.lying:
        # All of it has grown on one shoulder.
        reach = person.build.shoulder + 3
        for f, r, up, long, out, thick in ((-5, reach - 4, 58, 20, 0.35, 5.6), (-2, reach + 3, 55, 17, 1.0, 5.2), (-4, reach + 6, 49, 11, 2.2, 4.4)):
            root = np.array([f, r, up], float)
            spike(w, root, root + unit([-0.35, out, 1.0]) * long, thick)
    buckles(w, person, "cyan", ((46, 55),), "glacier")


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
    """Stiff yellow sheeting for the inside of the institute, strapped down, with one side cut short."""
    def design(c):
        left = np.where(c.x > -6, c.long, c.long - 13)
        c.cut(c.y > left)
        value = c.value(0.05)
        colours = tones("hazard", np.clip(value + 0.12, 0, 0.99))
        up = left - c.y
        band = up < 11
        colours[band] = np.where(((c.x + c.y) / 7.0) % 2 < 1, INK, RAMP["hazard"][3])[band]
        colours[np.abs(up - 12.5) < 1.6] = RAMP["silver"][2]
        straps = (np.abs(np.abs(c.x) - 25) < 2.6) & (up > 14)
        colours[straps] = RAMP["soot"][1]
        colours[straps & (np.abs(c.y - 18) < 2.4)] = RAMP["silver"][1]
        # The mark on the doors down there: three blades around a dot.
        far, way = np.hypot(c.x, c.y - 25), np.arctan2(c.x, c.y - 25)
        colours[(far < 13) & ((far < 2.8) | (far > 5.0) & (np.cos(3 * way) < 0))] = BLACK
        colours[c.inside] = RAMP["soot"][1]
        return colours

    cape(w, person, Shape(hem=9, open=(2.8, 2.35, 2.0), flare=11, folds=0.2), design, move)
    standing_collar(w, person, "soot", 13, "hazard", 2.2, 3)
    buckles(w, person, "silver", ((54, 54), (45, 45)))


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
