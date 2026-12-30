"""What lives under the ice of the desert: the burrower and the maw.

Both have been down there for so long that the ice has grown into plates on them. Between the plates one
sees dark flesh, and in the throat the fire that all of them have.
"""
from dataclasses import dataclass, replace

import numpy as np

from body import unit
from colours import BLACK, INK, RAMP
from creatures import Creature, Frames, burning_pipe
from flesh import Bone, Look, bloodied, ember_glow, finish, frosted, limb, lit_by_fire, lump, shade
from kit import Figure, noise, on_screen, tones

BODY, HEAD, THROAT, PETAL, SPIKE, FLOE, ARM = 300, 301, 302, 310, 330, 350, 380


@dataclass(frozen=True)
class Coil:
    """A long body in one frame: the line it lies along, from where it comes out of the ice to its head."""

    line: tuple
    turn: float = 0.0
    # Where the head points, if not along the line.
    look: tuple = None
    gape: float = 0.5
    heat: float = 0.8
    snow: float = 0.0
    # How high the ice stands up around it, 0 for none.
    ice: float = 1.0
    # Its two spades, if it has some.
    hands: tuple = ()
    lies: bool = False


def spun(places, turn):
    c, s = np.cos(turn), np.sin(turn)
    return np.asarray(places, float) @ np.array([[c, s, 0], [-s, c, 0], [0, 0, 1]])


def glacier(seen, seed, middle=0.52):
    """Old ice: light on its edges, deep blue where one looks into it."""
    value = shade(seen, middle, 1.0) + 0.10 * noise(seen.u / 5, seen.v / 5, seed)
    vein = np.abs(np.sin(seen.u * 0.17 + 2.0 * np.sin(seen.v * 0.21 + seed))) < 0.07
    return tones("glacier", np.clip(value + 0.25 * vein, 0.02, 0.98))


def flesh_of(seen, seed, middle=0.42):
    value = shade(seen, middle, 0.85) + 0.09 * noise(seen.u / 3, seen.v / 3, seed)
    return tones("hide", np.clip(value, 0.02, 0.95))


def plated(seen, long, seed, snow):
    """Rings of ice with flesh between them, and none of it on the belly."""
    ring = (seen.u + 1.6 * np.sin(seen.v * 0.16)) % long / long
    colours = glacier(seen, seed)
    # The front edge of each one stands out.
    colours[ring > 0.72] = tones("glacier", np.clip(shade(seen, 0.78, 0.7), 0.3, 0.98))[ring > 0.72]
    gap = ring < 0.26
    colours[gap] = flesh_of(seen, seed + 1)[gap]
    colours[ring < 0.07] = INK
    belly = seen.normal[..., 1] > 0.42 + 0.10 * noise(seen.u / 4, seen.v / 4, seed + 2)
    colours[belly] = flesh_of(seen, seed + 3, 0.50)[belly]
    colours = bloodied(seen, colours, np.where(gap, -0.15, -0.55), seed + 4)
    return frosted(seen, colours, 0.10 + snow, seed + 5)


def floes(look, around, high, seed, middle=(0, 0)):
    """The ice it has broken, standing on edge around it."""
    if high <= 0:
        return
    count = 11
    for index in range(count):
        a = 2 * np.pi * index / count + 0.25 * np.sin(index * 5.1 + seed)
        way = np.array([np.cos(a), np.sin(a), 0])
        up = high * (0.55 + 0.45 * abs(np.sin(index * 2.7 + seed)))
        root = np.array([*middle, 0]) + way * around
        limb(look, [root - way * 3 + [0, 0, -4], root + way * up * 0.35 + [0, 0, up * 0.6], root + way * up * 0.62 + [0, 0, up]], [around * 0.20, around * 0.17, 1.2], FLOE + index,
             lambda seen, share, index=index: frosted(seen, glacier(seen, 401 + index, 0.62), 0.30, 421 + index), detail=(80, 70))


class Maw(Creature):
    """As thick as a boiler. Its head is nothing but a mouth: five jaws that open like a flower, with the
    fire at the bottom of it."""

    name = "maw"
    about = "The boss of the ice desert. Breaks out of the ice, snaps, and lies there with its jaws open until it sinks back."
    tiles = 3.0
    # With those of the pipe.
    colours = 36
    # Its cell before it is halved, and where the hole is in it.
    canvas = (464, (232, 312))
    wide = (39.0, 38.0, 35.0, 33.0, 31.0)
    head = 33.0
    jaws = 5
    hole = 52.0

    def frames(self):
        up = Coil(line=((-6, 0, -26), (-10, 0, 40), (-4, 0, 92), (20, 0, 128)), look=(0.86, 0, 0.5), gape=0.25)
        sway = lambda s: replace(up, line=((-6, 0, -26), (-10, 5 * s, 40), (-4, 13 * s, 92), (20, 20 * s, 126)), gape=0.25 + 0.1 * abs(s))
        idle = (up, sway(0.7))
        rears = replace(up, line=((-6, 0, -26), (-14, 0, 40), (-20, 0, 98), (-8, 0, 140)), look=(0.6, 0, 0.8), gape=0.7, heat=1.0)
        reared = replace(rears, line=((-6, 0, -26), (-16, 0, 40), (-28, 0, 100), (-22, 0, 146)), look=(0.3, 0, 1.0), gape=1.0, heat=1.2)
        bursts = Coil(line=((0, 0, -26), (0, 0, 40), (0, 0, 92), (4, 0, 138)), look=(0.18, 0, 1.0), gape=1.0, heat=1.3, ice=1.45)
        snaps = Coil(line=((-4, 0, -26), (-6, 0, 46), (18, 0, 96), (56, 0, 92)), look=(0.95, 0, -0.35), gape=0.12, heat=1.0, ice=1.2)
        lies = Coil(line=((-12, 0, -26), (-22, 0, 34), (10, 0, 72), (58, 0, 42)), look=(1.0, 0, -0.12), gape=0.85, heat=0.95)
        pants = replace(lies, line=((-12, 0, -26), (-23, 0, 32), (9, 3, 68), (56, 7, 36)), look=(1.0, 0.12, -0.05), gape=0.62, heat=0.65)
        rolls = replace(lies, line=((-12, 0, -26), (-22, 0, 33), (9, -3, 70), (56, -8, 38)), look=(1.0, -0.14, 0.0), gape=1.0, heat=1.05)
        hit = replace(lies, line=((-12, 0, -26), (-26, 0, 38), (-2, 8, 82), (42, 14, 64)), look=(0.8, 0.2, 0.5), gape=1.0, heat=1.2)
        sinks = Coil(line=((-14, 0, -26), (-14, 0, 22), (6, 0, 40), (28, 0, 14)), look=(0.6, 0, -0.8), gape=0.0, heat=0.4, ice=0.8)
        throes = replace(bursts, line=((0, 0, -26), (-6, 6, 42), (-14, 14, 96), (-20, 10, 142)), look=(-0.2, 0.1, 1.0), heat=1.5)
        falls = replace(lies, line=((-12, 0, -26), (-20, 0, 40), (14, 10, 66), (60, 16, 30)), look=(1.0, 0.2, -0.4), gape=0.9, heat=0.6)
        dead = Coil(line=((-12, 0, -26), (-18, 0, 20), (16, 8, 34), (62, 16, 20)), look=(1.0, 0.25, -0.05), gape=0.75, heat=0.22, ice=0.7)
        return {
            "idle": Frames(idle, 0.30, True), "walk": Frames((up,), 0.0, True), "wind": Frames((rears, reared), 0.16), "attack": Frames((bursts, snaps), 0.18),
            "leap": Frames((replace(lies, line=((-14, 0, -26), (-18, 0, 30), (8, 0, 56), (44, 0, 24)), look=(0.8, 0, -0.5), gape=0.2), sinks), 0.2), "hit": Frames((hit,), 0.09),
            "reel": Frames((lies, pants, rolls), 0.30, True), "die": Frames((throes, falls, dead), 0.34), "dead": Frames((replace(dead, heat=0.0, snow=0.25),), 0.0),
        }

    def cells(self, view, pose):
        look = Look(Figure(), view)
        self.paint(look, replace(pose, turn=pose.turn + self.opened.get(view, 0.0)))
        return finish(look.figure)

    def paint(self, look, pose):
        line = spun(pose.line, pose.turn)
        floes(look, self.hole, 30 * pose.ice, 3)
        limb(look, line, self.wide, BODY, lambda seen, share: plated(seen, 21.0, 341, pose.snow), detail=(620, 420), ends=(0.2, 0.6))
        self.pipe(look, line, pose)
        self.spikes(look, line, pose)
        way = unit(spun([pose.look], pose.turn)[0])
        self.mouth(look, line[-1], way, pose)

    def pipe(self, look, line, pose):
        """Up its back between the spikes, and out beside its neck."""
        at = lambda share: np.array([np.interp(share * (len(line) - 1), range(len(line)), line[:, axis]) for axis in range(3)])
        behind, aside = spun([(-1, 0, 0), (0, 1, 0)], pose.turn)
        points, outs = [], []
        for share in (0.30, 0.34, 0.45, 0.60, 0.72, 0.84):
            along = unit(at(share + 0.05) - at(share - 0.05))
            out = behind + np.array([0, 0, 0.9 * share])
            outs.append(unit(out - along * (out @ along)))
            points.append(at(share) + outs[-1] * (3 + np.interp(share, np.linspace(0, 1, len(self.wide)), self.wide)))
        points += [points[-1] + aside * 26 + along * 20, points[-1] + aside * 32 + along * 44]
        burning_pipe(look, points, outs + [outs[-1]] * 2, 7.5, pose)

    def spikes(self, look, line, pose):
        """Ice that has grown out of its back."""
        for index, share in enumerate((0.34, 0.46, 0.58, 0.70, 0.82, 0.93)):
            at = share * (len(line) - 1)
            piece = min(int(at), len(line) - 2)
            along = unit(line[piece + 1] - line[piece])
            root = line[piece] + (line[piece + 1] - line[piece]) * (at - piece)
            behind = spun([(-1, 0, 0)], pose.turn)[0] + np.array([0, 0, 0.9 * share])
            out = unit(behind - along * (behind @ along))
            for side in (-0.5, 0.5):
                aside = np.cross(along, out) * side
                way = unit(out + aside)
                long = 24 - 7 * abs(index - 2.5)
                limb(look, [root + way * 27, root + way * (36 + long * 0.5) - along * 4, root + way * (34 + long) - along * 11], [6.5, 4.6, 0.9], SPIKE + index * 2 + (side > 0),
                     lambda seen, share, index=index: frosted(seen, glacier(seen, 361 + index, 0.66), 0.22 + pose.snow, 371), detail=(80, 60))

    def mouth(self, look, neck, way, pose):
        flat = np.hypot(way[0], way[1])
        head = Bone(neck, np.arctan2(way[1], way[0]) if flat > 1e-3 else pose.turn, np.arctan2(flat, way[2]))
        size = self.head / 33.0

        def skull(seen, around, up):
            colours = glacier(seen, 351, 0.50)
            seam = np.abs(np.sin(around * self.jaws / 2 + 0.4)) < 0.16
            colours[seam] = flesh_of(seen, 352)[seam]
            colours[up > 0.52] = tones("gore", np.clip(shade(seen, 0.4), 0.02, 0.9))[up > 0.52]
            return frosted(seen, colours, 0.14 + pose.snow, 353)

        lump(look, head, np.array([0, 0, 4.0]) * size, np.array([35.0, 35.0, 27.0]) * size, HEAD, skull)

        def throat(seen, around, up):
            far = np.sqrt(np.clip(1 - up**2, 0, 1))
            colours = tones("gore", np.clip(shade(seen, 0.36, 0.5) - 0.2 * far, 0.02, 0.9))
            teeth = (far > 0.66) & (far < 0.90) & ((around * 18 / (2 * np.pi)) % 1 < 0.55)
            colours[(far > 0.60) & (far < 0.95)] = BLACK
            colours[teeth] = RAMP["dead"][5]
            deep = far < 0.60
            colours[deep] = ember_glow(seen, pose.heat * (1.05 - 0.9 * far), 354)[deep] if pose.heat > 0.05 else BLACK
            return colours

        if pose.gape > 0.2:
            lump(look, head, np.array([0, 0, 19.0]) * size, np.array([25.0, 25.0, 15.0]) * size, THROAT, throat, nearer=1.0)
            x, y, _ = on_screen(look.view, head.at([0, 0, 30 * size]))
            if way @ [0, 0, 1.0] > -0.6 and look.view < 3 and pose.heat > 0.3:
                lit_by_fire(look.figure, x, y, 34 * size * pose.heat, 0.55)
        for jaw in range(self.jaws):
            self.petal(look, head, jaw, size, pose)

    def petal(self, look, head, jaw, size, pose):
        a = 2 * np.pi * (jaw + 0.5) / self.jaws
        out, open_ = np.array([np.cos(a), np.sin(a), 0]), pose.gape
        places = [out * 27 + [0, 0, 11], out * (30 + 15 * open_) + [0, 0, 29 - 4 * open_], out * (20 + 38 * open_) + [0, 0, 46 - 12 * open_], out * (5 + 58 * open_) + [0, 0, 58 - 16 * open_]]
        places = head.at(np.array(places) * size)
        along = unit(places[-1] - places[0])
        side = np.cross(along, [0.13, 0.05, 1.0] if abs(along[2]) < 0.9 else [1.0, 0.1, 0.0])
        side = unit(side)
        other = np.cross(along, side)
        inwards = unit(head.at(np.array([0, 0, 60.0]) * size) - places[1])
        radii = np.array([15.0, 14.0, 10.0, 2.0]) * size
        mean = float(np.mean(radii))

        def skin_of(seen, share):
            around = seen.v / mean
            inner = np.cos(around) * (side @ inwards) + np.sin(around) * (other @ inwards)
            colours = plated(seen, 19.0 * size, 381 + jaw, pose.snow)
            colours[inner > 0.18] = tones("gore", np.clip(shade(seen, 0.46, 0.8) + 0.1 * noise(seen.u / 3, seen.v / 3, 391), 0.02, 0.95))[inner > 0.18]
            # A row of teeth along each edge, and one down the middle.
            edge = (inner > 0.05) & (inner < 0.40) | (inner > 0.93)
            teeth = edge & (seen.u % (7.5 * size) < 4.2 * size) & (share > 0.12) & (share < 0.95)
            colours[(inner > 0.02) & (inner < 0.10)] = INK
            colours[teeth] = RAMP["dead"][5]
            return colours

        limb(look, places, radii, PETAL + jaw, skin_of, nearer=0.5, detail=(260, 200))


class Burrower(Maw):
    """Somebody who went to sleep in the snow. What came up again has spades for hands and a wedge of ice
    where the face was, and it only knows one way: up."""

    name = "burrower"
    about = "Lives under the snow. Comes up under whoever stands still, with both spades first, and has to work its way back in."
    tiles = 1.6
    canvas = (224, (112, 176))
    hole = 21.0

    def frames(self):
        low = Coil(line=((-40, 0, 5), (-24, 0, 11), (-4, 0, 15), (12, 0, 19)), look=(1, 0, 0.05), gape=0.35, ice=0.0, hands=((23, 25, 3), (23, -25, 3)))
        idle = (low, replace(low, line=((-40, 2, 5), (-24, 1, 12), (-4, 0, 17), (12, 0, 22)), gape=0.6), low, replace(low, look=(1, 0.35, 0.05)))
        walk = []
        for step in range(6):
            t = 2 * np.pi * step / 6
            hand = lambda late, side: (23 + 13 * np.cos(t + late), side * 25, 3 + 11 * max(0.0, -np.sin(t + late)))
            walk.append(replace(low, line=((-40, 8 * np.sin(t), 5), (-24, 5 * np.sin(t + 1), 11), (-4, 2 * np.sin(t + 2), 15), (12, 0, 19 + 2 * np.sin(2 * t))), hands=(hand(0, 1), hand(np.pi, -1))))
        rears = replace(low, line=((-34, 0, 5), (-20, 0, 12), (-10, 0, 30), (-2, 0, 48)), look=(0.8, 0, 0.6), gape=0.9, heat=1.1, hands=((16, 34, 52), (16, -34, 52)))
        reared = replace(rears, line=((-34, 0, 5), (-22, 0, 13), (-16, 0, 34), (-10, 0, 56)), look=(0.6, 0, 0.8), gape=1.1, hands=((4, 32, 78), (4, -32, 78)))
        bursts = Coil(line=((0, 0, -12), (-2, 0, 18), (0, 0, 42), (3, 0, 62)), look=(0.35, 0, 1.0), gape=1.1, heat=1.2, ice=1.4, hands=((14, 22, 98), (14, -22, 98)))
        strikes = replace(bursts, line=((-4, 0, -12), (-4, 0, 18), (4, 0, 38), (17, 0, 48)), look=(1, 0, 0.1), hands=((42, 14, 44), (42, -14, 44)), ice=1.1)
        stuck = Coil(line=((-6, 0, -12), (-8, 0, 14), (0, 0, 29), (14, 0, 31)), look=(1, 0, -0.05), gape=0.7, heat=0.7, hands=((26, 26, 4), (26, -26, 4)))
        pulls = replace(stuck, line=((-6, 0, -12), (-8, -2, 15), (0, -4, 33), (13, -7, 37)), look=(1, -0.3, 0.2), gape=1.0, hands=((20, 26, 32), (28, -25, 4)))
        pushes = replace(stuck, line=((-6, 0, -12), (-8, 2, 15), (0, 4, 33), (13, 7, 37)), look=(1, 0.3, 0.2), gape=1.0, hands=((28, 25, 4), (20, -26, 32)))
        dives = Coil(line=((-14, 0, -12), (-10, 0, 22), (4, 0, 30), (18, 0, 12)), look=(0.6, 0, -0.8), gape=0.0, heat=0.4, hands=((30, 14, 2), (30, -14, 2)), ice=0.9)
        hit = replace(stuck, line=((-6, 0, -12), (-10, 0, 16), (-8, 4, 34), (2, 8, 44)), look=(0.7, 0.3, 0.6), gape=1.2, heat=1.1, hands=((14, 34, 40), (8, -32, 24)))
        burst = replace(reared, look=(-0.1, 0.2, 1.0), heat=1.4, hands=((2, 38, 52), (-4, -38, 62)))
        sinks = replace(low, line=((-38, 0, 5), (-22, 3, 11), (-4, 5, 14), (12, 8, 15)), look=(1, 0.3, -0.3), heat=0.4, hands=((20, 34, 3), (12, -32, 3)))
        dead = replace(sinks, line=((-38, 2, 5), (-22, 4, 9), (-4, 6, 10), (12, 10, 10)), look=(1, 0.4, -0.1), gape=0.9, heat=0.15, hands=((22, 38, 2), (4, -36, 2)))
        return {
            "idle": Frames(idle, 0.26, True), "walk": Frames(tuple(walk), 0.0, True), "wind": Frames((rears, reared), 0.12), "attack": Frames((bursts, strikes), 0.15), "leap": Frames((dives,), 0.0),
            "hit": Frames((hit,), 0.09), "reel": Frames((stuck, pulls, stuck, pushes), 0.17, True), "die": Frames((burst, sinks, dead), 0.15), "dead": Frames((replace(dead, heat=0.0, snow=0.22),), 0.0),
        }

    def paint(self, look, pose):
        line = spun(pose.line, pose.turn)
        floes(look, self.hole, 15 * pose.ice, 5, middle=line[0][:2])
        limb(look, line, [5.0, 10.0, 13.5, 11.5] if pose.ice == 0 else [14.0, 13.5, 14.0, 11.5], BODY, lambda seen, share: plated(seen, 11.0, 441, pose.snow), detail=(260, 180), ends=(0.6, 0.8))
        way = unit(spun([pose.look], pose.turn)[0])
        self.arms(look, line, pose)
        self.wedge(look, line[-1], way, pose)

    def arms(self, look, line, pose):
        for index, hand in enumerate(spun(pose.hands, pose.turn) if pose.hands else ()):
            side = 1 if index == 0 else -1
            aside = spun([(0, side, 0)], pose.turn)[0]
            shoulder = line[2] + aside * 11
            elbow = (shoulder + hand) / 2 + aside * 9 + np.array([0, 0, 8])
            limb(look, [shoulder, elbow, hand], [6.2, 5.2, 4.6, 5.4], ARM + index, lambda seen, share: frosted(seen, flesh_of(seen, 451, 0.52), 0.18 + pose.snow, 453), detail=(150, 90))
            way = unit(hand - elbow + spun([(8, 0, 0)], pose.turn)[0])
            across = unit(np.cross(way, [0.1, 0, 1.0]))
            # Three blades that have grown together into a spade.
            for blade in (-1, 0, 1):
                root, tip = hand + across * blade * 4.4, hand + way * (19 - 4 * abs(blade)) + across * blade * 7.6
                limb(look, [root, (root + tip) / 2 + across * blade * 1.5, tip], [4.6, 4.4, 1.2], ARM + 4 + index * 3 + blade + 1, lambda seen, share: glacier(seen, 455, 0.72), nearer=1.0, detail=(80, 60))

    def wedge(self, look, neck, way, pose):
        """The plough in front of it, and the mouth below that."""
        flat = np.hypot(way[0], way[1])
        head = Bone(neck, np.arctan2(way[1], way[0]) if flat > 1e-3 else pose.turn, np.arctan2(-way[2], max(flat, 0.05)))
        gape = 3.5 + 6.5 * pose.gape

        def jaw(seen, around, up):
            colours = flesh_of(seen, 461, 0.5)
            inside = (np.abs(around) < 1.25) & (up > -0.35)
            colours[inside] = BLACK
            if pose.heat > 0.1:
                fire = inside & (np.abs(around) < 0.85) & (up > -0.12)
                colours[fire] = ember_glow(seen, pose.heat * (0.95 - 0.65 * np.abs(around)), 462)[fire]
            teeth = (np.abs(around) < 1.25) & (np.abs(up + 0.30) < 0.16) & ((around * 4.5) % 1 < 0.55)
            colours[teeth] = RAMP["dead"][5]
            return frosted(seen, colours, 0.05 + pose.snow, 463)

        lump(look, head, np.array([5.0, 0, -gape * 0.8]), np.array([13.0, 11.5, 5.0 + gape * 0.7]), THROAT, jaw)

        def plough(seen, around, up):
            colours = glacier(seen, 465, 0.60)
            keel = np.abs(around) < 0.10
            colours[keel & (up > -0.1)] = RAMP["glacier"][4]
            # Two slits on each side, one behind the other, where the light gets out.
            aside = np.abs(around)
            for middle in (0.62, 1.12):
                slit = ((aside - middle) / 0.17) ** 2 + ((up - 0.08) / 0.24) ** 2
                colours[slit < 1.9] = INK
                if pose.heat > 0.05:
                    colours[slit < 1.0] = ember_glow(seen, 0.35 + 0.6 * pose.heat - 0.3 * slit, 466)[slit < 1.0]
            return frosted(seen, colours, 0.10 + pose.snow, 467)

        lump(look, head, np.array([7.0, 0, 3.5]), np.array([20.0, 13.5, 8.0]), HEAD, plough, nearer=1.5, square=0.92)
        for index, side in enumerate((1, -1)):
            limb(look, [head.at([-4, side * 9, 7]), head.at([-15, side * 13, 13]), head.at([-25, side * 15, 14])], [4.6, 3.4, 0.9], SPIKE + index,
                 lambda seen, share: glacier(seen, 469, 0.70), nearer=1.0, detail=(80, 60))
