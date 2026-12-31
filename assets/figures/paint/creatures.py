"""Everything that comes at the player: how each one is built and what it does in every frame.

Places are forward, to its right hand, and up from between its feet, in pixels of the sheet.
"""
from dataclasses import dataclass, replace

import numpy as np

import body
import figures
import kit
from body import bend, seams, unit
from colours import BLACK, INK, PALETTE, RAMP
from flesh import Bone, Look, bloodied, cloth, ember_glow, finish, frosted, icicles, iron, leather, limb, lit_by_fire, lump, skin, trunk
from kit import Figure, Lying, noise, on_screen, tones
from people import PEOPLE

RIGHT, LEFT = 0, 1
SIDES = ((RIGHT, 1), (LEFT, -1))
# Numbers that tell pieces apart, so that lines are drawn between them.
LEG, BOOT, ARM, FOREARM, HAND, SHOULDER = 100, 102, 104, 106, 108, 110
SKIRT, CHEST, HEAD, JAW, PIPE, ICE, EXTRA = 120, 121, 122, 123, 124, 126, 130
# Whoever something clings to: nearly everybody is as wide as the lineman.
CARRIER, CARRIED = PEOPLE[0], 200


@dataclass(frozen=True)
class Pose:
    """How it holds itself in one frame. Pairs are its right and its left."""

    hips: tuple = (0, 0, 46)
    turn: float = 0.0
    lean: float = 0.2
    tip: float = 0.0
    # Forward, aside from where the foot belongs, lifted, and how far the toes point down.
    feet: tuple = ((3, 0, 0, 0), (-3, 0, 0, 0))
    hands: tuple = ((9, 18, 27), (7, -18, 23))
    elbows: tuple = ((-0.5, 0.7, 0), (-0.5, -0.7, 0))
    # Where the claws point, if not along the forearm.
    claws: tuple = (None, None)
    spread: float = 0.5
    look: float = 0.0
    nod: float = 0.1
    tilt: float = 0.12
    jaw: float = 0.3
    # How hot the fire in it burns.
    heat: float = 0.6
    snow: float = 0.0
    lies: bool = False
    # Holds on to somebody's back. Then all places are counted from between their feet.
    clings: bool = False


@dataclass(frozen=True)
class Frames:
    """Pictures that follow each other: how long each stays, and whether they start again."""

    poses: tuple
    seconds: float
    loops: bool = False


def stepping(step, count, far, high, drag=0.0):
    """Both feet at one moment of the walk. The left one may drag behind instead of being lifted."""
    feet = []
    for late in (0.0, 0.5):
        at = (step / count + late) % 1
        # Down on the ground it goes back at an even pace, then it is swung forward.
        if at < 0.55:
            feet.append((far * (1 - 2 * at / 0.55), 0, 0, 0))
        else:
            swing = (at - 0.55) / 0.45
            lift = high * np.sin(np.pi * swing) * (1 - drag * (late > 0))
            feet.append((far * (2 * swing - 1), 0, lift, 0.5 * np.sin(np.pi * swing) * (1 - swing) + 0.35 * drag * (late > 0)))
    return tuple(feet)


class Creature:
    name: str
    # What it is, for whoever builds it into the game.
    about: str
    # Tiles that it gets ahead in one round of its walk.
    tiles = 1.8
    # The rows of its sheet.
    directions = (0, 1, 2, 3, 4)
    # How many colours its sheet may have.
    colours = 28
    # Its cell before that is halved, and where the feet are in it.
    canvas = (224, (112, 176))

    def frames(self):
        raise NotImplementedError

    def paint(self, look, pose):
        """Paints it, from what is lit by its fire to what is not."""
        raise NotImplementedError

    # Seen exactly from the side it would hide its face and its fire, so it is turned to the viewer a little.
    opened = {2: 0.42, 3: 0.10}

    def cells(self, view, pose):
        if not pose.lies:
            pose = replace(pose, turn=pose.turn + self.opened.get(view, 0.0))
        look = Look(Figure(), self.lying if pose.lies else view)
        self.paint(look, pose)
        return finish(look.figure)

    @property
    def lying(self):
        return Lying(axes=((0, 0, 1), (0.05, 1, 0), (-1, 0.05, 0)), origin=(46, -2, 12))


def claws(look, wrist, way, spread, part, length=14.0, count=3, thick=1.6):
    """Iron spikes where the fingers were, far enough apart to be told apart in the pixels of the world."""
    way = unit(way)
    side = unit(np.cross(way, [0.1, 0.0, 1.0] if abs(way[2]) < 0.9 else [1.0, 0, 0]))
    over = np.cross(side, way)
    for finger in range(count):
        aside = (finger - (count - 1) / 2) / max(1, (count - 1) / 2)
        root = wrist + side * aside * 4.2
        joint = root + (way + side * aside * spread + over * 0.25) * length * 0.5
        tip = joint + (way + side * aside * spread * 0.4 - over * 0.45) * length * (0.62 - 0.10 * abs(aside))
        limb(look, [root, joint, tip], [thick, thick, thick, 0.8], part, lambda seen, share: iron(seen, 5, 0.05, 0.72 - 0.30 * (share < 0.25)), nearer=1.5, detail=(70, 40))


def burning_pipe(look, points, behind, thick, pose, part=PIPE + 40):
    """The pipe that a boss has along its back. It has burst on the side that points `behind`, between its
    second and its third last place, and in it is the fire of the crack in the walker's back."""
    points = np.asarray(points, float)
    out = np.broadcast_to(behind, points.shape)[1:-2] * thick

    def rusty(seen, share):
        colours = frosted(seen, iron(seen, 121, 0.42), 0.14 + pose.snow, 123)
        colours[seen.mask & (np.abs(share - 0.88) < 0.015)] = INK
        return colours

    fire = lambda seen, *_: ember_glow(seen, 0.25 + 0.5 * pose.heat, 67)
    limb(look, points, [thick] * 4, part, rusty, nearer=1.0, ends=(1.0, 0.1), detail=(420, 90))
    lump(look, Bone(points[-1]), np.zeros(3), np.array([0.70, 0.70, 0.45]) * thick, part, fire, nearer=3.0)
    crack = points[1:-2]
    limb(look, crack + out * 0.66, np.array([0.50, 0.62, 0.52, 0.64, 0.50, 0.58, 0.46]) * thick, part, lambda seen, share: 0 * seen.mask + RAMP["burnt"][0], nearer=1.4, detail=(420, 60))
    limb(look, crack + out * 0.92, np.array([0.22, 0.38, 0.42, 0.32, 0.44, 0.38, 0.20]) * thick, part, fire, nearer=1.8, detail=(420, 50))


# ---- the walker -------------------------------------------------------------------------------------

class Walker(Creature):
    """A stoker who froze at his work and went on. Too tall, arms down to his shins, spikes for fingers, a
    jaw that hangs to his chest, and the fire of the boiler where his heart was."""

    name = "walker"
    about = "The most frequent one. The queue on the platform is made of it as well."
    trousers, coat = "dark", "dark"
    arm, forearm = 28.0, 31.0
    wide = 1.0

    def frames(self):
        base = Pose()
        # The head falls to one side, too far, and comes back.
        idle = (base, replace(base, hips=(0, 0, 45), nod=0.16), replace(base, tilt=0.95, look=0.25, jaw=0.7, hands=((9, 18, 27), (9, -19, 27)), spread=0.9),
                replace(base, tilt=0.80, look=0.25, jaw=0.5, hips=(0, 0, 45)))
        still = Pose(lean=0.06, hands=((2, 17, 24), (2, -17, 24)), nod=0.42, tilt=0.0, jaw=0.1, heat=0.12, snow=0.32, feet=((0, 0, 0, 0), (0, 0, 0, 0)))
        walk = []
        for step in range(6):
            feet = stepping(step, 6, 17, 7, drag=0.85)
            swing = np.cos(2 * np.pi * step / 6)
            walk.append(Pose(hips=(2, -2.0 * swing, 45 + 1.2 * np.cos(4 * np.pi * step / 6 + 0.6)), lean=0.34, turn=0.10 * swing, tip=-0.08 * swing, feet=feet,
                             hands=((11 - 7 * swing, 18, 29), (12 + 5 * swing, -18, 25)), tilt=0.12 + 0.16 * swing, nod=-0.02))
        draw = Pose(hips=(-3, 0, 43), lean=-0.10, hands=((2, 34, 92), (2, -34, 88)), elbows=((0, 1, -0.6), (0, -1, -0.6)), claws=((0.4, 0.5, 1), (0.4, -0.5, 1)),
                    spread=0.9, nod=-0.1, tilt=0.0, jaw=1.1, heat=0.85, feet=((8, 1, 0, 0), (-9, 1, 0, 0)))
        drawn = replace(draw, hips=(-6, 0, 41), lean=-0.24, hands=((-4, 27, 124), (-2, -27, 120)), claws=((0.7, 0.1, 0.8), (0.7, -0.1, 0.8)), jaw=1.7, heat=1.0)
        strike = Pose(hips=(9, 0, 42), lean=0.52, hands=((45, 10, 72), (43, -9, 66)), claws=((1, -0.1, -0.35), (1, 0.1, -0.35)), elbows=((0, 0.9, -0.3), (0, -0.9, -0.3)),
                      nod=-0.35, tilt=0.0, jaw=1.6, heat=1.0, feet=((17, 0, 0, 0), (-13, 0, 0, 0.3)))
        through = replace(strike, hips=(11, 0, 38), lean=0.78, hands=((37, -5, 25), (39, 7, 31)), claws=((0.5, -0.6, -0.8), (0.6, 0.6, -0.8)), nod=-0.5, jaw=1.2, heat=0.8)
        leap = Pose(hips=(4, 0, 52), lean=0.55, hands=((36, 16, 88), (34, -16, 84)), claws=((1, 0, 0.2), (1, 0, 0.2)), elbows=((0, 1, 0), (0, -1, 0)), nod=-0.45, jaw=1.2, heat=0.9,
                    feet=((10, 0, 22, 0.5), (-22, 0, 16, 0.9)), spread=0.8)
        hit = Pose(hips=(-4, 0, 44), lean=-0.24, turn=0.35, tip=0.12, hands=((16, 30, 52), (10, -31, 60)), nod=-0.55, tilt=0.35, jaw=0.9, heat=0.9, spread=0.9, feet=((7, 0, 0, 0), (-10, 0, 0, 0)))
        reel = Pose(hips=(-5, -3, 38), lean=-0.34, turn=-0.30, tip=-0.24, hands=((14, 33, 64), (-6, -32, 40)), nod=-0.5, tilt=-0.6, jaw=0.7, heat=0.35, spread=0.8,
                    feet=((14, 2, 0, -0.2), (-12, 3, 0, 0)))
        reeled = replace(reel, hips=(-2, 3, 37), lean=0.30, turn=0.2, tip=0.22, hands=((20, 26, 26), (12, -30, 44)), nod=0.4, tilt=0.6)
        burst = Pose(hips=(-3, 0, 34), lean=-0.38, hands=((6, 34, 66), (4, -34, 72)), claws=((0, 0.6, 0.8), (0, -0.6, 0.8)), nod=-0.8, tilt=0.2, jaw=1.9, heat=1.35, spread=1.0,
                     feet=((8, 1, 0, 0), (-8, 2, 0, 0)))
        kneels = Pose(hips=(-2, 0, 21), lean=0.62, hands=((26, 17, 8), (22, -20, 6)), claws=((1, 0.2, -0.1), (1, -0.2, -0.1)), nod=0.5, tilt=0.5, jaw=1.0, heat=0.45,
                      feet=((-20, 1, 0, 1.2), (-22, 1, 0, 1.2)))
        falls = Pose(lies=True, lean=0.0, hands=((8, 30, 66), (6, -33, 40)), elbows=((0.3, 1, 0), (0.3, -1, 0)), nod=0.0, tilt=0.35, jaw=1.0, heat=0.35, spread=0.7,
                     feet=((3, 3, 2, -0.3), (9, 5, 4, -0.3)))
        dead = replace(falls, hands=((-6, 33, 60), (-6, -34, 44)), tilt=0.7, jaw=1.3, heat=0.0, snow=0.18, feet=((0, 4, 0, -0.3), (0, 6, 0, -0.3)))
        return {
            "idle": Frames(idle, 0.28, True), "walk": Frames(tuple(walk), 0.0, True), "wind": Frames((draw, drawn), 0.12), "attack": Frames((strike, through), 0.11),
            "leap": Frames((leap,), 0.0), "hit": Frames((hit,), 0.09), "reel": Frames((reel, reeled), 0.22, True), "die": Frames((burst, kneels, falls), 0.17), "dead": Frames((dead,), 0.0),
            "waiting": Frames((still, replace(still, look=0.55, nod=0.2, tilt=0.1)), 1.6, True),
        }

    # Its pieces, from below.

    def legs(self, look, pose):
        hips = Bone(pose.hips, pose.turn * 0.4)
        for index, side in SIDES:
            forward, aside, lift, pitch = pose.feet[index]
            ankle = np.array([forward, side * (7.5 + aside), 7.0 + lift])
            hip = hips.at([0, side * 5.5, 0])
            knee, ankle = bend(hip, ankle, [1, side * 0.25, 0.1], 21.5, 21.0)

            def trouser(seen, share, index=index):
                colours = cloth(seen, 31 + index, self.trousers, middle=0.40)
                torn = share + 0.10 * noise(seen.v / 2.4, 0 * seen.v, 33 + index) > 0.86
                colours[torn & seen.mask] = skin(seen, 35, 0.30)[torn & seen.mask]
                return frosted(seen, colours, 0.12 + pose.snow, 37 + index)

            limb(look, [hip, knee, ankle], [7.6, 7.0, 5.6, 5.8, 4.9, 4.2], LEG + index, trouser)
            body.boot(look.figure, look.view, ankle, pose.turn * 0.4 + side * 0.10, pitch, BOOT + index)

    def chest(self, look, pose):
        """The coat, the harness, and the hole that was burnt through both."""
        bone = Bone(pose.hips, pose.turn, pose.lean, pose.tip)

        def coat(seen, angle, up):
            colours = cloth(seen, 41, self.coat, fold=0.35 * np.cos(angle * 5) * (up < 14), middle=0.42)
            aside, behind = np.abs(angle), np.pi - np.abs(angle)
            harness = (np.abs(aside - 0.72) < 0.13) | (np.abs(behind - 0.10 - (up - 8) * 0.022) < 0.12) | (np.abs(up - 11) < 1.9)
            colours[harness] = leather(seen, 43, 0.62)[harness]
            colours[seams(seen, harness.astype(int))] = INK
            colours = bloodied(seen, colours, 0.9 - (angle / 0.75) ** 2 - ((up - 11) / 14.0) ** 2, 45)
            colours = frosted(seen, colours, 0.30 + pose.snow, 47)
            return self.burnt_through(seen, colours, angle, up, pose.heat)

        trunk(look, bone, [-2, 8, 20, 32, 38, 41], [11.5, 10.5, 12.5, 15.0, 11.5, 6.0], [8.0, 7.2, 8.8, 9.0, 7.5, 5.0], CHEST, coat)

        def skirt(seen, angle, up):
            colours = cloth(seen, 51, self.coat, fold=0.5 * np.cos(angle * 5.2 + 1), middle=0.36)
            return frosted(seen, colours, 0.08 + pose.snow, 53)

        trunk(look, Bone(pose.hips, pose.turn * 0.7, pose.lean * 0.3), [-19, -8, 3], [16.5, 14.0, 11.5], [15.0, 13.0, 8.6], SKIRT, skirt, nearer=2.5, torn=10.0, seed=3)
        return bone

    HOLE = 25.0

    def burnt_through(self, seen, colours, angle, up, heat):
        edge = 0.30 * noise(angle * 6, up / 2.2, 61)
        far = np.sqrt((angle / 0.62) ** 2 + ((up - self.HOLE) / 9.0) ** 2) + edge * 0.35
        hole = seen.mask & (far < 1)
        colours[seen.mask & (far < 1.22)] = RAMP["burnt"][0]
        colours[hole] = BLACK
        lit = hole & (far < 0.35 + 0.55 * min(heat, 1.0))
        colours[lit] = ember_glow(seen, heat * 1.05 - far * 0.75, 63)[lit]
        # Two bars of the grate still hold.
        bars = hole & (np.abs((up - self.HOLE) + angle * 5.0) % 7.6 < 1.7)
        colours[bars] = np.where(far < 0.7, RAMP["iron"][1], RAMP["iron"][2])[bars]
        # Behind, a crack along the spine.
        spine = np.pi - np.abs(angle)
        crack = seen.mask & (spine < 0.055 + 0.05 * noise(up / 2.5, 0 * up, 65)) & (up > 12) & (up < 34)
        colours[seen.mask & (spine < 0.20) & (up > 11) & (up < 35)] = RAMP["burnt"][0]
        colours[crack] = ember_glow(seen, 0.25 + 0.5 * heat, 67)[crack]
        return colours

    def pipes(self, look, bone, pose):
        for index, line in enumerate(([(-6, 5, 28), (-14, 6, 34), (-15, 7, 53), (-20, 7.5, 57)], [(-6, -5, 26), (-13, -6, 31), (-16, -8, 45)])):
            limb(look, [bone.at(place) for place in line], [2.5, 2.4, 2.4, 2.9], PIPE + index,
                 lambda seen, share: frosted(seen, iron(seen, 71, 0.42), 0.14 + pose.snow, 73), detail=(130, 80))

    def arms(self, look, bone, pose):
        for index, side in SIDES:
            shoulder = bone.at([0, side * 14.5 * self.wide, 34])
            elbow, wrist = bend(shoulder, pose.hands[index], pose.elbows[index], self.arm, self.forearm)

            def sleeve(seen, share, index=index):
                colours = cloth(seen, 81 + index, self.coat, middle=0.46)
                torn = seen.mask & (share + 0.13 * noise(seen.v / 2.6, 0 * seen.v, 83 + index) > 0.76)
                colours[torn] = skin(seen, 85)[torn]
                colours = bloodied(seen, colours, (share - 0.86) * 5, 87 + index)
                return frosted(seen, colours, 0.20 + pose.snow, 89 + index)

            def bare(seen, share, index=index):
                colours = skin(seen, 91 + index, 0.50)
                return bloodied(seen, colours, (share - 0.30) * 3.2, 93 + index, 0.08)

            limb(look, [shoulder, elbow], [6.0, 5.4, 4.7, 4.5], ARM + index, sleeve)
            limb(look, [elbow, wrist], [4.0, 4.1, 3.4, 2.9, 3.3], FOREARM + index, bare, nearer=0.4)
            claws(look, wrist, pose.claws[index] if pose.claws[index] is not None else wrist - elbow, pose.spread, HAND + index)
            plate = Bone(shoulder, pose.turn, pose.lean)

            def armour(seen, around, up, index=index):
                colours = iron(seen, 95 + index, 0.34, 0.50)
                colours[seams(seen, (up > 0.05).astype(int))] = INK
                return frosted(seen, colours, 0.42 + pose.snow, 97 + index)

            lump(look, plate, np.array([-0.5, side * 1.0, 1.5]), np.array([8.4, 7.4, 6.6]), SHOULDER + index, armour, nearer=1.0, square=0.8)
            if not pose.lies:
                icicles(look, [elbow + [-1, 0, -3.5], elbow + [1, side, -3.5]], (7, 4), ICE)

    def head(self, look, bone, pose):
        neck = bone.at([1.5, 0, 38])
        top = bone.at([8.0, 0, 49.0])
        limb(look, [neck, (neck + top) / 2 + [1, 0, -1], top], [4.4, 3.6, 3.8], EXTRA, lambda seen, share: bloodied(seen, skin(seen, 101, 0.36), 0.1 - share, 103))
        head = Bone(top, pose.turn + pose.look, pose.nod, pose.tilt)
        self.skull(look, head, pose)
        return head

    def skull(self, look, head, pose):
        def face(seen, around, up):
            aside = np.abs(around)
            colours = skin(seen, 105, 0.44)
            # What is left of his hair, frozen to the skin in strands that hang into the face.
            strand = 0.42 * noise(around * 5, 0 * up, 107)
            hair = (up > 0.84 + strand - 0.75 * np.clip(aside - 1.1, 0, 1.3)) & (up > -0.62)
            colours[hair] = cloth(seen, 109, "dark", middle=0.36)[hair]
            colours = frosted(seen, colours, 0.20 + pose.snow, 111)
            hollow = ((aside - 0.55) / 0.36) ** 2 + ((up - 0.36) / 0.21) ** 2
            colours[(hollow < 1.7) & ~hair] = RAMP["dead"][0]
            colours[hollow < 0.8] = BLACK
            mouth = (aside < 0.70) & (up < -0.20)
            colours[mouth] = BLACK
            colours[(aside < 0.15) & (np.abs(up - 0.04) < 0.08)] = RAMP["dead"][0]
            cheek = (aside > 0.72) & (aside < 1.25) & (up < 0.10)
            colours = bloodied(seen, colours, np.where(cheek, 0.25, -1.0), 112)
            teeth = (aside < 0.66) & (up < -0.20) & (up > -0.38) & ((around * 6.5) % 1 < 0.62)
            colours[teeth] = RAMP["dead"][4]
            return colours

        lump(look, head, np.array([0, 0, 2.0]), np.array([8.6, 7.4, 9.6]), HEAD, face, nearer=1.5)
        drop = 5.0 + 5.0 * pose.jaw
        jaw = Bone(head.at([2.2, 0, -5.0]), 0.0, 0.0)
        jaw.axes = head.axes

        def mandible(seen, around, up):
            aside = np.abs(around)
            colours = bloodied(seen, skin(seen, 113, 0.50), -0.1 - up, 115)
            throat = (aside < 0.80) & (up > -0.62)
            colours[throat] = BLACK
            if pose.jaw > 1:
                fire = throat & (aside < 0.45) & (up > -0.1)
                colours[fire] = ember_glow(seen, 0.62 * min(pose.heat, 1.1) - 0.5 * aside, 117)[fire]
            teeth = (aside < 0.78) & (np.abs(up + 0.52) < 0.13) & ((around * 5.5) % 1 < 0.55)
            colours[teeth] = RAMP["dead"][4]
            return colours

        lump(look, jaw, np.array([0.6, 0, -drop * 0.62]), np.array([6.4, 5.8, 4.0 + drop * 0.72]), JAW, mandible, nearer=1.0, square=0.85)
        if not pose.lies:
            chin = jaw.at([3.5, 0, -drop * 1.25 - 3.5])
            icicles(look, [chin + [0, -2.5, 1], chin, chin + [0, 2.6, 1.5]], (6, 9, 4), ICE + 1)

    def paint(self, look, pose):
        self.legs(look, pose)
        bone = self.chest(look, pose)
        self.pipes(look, bone, pose)
        self.arms(look, bone, pose)
        x, y, _ = on_screen(look.view, bone.at([9.0, 0, self.HOLE]))
        if (look.lying or look.view < 3) and pose.heat > 0.2:
            lit_by_fire(look.figure, x, y, 13 + 17 * pose.heat, 0.55 + 0.35 * pose.heat)
        self.head(look, bone, pose)


# ---- the crawler ------------------------------------------------------------------------------------

class Crawler(Creature):
    """The upper half of a passenger. It walks on its arms, elbows above its back like a spider. Its head
    is on the wrong way up, so the hair hangs down from under the glowing eyes and the mouth is on top."""

    name = "crawler"
    about = "Half of somebody, fast, and it jumps. It rears up before that."
    tiles = 1.5
    opened = {2: 0.30, 3: 0.05}

    def frames(self):
        base = Pose(hips=(-15, 0, 12), lean=1.16, feet=(), hands=((37, 20, 3), (33, -20, 3)), elbows=((-0.2, 0.8, 1), (-0.2, -0.8, 1)),
                    claws=((1, 0.25, -0.35), (1, -0.25, -0.35)), nod=0.0, tilt=0.15, jaw=0.4, heat=0.7)
        idle = (base, replace(base, tilt=0.35, look=0.15, hips=(-15, 0, 11)), replace(base, tilt=-0.75, look=-0.2, jaw=0.9), replace(base, tilt=-0.6, look=-0.2, hips=(-15, 0, 11), jaw=0.6))
        walk = []
        for step in range(6):
            turn = 2 * np.pi * step / 6
            hands = []
            for late, side in ((0, 1), (np.pi, -1)):
                hands.append((34 + 15 * np.cos(turn + late), side * 20, 3 + 13 * max(0.0, -np.sin(turn + late))))
            walk.append(replace(base, hips=(-15 + 2 * np.sin(2 * turn), 2 * np.sin(turn), 12 + 2.0 * abs(np.sin(turn))), turn=0.16 * np.cos(turn), tip=0.12 * np.sin(turn),
                                hands=tuple(hands), tilt=0.15 + 0.2 * np.cos(turn), look=-0.16 * np.cos(turn), nod=0.05))
        rears = replace(base, hips=(-12, 0, 11), lean=0.62, hands=((16, 36, 40), (14, -36, 38)), elbows=((-0.3, 1, 0.5), (-0.3, -1, 0.5)), claws=((0.6, 0.4, 0.7), (0.6, -0.4, 0.7)), tilt=0.0, jaw=1.2,
                        heat=1.0, spread=0.9)
        reared = replace(rears, hips=(-14, 0, 11), lean=0.14, hands=((6, 34, 74), (4, -34, 72)), claws=((0.8, 0.2, 0.6), (0.8, -0.2, 0.6)), jaw=1.9)
        jumps = replace(base, hips=(-14, 0, 34), lean=1.12, hands=((47, 15, 50), (45, -15, 46)), elbows=((0, 1, 0.4), (0, -1, 0.4)), claws=((1, 0, 0.1), (1, 0, 0.1)), nod=-0.3, tilt=0.0, jaw=1.9, heat=1.0, spread=0.9)
        lands = replace(jumps, hips=(-6, 0, 18), lean=1.32, hands=((44, 6, 14), (42, -8, 12)), claws=((0.8, -0.4, -0.5), (0.8, 0.4, -0.5)), jaw=1.4)
        hit = replace(base, hips=(-17, 0, 12), lean=0.80, turn=0.3, tip=0.25, hands=((28, 32, 22), (24, -30, 5)), nod=-0.4, tilt=0.6, jaw=1.2)
        reel = replace(base, hips=(-14, -4, 12), lean=1.0, tip=0.75, turn=-0.3, hands=((20, 34, 34), (22, -30, 3)), tilt=0.9, jaw=0.9, heat=0.4, spread=0.9)
        reeled = replace(reel, hips=(-14, 3, 11), tip=-0.55, turn=0.25, hands=((26, 30, 3), (18, -36, 30)), tilt=-0.7)
        burst = replace(reared, hips=(-15, 0, 10), lean=-0.08, hands=((8, 40, 44), (2, -40, 50)), nod=-0.6, tilt=0.4, jaw=2.1, heat=1.1)
        sinks = replace(base, hips=(-15, 0, 10), lean=1.30, hands=((32, 31, 3), (22, -36, 3)), nod=0.4, tilt=0.7, jaw=1.0, heat=0.35)
        # On somebody's back: its claws are in their chest, its head lies on their right shoulder, and it breathes into their ear.
        clings = Pose(hips=(-21, 3, 27), lean=0.16, tip=0.10, feet=(), hands=((14, 11, 43), (14, -9, 47)), elbows=((-0.1, 0.9, 0.8), (-0.1, -0.9, 0.8)), claws=((0.45, -0.5, -0.75), (0.45, 0.5, -0.75)),
                      nod=0.0, tilt=0.35, look=-0.15, jaw=0.5, heat=0.8, clings=True)
        breathes = replace(clings, hips=(-22, 3, 28.5), tilt=0.15, jaw=1.1, heat=1.0)
        shifts = replace(clings, hips=(-21, 4, 27.5), tilt=-0.35, look=-0.35, jaw=1.3, heat=1.0, hands=((14, 11, 43), (13, -11, 53)))
        dead = replace(base, hips=(-16, 0, 8), lean=1.50, tip=0.12, hands=((40, 24, 2), (4, -42, 2)), elbows=((0, 1, 0.1), (0, -1, 0.1)), nod=0.6, tilt=1.2, jaw=1.5, heat=0.0)
        return {
            "idle": Frames(idle, 0.24, True), "walk": Frames(tuple(walk), 0.0, True), "wind": Frames((rears, reared), 0.10), "attack": Frames((jumps, lands), 0.14),
            "leap": Frames((replace(jumps, jaw=1.2),), 0.0), "hit": Frames((hit,), 0.09), "reel": Frames((reel, reeled), 0.20, True), "die": Frames((burst, sinks, replace(dead, heat=0.2)), 0.14),
            "dead": Frames((replace(dead, snow=0.22),), 0.0), "cling": Frames((clings, breathes, clings, shifts), 0.30, True),
        }

    def cells(self, view, pose):
        """What is on somebody's back is cut where they are in front of it, so that it can be laid over them."""
        if not pose.clings:
            return super().cells(view, pose)
        if view < 2:
            # Seen from the front it would hide behind their head.
            pose = replace(pose, hips=np.add(pose.hips, (5, 7, 4)), tip=pose.tip + 0.22)
        look = Look(Figure(), view)
        figures.paint_legs(look.figure, view, CARRIER, np.zeros(3), figures.feet_of("stand", view))
        figures.paint_upper(look.figure, view, CARRIER, "idle", from_reference=False)
        look.figure.part[look.figure.part >= 0] = CARRIED
        self.paint(look, pose)
        hidden = look.figure.part == CARRIED
        for layer, empty in ((look.figure.cells, -1), (look.figure.part, -1), (look.figure.depth, -1e9)):
            layer[hidden] = empty
        return finish(look.figure)

    def paint(self, look, pose):
        bone = Bone(pose.hips, pose.turn, pose.lean, pose.tip)
        (self.holds_on if pose.clings else self.remains)(look, bone, pose)
        self.coat(look, bone, pose)
        self.arms(look, bone, pose)
        self.head(look, bone, pose)

    def remains(self, look, bone, pose):
        """What it drags behind it: the spine and three ropes that are frozen to the ground's colour."""
        x, y, z = pose.hips
        sway = 9 * pose.turn + 5 * pose.tip
        end = lambda far, aside, up: np.array([x - far, y + aside + sway * far / 40, max(2.5, min(z, up + (z - 12) * max(0.0, 1 - far / 60)))])

        def bones(seen, share):
            bead = (seen.u % 5.2) < 1.5
            colours = skin(seen, 201, 0.62)
            colours[bead] = RAMP["gore"][1]
            return frosted(seen, colours, 0.10 + pose.snow, 203)

        limb(look, [bone.at([0, 0, 3]), end(12, 1, 7), end(26, 3, 4), end(37, 0, 3)], [4.2, 3.6, 2.9, 1.7], EXTRA, bones, detail=(200, 90))
        for index, (far, aside, thick) in enumerate(((34, -12, 2.6), (46, 9, 2.3), (27, 15, 2.8))):
            def rope(seen, share, index=index):
                value = 0.32 + 0.75 * (seen.light - 0.5) + 0.12 * np.sin(seen.u * 0.9)
                return frosted(seen, tones("gore", np.clip(value, 0.05, 0.95)), 0.12 + pose.snow, 205 + index)

            limb(look, [bone.at([0, aside * 0.25, 2]), end(far * 0.35, aside * 0.8, 4), end(far * 0.7, aside * 0.7, 2.5), end(far, aside * 1.25, 2.5)], [thick, thick * 1.25, thick, thick * 1.2, thick * 0.6],
                 EXTRA + 1 + index, rope, detail=(200, 80))

    def holds_on(self, look, bone, pose):
        """The ropes are slung around the waist of whoever carries it, and the spine hangs down behind them."""
        sway = 5 * pose.tilt

        def rope(seen, share):
            value = 0.36 + 0.75 * (seen.light - 0.5) + 0.12 * np.sin(seen.u * 0.9)
            return frosted(seen, tones("gore", np.clip(value, 0.05, 0.95)), 0.10, 205)

        def bones(seen, share):
            colours = skin(seen, 201, 0.62)
            colours[(seen.u % 5.2) < 1.5] = RAMP["gore"][1]
            return colours

        x, y, z = pose.hips
        limb(look, [bone.at([0, 0, 3]), [x - 3, y + sway * 0.3, z - 9], [x - 2, y + sway, z - 20]], [4.2, 3.4, 1.7], EXTRA, bones, detail=(200, 90))
        for index, (side, down) in enumerate(((1, 0.0), (-1, 5.0))):
            around = [[-1 + 19 * np.cos(a), side * 20 * np.sin(a), 30 - down + 3 * np.cos(2 * a)] for a in np.linspace(np.pi * 0.95, 0.12, 9)]
            limb(look, [bone.at([0, side * 4, 1]), *around], [2.8, 3.4, 2.7, 3.2, 1.6], EXTRA + 1 + index, rope, nearer=6.0, detail=(320, 80))

    def coat(self, look, bone, pose):
        def cloth_of(seen, angle, up):
            colours = cloth(seen, 211, "navy", fold=0.3 * np.cos(angle * 6), middle=0.50)
            behind = np.pi - np.abs(angle)
            colours[(behind < 0.05) & seen.mask] = INK
            colours = bloodied(seen, colours, (7 - up) / 7, 213)
            return frosted(seen, colours, 0.46 + pose.snow, 215)

        trunk(look, bone, [-9, 0, 10, 22, 29, 34], [13.0, 10.0, 12.0, 14.5, 12.5, 6.0], [9.5, 7.5, 8.5, 9.0, 8.0, 5.0], CHEST, cloth_of, torn=9.0, seed=5)

    def arms(self, look, bone, pose):
        for index, side in SIDES:
            shoulder = bone.at([0, side * 13.5, 27])
            elbow, wrist = bend(shoulder, pose.hands[index], pose.elbows[index], 27.0, 34.0)

            def sleeve(seen, share, index=index):
                colours = cloth(seen, 221 + index, "navy", middle=0.52)
                torn = seen.mask & (share + 0.14 * noise(seen.v / 2.6, 0 * seen.v, 223 + index) > 0.72)
                colours[torn] = skin(seen, 225)[torn]
                return frosted(seen, colours, 0.34 + pose.snow, 227 + index)

            def bare(seen, share, index=index):
                return bloodied(seen, skin(seen, 229 + index, 0.52), (share - 0.45) * 3.0, 231 + index, 0.06)

            limb(look, [shoulder, elbow], [6.6, 5.8, 4.7, 4.4], ARM + index, sleeve)
            limb(look, [elbow, wrist], [4.0, 3.9, 3.2, 2.7, 3.4], FOREARM + index, bare, nearer=0.4)
            claws(look, wrist, pose.claws[index], pose.spread, HAND + index, length=15.0)
            if pose.hands[index][2] < 40:
                icicles(look, [elbow + [-2, 0, -3], elbow + [2, 0, -3]], (6, 9), ICE)

    def head(self, look, bone, pose):
        neck = bone.at([0, 0, 32])
        ahead = np.array([np.cos(pose.turn), np.sin(pose.turn), 0])
        upright = max(0.0, np.cos(pose.lean))
        top = neck + ahead * (12 - 3 * upright) + np.array([0, 0, 5.0 + 7 * upright])
        limb(look, [bone.at([0, 0, 27]), neck + ahead * 5, top], [5.0, 3.8, 3.8], EXTRA + 6, lambda seen, share: bloodied(seen, skin(seen, 241, 0.42), 0.35 - share, 243))
        head = Bone(top, pose.turn + pose.look, pose.nod, pose.tilt)
        gape = 0.20 + 0.16 * pose.jaw
        # Hair falls towards the ground, which is where his crown is.
        for strand in range(7):
            a = -1.35 + 0.45 * strand
            root = head.at([5.5 * np.cos(a) - 1, 7.0 * np.sin(a), -7.0])
            limb(look, [root, root + [-1, 0, -4], root + [-2.0, 0.6 * np.sin(strand * 2.4), -8 - 3 * np.sin(strand * 1.7) ** 2]], [1.9, 1.6, 0.6], EXTRA + 7,
                 lambda seen, share: frosted(seen, tones("dark", np.clip(0.36 + 0.7 * (seen.light - 0.5), 0.02, 0.9)), 0.14 * share, 245), detail=(60, 40))

        def face(seen, around, up):
            aside = np.abs(around)
            colours = skin(seen, 247, np.where(aside > 1.3, 0.40, 0.52))
            # Behind, the skull is split and some of the scalp is still on it.
            behind = np.pi - aside
            crack = np.abs(behind * np.sign(around) - 0.20 * np.sin(up * 7) + 0.1 * noise(up * 6, 0 * up, 248)) < 0.09
            scalp = (aside > 1.45) & (noise(around * 1.7, up * 1.9, 246) + 0.4 * noise(around * 6, up * 6, 245) > 0.12)
            colours[scalp] = cloth(seen, 250, "dark", middle=0.34)[scalp]
            colours = frosted(seen, colours, 0.20 + pose.snow, 249)
            colours = bloodied(seen, colours, np.where(aside > 1.3, 0.55 - 4.5 * np.abs(behind * np.sign(around) - 0.20 * np.sin(up * 7)), -1.0), 244)
            colours[crack & (aside > 1.3)] = BLACK
            colours[up < -0.62] = cloth(seen, 251, "dark")[up < -0.62]
            socket = ((aside - 0.52) / 0.40) ** 2 + ((up + 0.26) / 0.26) ** 2
            colours[(socket < 1.35)] = RAMP["dead"][0]
            colours[socket < 1.0] = BLACK
            glow = socket < 0.42
            colours[glow] = ember_glow(seen, 1.0 - 1.1 * socket if pose.heat > 0.3 else 0 * socket, 253)[glow] if pose.heat > 0.05 else BLACK
            # The mouth sits over the eyes and opens towards the sky.
            low, high = 0.16, 0.16 + 2 * gape
            mouth = (aside < 0.72) & (up > low) & (up < high)
            colours = bloodied(seen, colours, 0.8 - ((up - low - gape) / (gape + 0.15)) ** 2 - (around / 0.95) ** 2, 255)
            colours[mouth] = BLACK
            edge = np.minimum(up - low, high - up)
            teeth = mouth & (edge < 0.13) & ((around * 6.0) % 1 < 0.60)
            colours[teeth] = RAMP["dead"][4]
            return colours

        lump(look, head, np.array([0, 0, 1.0 + 1.2 * pose.jaw]), np.array([9.0, 8.0, 9.4 + 1.6 * pose.jaw]), HEAD, face, nearer=2.0)


# ---- the shooter ------------------------------------------------------------------------------------

class Shooter(Walker):
    """A platelayer whose right arm has grown together with a nail gun that his own fire drives. Somebody
    has emptied it into his face: there are only nails."""

    name = "shooter"
    about = "Keeps away and fires nails. It levels the gun and its muzzle glows before it does. The gun is part of it, so none has to be put into its hand."
    coat, trousers = "canvas", "dark"
    arm, forearm = 25.0, 24.0
    HOLE = 22.0

    def frames(self):
        aside = ((0.1, 0.8, -0.8), (-0.3, -0.7, -0.4))
        base = Pose(lean=0.12, hands=((16, 20, 44), (8, -17, 34)), elbows=aside, claws=((0.55, 0.0, -0.75), None), nod=0.05, tilt=-0.16, heat=0.45, jaw=0.0)
        idle = (base, replace(base, hips=(0, 0, 45), nod=0.12), replace(base, look=0.6, tilt=-0.35), replace(base, look=0.6, tilt=-0.35, hips=(0, 0, 45), hands=((16, 20, 47), (8, -17, 34))))
        walk = []
        for step in range(6):
            swing = np.cos(2 * np.pi * step / 6)
            walk.append(replace(base, hips=(1, -1.5 * swing, 45 + np.cos(4 * np.pi * step / 6 + 0.6)), lean=0.22, turn=0.08 * swing, feet=stepping(step, 6, 16, 7), tilt=-0.16 - 0.08 * swing,
                                hands=((17 - 2 * swing, 20, 44 + 1.5 * swing), (10 + 6 * swing, -17, 34))))
        level = replace(base, hips=(-2, 0, 43), lean=0.05, turn=0.30, hands=((28, 9, 72), (30, -5, 66)), claws=((1, 0.0, 0.05), (0.6, 0.6, 0.4)), tilt=0.25, look=-0.30, heat=0.8, feet=((-9, 1, 0, 0), (10, 1, 0, 0)))
        ready = replace(level, hips=(-3, 0, 41), hands=((30, 8, 74), (33, -5, 68)), heat=1.05)
        kick = replace(ready, hips=(-5, 0, 41), lean=-0.06, hands=((24, 9, 77), (27, -5, 71)), claws=((1, 0.0, 0.16), (0.6, 0.6, 0.4)), heat=1.1)
        leap = replace(base, hips=(4, 0, 52), lean=0.45, hands=((26, 22, 66), (30, -18, 84)), claws=((1, 0.2, 0.2), (1, 0, 0.2)), feet=((10, 0, 22, 0.5), (-22, 0, 16, 0.9)), heat=0.8)
        hit = replace(base, hips=(-4, 0, 44), lean=-0.22, turn=0.35, tip=0.12, hands=((14, 31, 58), (10, -30, 56)), claws=((0.6, 0.7, 0.4), None), nod=-0.45, tilt=0.35, heat=0.9)
        reel = replace(base, hips=(-5, -3, 38), lean=-0.32, turn=-0.30, tip=-0.24, hands=((12, 31, 60), (-6, -30, 42)), claws=((0.3, 0.9, 0.5), None), nod=-0.4, tilt=-0.6, heat=0.3,
                       feet=((14, 2, 0, -0.2), (-12, 3, 0, 0)))
        reeled = replace(reel, hips=(-2, 3, 37), lean=0.30, turn=0.2, tip=0.22, hands=((18, 24, 32), (12, -28, 44)), claws=((0.6, 0.2, -0.8), None), nod=0.4, tilt=0.6)
        burst = replace(base, hips=(-3, 0, 34), lean=-0.36, hands=((6, 31, 78), (4, -32, 70)), claws=((0.1, 0.5, 1), (0, -0.6, 0.8)), nod=-0.7, tilt=0.2, heat=1.35, feet=((8, 1, 0, 0), (-8, 2, 0, 0)))
        kneels = replace(base, hips=(-2, 0, 21), lean=0.60, hands=((24, 17, 17), (22, -20, 7)), claws=((0.8, 0.2, -0.6), (1, -0.2, -0.1)), nod=0.5, tilt=0.4, heat=0.4, feet=((-20, 1, 0, 1.2), (-22, 1, 0, 1.2)))
        falls = replace(base, lies=True, lean=0.0, hands=((8, 27, 64), (6, -30, 40)), elbows=((0.3, 1, 0), (0.3, -1, 0)), claws=((0, 0.7, -0.7), None), nod=0.0, tilt=0.35, heat=0.3,
                        feet=((3, 3, 2, -0.3), (9, 5, 4, -0.3)))
        dead = replace(falls, hands=((-6, 30, 58), (-6, -32, 44)), tilt=0.6, heat=0.0, snow=0.18, feet=((0, 4, 0, -0.3), (0, 6, 0, -0.3)))
        return {
            "idle": Frames(idle, 0.40, True), "walk": Frames(tuple(walk), 0.0, True), "wind": Frames((level, ready), 0.20), "attack": Frames((kick, ready), 0.065),
            "leap": Frames((leap,), 0.0), "hit": Frames((hit,), 0.09), "reel": Frames((reel, reeled), 0.22, True), "die": Frames((burst, kneels, falls), 0.17), "dead": Frames((dead,), 0.0),
        }

    def held(self, bone, pose):
        """The wrist inside the gun, and where the gun points."""
        shoulder = bone.at([0, 14.5, 34])
        elbow, wrist = bend(shoulder, pose.hands[RIGHT], pose.elbows[RIGHT], self.arm, self.forearm)
        return elbow, wrist, unit(pose.claws[RIGHT])

    MUZZLE = 25.0

    def muzzles(self):
        """Where the nails come out while it fires, for each direction."""
        found = {}
        for view in self.directions:
            pose = self.frames()["attack"].poses[0]
            pose = replace(pose, turn=pose.turn + self.opened.get(view, 0.0))
            _, wrist, way = self.held(Bone(pose.hips, pose.turn, pose.lean, pose.tip), pose)
            found[view] = on_screen(view, wrist + way * self.MUZZLE)[:2]
        return found

    def pipes(self, look, bone, pose):
        # One hose carries the steam from his back to the gun.
        elbow, wrist, way = self.held(bone, pose)
        line = [bone.at([-6, 3, 26]), bone.at([-12, 9, 34]), (bone.at([-9, 20, 30]) + elbow) / 2 + [-3, 3, 0], elbow + [-3, 2, -4], wrist - way * 3 + [-1, 2, 0]]
        limb(look, line, [2.4, 2.2, 2.2, 2.2, 2.4], PIPE, lambda seen, share: self.ribbed(seen, pose), detail=(200, 70))
        lump(look, bone, np.array([-10.0, -2, 26]), np.array([6.0, 8.6, 9.0]), PIPE + 1, lambda seen, around, up: frosted(seen, self.banded(seen, up), 0.30 + pose.snow, 303), square=0.75)

    def ribbed(self, seen, pose):
        colours = iron(seen, 301, 0.12, 0.42)
        colours[seen.mask & (seen.u % 3.4 < 1.0)] = INK
        return frosted(seen, colours, 0.08 + pose.snow, 302)

    def banded(self, seen, up):
        colours = iron(seen, 304, 0.40, 0.48)
        colours[seen.mask & (np.abs(np.abs(up) - 0.45) < 0.07)] = INK
        return colours

    def arms(self, look, bone, pose):
        # The left one is still a hand. The right one ends where the gun begins.
        super().arms(look, bone, pose)
        _, wrist, way = self.held(bone, pose)
        over = unit(np.cross(np.cross(way, [0, 0, 1.0]), way)) if abs(way[2]) < 0.95 else np.array([1.0, 0, 0])
        hot = pose.heat

        def housing(seen, share):
            colours = iron(seen, 311, 0.30, 0.54)
            colours[seen.mask & ((np.abs(share - 0.30) < 0.04) | (np.abs(share - 0.86) < 0.04))] = INK
            return frosted(seen, bloodied(seen, colours, 0.25 - share * 1.6, 313), 0.16 + pose.snow, 312)

        def barrel(seen, share):
            colours = iron(seen, 314, 0.15, 0.50)
            if hot > 0.7:
                near = share + 0.05 * noise(seen.v, seen.u, 315) > 1.25 - 0.55 * hot
                colours[near & seen.mask] = ember_glow(seen, (share - 0.55) * 1.3 * hot, 316)[near & seen.mask]
            colours[seen.mask & (share > 0.985)] = BLACK
            return colours

        limb(look, [wrist - way * 7, wrist + way * 11], [5.4, 6.4, 6.4, 5.4], EXTRA + 8, housing, nearer=1.6, ends=(0.5, 0.35))
        limb(look, [wrist + way * 10, wrist + way * self.MUZZLE], [2.9, 2.7, 2.7, 3.2], EXTRA + 9, barrel, nearer=1.8, ends=(0.3, 0.15))
        # The magazine below, nails standing out of it in a row.
        root = wrist + way * 5 - over * 6
        limb(look, [root, root - over * 7 - way * 2], [3.6, 3.4], EXTRA + 10, lambda seen, share: iron(seen, 317, 0.5, 0.46), nearer=1.4, ends=(0.3, 0.3))
        for nail in range(3):
            start = root + way * (3.5 + nail * 2.6) - over * 0.5
            limb(look, [start, start - over * 5.0], [0.85, 0.7], EXTRA + 11, lambda seen, share: iron(seen, 318, 0.0, 0.75), nearer=1.2, detail=(40, 30))

    def skull(self, look, head, pose):
        def wrapped(seen, around, up):
            # A bandage that has frozen through, wound around where the face was.
            wind = up * 5.2 + 0.55 * np.sin(around + 0.6)
            inside = wind % 1
            value = 0.40 + 0.65 * (seen.light - 0.5) + np.interp(inside, [0, 0.25, 0.8, 1], [-0.14, 0.08, 0.0, -0.12])
            colours = tones("wrap", np.clip(value, 0.02, 0.95))
            colours[seams(seen, np.floor(wind).astype(int))] = RAMP["dead"][0]
            colours = bloodied(seen, colours, 0.75 - (around / 0.85) ** 2 - ((up + 0.05) / 0.65) ** 2, 321)
            cap = up > 0.62 + 0.10 * noise(around * 4, 0 * up, 322)
            colours[cap] = cloth(seen, 323, "canvas", middle=0.40)[cap]
            return frosted(seen, colours, 0.24 + pose.snow, 324)

        lump(look, head, np.array([0, 0, 0.5]), np.array([9.0, 7.8, 11.0]), HEAD, wrapped, nearer=1.5)
        # Every nail went in from the front. Their heads catch the light.
        for number, (aside, up) in enumerate(((-0.62, 0.30), (-0.15, 0.42), (0.40, 0.34), (0.72, 0.05), (-0.42, 0.02), (0.08, 0.08), (0.46, -0.28), (-0.70, -0.30), (-0.16, -0.34), (0.16, -0.62))):
            way = np.array([np.cos(aside), np.sin(aside), up])
            start = np.array([8.0, 6.8, 10.0]) * way
            long = 2.2 + 2.0 * abs(np.sin(number * 2.3))
            tip = start + unit(way * [1, 0.7, 0.8]) * long
            limb(look, [head.at(start), head.at(tip)], [0.7, 0.7], HAND + 5, lambda seen, share: iron(seen, 325, 0.1, 0.36), nearer=2.5, ends=(0.2, 0.2), detail=(40, 30))
            x, y, depth = on_screen(look.view, head.at(tip))
            x, y = int(np.floor(x)), int(np.floor(y))
            if 1 < x < kit.CELL - 2 and 1 < y < kit.CELL - 2 and look.figure.depth[y, x] < depth + 4:
                look.figure.stamp(x - 1, y, np.array([[RAMP["iron"][4], RAMP["iron"][3]]]), HAND + 5, depth + 4)


# ---- the brute --------------------------------------------------------------------------------------

class Brute(Creature):
    """Two men wide. A smith with the door of a boiler in his chest, a steam hammer for a right arm, and a
    sack that somebody has nailed over his head."""

    name = "brute"
    about = "Slow until it charges with its head down. Lifts the hammer over its head and the door in its chest blazes before a blow."
    tiles = 2.0
    opened = {2: 0.40, 3: 0.10}

    def frames(self):
        base = Pose(hips=(0, 0, 50), lean=0.16, hands=((16, 42, 34), (13, -39, 30)), elbows=((-0.5, 0.8, 0.2), (-0.5, -0.8, 0.2)), claws=((0.35, 0.0, -1), None), spread=0.35, nod=0.25, tilt=0.10,
                    heat=0.6, feet=((5, 0, 0, 0), (-5, 0, 0, 0)))
        idle = (base, replace(base, hips=(0, 0, 48.5), nod=0.32), replace(base, tilt=-0.35, look=-0.3, heat=0.75), replace(base, tilt=-0.35, look=-0.3, hips=(0, 0, 48.5), heat=0.7))
        walk = []
        for step in range(6):
            swing = np.cos(2 * np.pi * step / 6)
            walk.append(replace(base, hips=(1, -4.0 * swing, 49 + 1.8 * np.cos(4 * np.pi * step / 6 + 0.6)), lean=0.24, tip=-0.10 * swing, turn=0.14 * swing, feet=stepping(step, 6, 19, 8),
                                hands=((14 - 9 * swing, 43, 33), (16 + 8 * swing, -39, 31)), tilt=0.10 + 0.08 * swing))
        lifts = replace(base, hips=(-3, 0, 47), lean=-0.05, turn=0.25, hands=((-4, 40, 104), (22, -34, 66)), elbows=((-0.3, 1, 0.2), (0, -1, -0.3)), claws=((-0.5, 0.0, 0.9), (0.6, 0.2, 0.6)), nod=-0.05, heat=0.95,
                        spread=0.8, feet=((-10, 2, 0, 0), (11, 2, 0, 0)))
        lifted = replace(lifts, hips=(-6, 0, 45), lean=-0.20, turn=0.35, hands=((-13, 27, 122), (26, -34, 78)), claws=((-0.75, -0.2, 0.55), (0.6, 0.2, 0.6)), nod=-0.15, heat=1.25)
        strike = replace(base, hips=(9, 0, 44), lean=0.55, turn=-0.25, hands=((50, 20, 48), (6, -44, 50)), elbows=((0, 1, 0.3), (-0.6, -0.8, 0.2)), claws=((0.65, -0.1, -0.8), None), nod=-0.10, heat=1.2, spread=0.8,
                         feet=((18, 2, 0, 0), (-16, 2, 0, 0.3)))
        slams = replace(strike, hips=(10, 0, 39), lean=0.80, turn=-0.35, hands=((47, 12, 27), (2, -46, 44)), claws=((0.45, -0.1, -0.9), None), nod=-0.3, heat=1.0)
        rush = []
        for step in range(4):
            swing = np.cos(2 * np.pi * step / 4 + 0.5)
            rush.append(replace(base, hips=(6, -2 * swing, 45 + 2.5 * abs(swing)), lean=0.88, turn=-0.32 + 0.08 * swing, feet=stepping(step, 4, 25, 13), hands=((8 - 8 * swing, 46, 44), (34, -26 + 3 * swing, 58)),
                                elbows=((-0.8, 0.6, 0.4), (0.2, -1, 0)), claws=((-0.5, 0.1, -0.8), (0.9, 0.5, 0)), nod=-0.15, tilt=0.0, heat=1.15, spread=0.8))
        leap = replace(strike, hips=(6, 0, 54), hands=((10, 36, 120), (30, -30, 80)), claws=((-0.3, 0, 0.9), None), lean=0.35, turn=0.1, feet=((12, 0, 24, 0.4), (-22, 0, 16, 0.8)))
        hit = replace(base, hips=(-3, 0, 48), lean=-0.10, turn=0.22, hands=((12, 47, 42), (16, -44, 48)), nod=-0.25, tilt=0.30, heat=0.9)
        reel = replace(base, hips=(-6, -4, 40), lean=-0.24, turn=-0.25, tip=-0.20, hands=((6, 50, 38), (4, -46, 56)), nod=-0.3, tilt=-0.5, heat=0.35, spread=0.8, feet=((15, 3, 0, -0.2), (-12, 4, 0, 0)))
        reeled = replace(reel, hips=(-2, 4, 39), lean=0.32, turn=0.2, tip=0.18, hands=((24, 42, 30), (20, -40, 40)), nod=0.45, tilt=0.5)
        burst = replace(base, hips=(-4, 0, 38), lean=-0.30, hands=((2, 52, 74), (4, -50, 86)), claws=((0, 0.7, 0.7), (0, -0.6, 0.8)), nod=-0.6, tilt=0.3, heat=1.5, spread=0.9, feet=((9, 3, 0, 0), (-9, 4, 0, 0)))
        kneels = replace(base, hips=(-6, 0, 24), lean=0.62, hands=((22, 34, 24), (26, -32, 8)), claws=((0.85, 0.35, -0.45), (1, -0.2, -0.1)), nod=0.5, tilt=0.4, heat=0.5, feet=((-20, 3, 0, 1.2), (-22, 3, 0, 1.2)))
        falls = replace(base, lies=True, lean=0.0, hands=((4, 46, 62), (4, -44, 44)), elbows=((0.3, 1, 0), (0.3, -1, 0)), claws=((0, 0.4, -0.9), None), nod=0.0, tilt=0.30, heat=0.4, feet=((3, 4, 2, -0.3), (8, 6, 4, -0.3)))
        dead = replace(falls, hands=((-4, 48, 54), (-4, -46, 46)), tilt=0.5, heat=0.0, snow=0.18, feet=((0, 5, 0, -0.3), (0, 7, 0, -0.3)))
        return {
            "idle": Frames(idle, 0.34, True), "walk": Frames(tuple(walk), 0.0, True), "wind": Frames((lifts, lifted), 0.16), "attack": Frames((strike, slams), 0.12), "rush": Frames(tuple(rush), 0.07, True),
            "leap": Frames((leap,), 0.0), "hit": Frames((hit,), 0.09), "reel": Frames((reel, reeled), 0.30, True), "die": Frames((burst, kneels, falls), 0.24), "dead": Frames((dead,), 0.0),
        }

    @property
    def lying(self):
        return Lying(axes=((0, 0, 1), (0.05, 1, 0), (-1, 0.05, 0)), origin=(52, 0, 20))

    HOLE = 26.0

    def paint(self, look, pose):
        self.legs(look, pose)
        bone = self.chest(look, pose)
        self.pipes(look, bone, pose)
        self.arms(look, bone, pose)
        x, y, _ = on_screen(look.view, bone.at([24.0, 0, self.HOLE]))
        if (look.lying or look.view < 3) and pose.heat > 0.2:
            lit_by_fire(look.figure, x, y, 18 + 20 * pose.heat, 0.50 + 0.32 * pose.heat)
        self.head(look, bone, pose)

    def legs(self, look, pose):
        hips = Bone(pose.hips, pose.turn * 0.4)
        for index, side in SIDES:
            forward, aside, lift, pitch = pose.feet[index]
            ankle = np.array([forward, side * (14.0 + aside), 9.0 + lift])
            hip = hips.at([0, side * 11.0, 0])
            knee, ankle = bend(hip, ankle, [1, side * 0.35, 0.1], 23.0, 21.0)

            def trouser(seen, share, index=index):
                return frosted(seen, bloodied(seen, cloth(seen, 401 + index, "dark", middle=0.40), 0.1 - share, 403), 0.10 + pose.snow, 405 + index)

            limb(look, [hip, knee, ankle], [13.0, 12.5, 10.5, 10.0, 8.6, 8.0], LEG + index, trouser)
            foot = Bone(ankle, pose.turn * 0.4 + side * 0.12, pitch)

            def shoe(seen, around, up, index=index):
                colours = iron(seen, 407 + index, 0.26, 0.42)
                colours[seams(seen, (up > -0.35).astype(int))] = INK
                colours[seams(seen, (np.cos(around) > 0.45).astype(int)) & (up > -0.35)] = INK
                return frosted(seen, colours, 0.10 + pose.snow, 409 + index)

            lump(look, foot, np.array([4.5, 0, -2.0]), np.array([14.5, 9.4, 8.0]), BOOT + index, shoe, nearer=0.6, square=0.72)

    def chest(self, look, pose):
        bone = Bone(pose.hips, pose.turn, pose.lean, pose.tip)

        def hide(seen, angle, up):
            """Bare back under the straps of a leather apron, a shirt frozen to it."""
            aside = np.abs(angle)
            colours = cloth(seen, 411, "wrap", fold=0.25 * np.cos(angle * 6), middle=0.30)
            colours = bloodied(seen, colours, 0.10 * np.cos(angle * 3) - 0.10 + (up - 30) / 60, 412)
            front = aside < 1.25 + 0.012 * (20 - up)
            colours[front] = leather(seen, 413, 0.50)[front]
            behind = np.pi - aside
            strap = (np.abs(behind - 0.12 - up * 0.020) < 0.11) | ((np.abs(up - 8) < 2.4) & ~front)
            colours[strap] = leather(seen, 414, 0.66)[strap]
            colours[seams(seen, front.astype(int) + 2 * strap)] = INK
            colours = bloodied(seen, colours, 0.75 - (angle / 0.8) ** 2 - ((up - 6) / 13.0) ** 2, 415)
            colours = frosted(seen, colours, 0.32 + pose.snow, 416)
            return self.door(seen, colours, angle, up, pose.heat)

        trunk(look, bone, [-4, 6, 18, 32, 42, 49], [21.0, 24.0, 27.0, 28.5, 24.0, 12.0], [16.0, 20.0, 23.5, 23.0, 18.0, 9.0], CHEST, hide)

        def apron(seen, angle, up):
            seen.mask &= np.abs(angle) < 1.45
            return frosted(seen, bloodied(seen, leather(seen, 417, 0.42), 0.30 - (angle / 0.9) ** 2 + (up + 10) / 40, 418), 0.06 + pose.snow, 419)

        trunk(look, Bone(pose.hips, pose.turn * 0.7, pose.lean * 0.3), [-27, -10, 4], [24.0, 23.5, 22.0], [21.0, 20.5, 17.5], SKIRT, apron, nearer=3.0, torn=9.0, seed=7)
        return bone

    def door(self, seen, colours, angle, up, heat):
        """The door of a firebox: a ring with rivets, and three bars before the fire."""
        far = np.sqrt((angle * 24 / 13.0) ** 2 + ((up - self.HOLE) / 13.5) ** 2)
        ring = seen.mask & (far < 1.0)
        colours[seen.mask & (far >= 1.0) & (far < 1.14)] = RAMP["gore"][1]
        colours[ring] = iron(seen, 421, 0.30, 0.60)[ring]
        turn = np.arctan2(up - self.HOLE, angle * 24)
        rivet = ring & (np.abs(far - 0.86) < 0.07) & (np.abs(np.sin(turn * 4)) < 0.26)
        colours[rivet] = RAMP["iron"][4]
        inside = seen.mask & (far < 0.70)
        colours[seen.mask & (far >= 0.70) & (far < 0.78)] = BLACK
        colours[inside] = ember_glow(seen, 0.12 + heat * 0.95 - far * 0.85, 423)[inside] if heat > 0.05 else BLACK
        bars = inside & (((up - self.HOLE + 1.2) % 6.0) < 2.2)
        colours[bars] = RAMP["iron"][1]
        colours[bars & (((up - self.HOLE + 1.2) % 6.0) > 1.3)] = RAMP["burnt"][3] if heat > 0.2 else RAMP["iron"][2]
        colours[seams(seen, ring.astype(int))] = BLACK
        return colours

    def pipes(self, look, bone, pose):
        for index, line in enumerate(([(-14, -11, 34), (-24, -13, 40), (-27, -14, 66)], [(-14, 9, 34), (-23, 10, 40), (-25, 11, 57)])):
            limb(look, [bone.at(place) for place in line], [4.2, 4.0, 4.0, 4.8], PIPE + index, lambda seen, share: self.sooty(seen, share, pose), detail=(150, 110))

    def sooty(self, seen, share, pose):
        colours = iron(seen, 425, 0.40, 0.46)
        colours[seen.mask & (np.abs(share - 0.78) < 0.03)] = INK
        if pose.heat > 0.9:
            hot = seen.mask & (share > 0.95)
            colours[hot] = ember_glow(seen, 0 * share + 0.45, 426)[hot]
        return frosted(seen, colours, 0.12 + pose.snow, 427)

    def arms(self, look, bone, pose):
        for index, side in SIDES:
            shoulder = bone.at([0, side * 25.0, 42])
            elbow, wrist = bend(shoulder, pose.hands[index], pose.elbows[index], 31.0, 30.0)

            def upper(seen, share, index=index):
                colours = skin(seen, 431 + index, 0.44)
                colours = bloodied(seen, colours, (share - 0.55) * 1.6, 433 + index)
                return frosted(seen, colours, 0.26 + pose.snow, 435 + index)

            def lower(seen, share, index=index):
                return frosted(seen, bloodied(seen, skin(seen, 437, 0.44), 0.55 - 0.5 * share, 439 + index, 0.04), 0.06 + pose.snow, 441)

            limb(look, [shoulder, elbow], [12.0, 12.0, 10.5, 9.4], ARM + index, upper)
            limb(look, [elbow, wrist], [9.0, 10.0, 8.6, 7.4], FOREARM + index, lower, nearer=0.4)
            top = Bone(shoulder, pose.turn, pose.lean)
            if side > 0:
                self.hammer(look, wrist, unit(pose.claws[index]), pose)

                def dome(seen, around, up):
                    colours = iron(seen, 443, 0.45, 0.48)
                    colours[seams(seen, np.floor(up * 2.2).astype(int))] = INK
                    return frosted(seen, colours, 0.40 + pose.snow, 444)

                lump(look, top, np.array([0, 2.0, 2.0]), np.array([15.5, 15.0, 13.0]), SHOULDER, dome, nearer=1.0, square=0.85)
            else:
                lump(look, Bone(wrist, 0), np.array([1.0, 0, -2.0]), np.array([8.5, 7.6, 8.0]), HAND + 1, lambda seen, around, up: bloodied(seen, skin(seen, 445, 0.44), 0 * up + 0.35, 446), nearer=0.8)
                way = pose.claws[index] if pose.claws[index] is not None else wrist - elbow
                claws(look, wrist + unit(way) * 5, way, pose.spread, HAND + 2, length=14.0, thick=2.5)

    def hammer(self, look, wrist, way, pose):
        """His forearm goes over into the shaft. The block is what the works used to be known for."""
        limb(look, [wrist - way * 4, wrist + way * 13], [6.4, 4.6, 4.6], EXTRA + 1, lambda seen, share: bloodied(seen, iron(seen, 451, 0.25, 0.56), 0.4 - share * 1.6, 452), nearer=1.0)
        side = unit(np.cross(way, [0.0, 0.2, 1.0] if abs(way[2]) < 0.9 else [0.2, 1.0, 0.0]))
        block = Bone(wrist + way * 19)
        block.axes = np.stack([side, np.cross(way, side), way])

        def face(seen, around, up):
            colours = iron(seen, 453, 0.32, 0.50)
            colours[seams(seen, (np.abs(up) > 0.72).astype(int))] = INK
            colours = bloodied(seen, colours, (up - 0.35) * 1.7, 455, 0.04)
            return frosted(seen, colours, 0.20 + pose.snow, 456)

        lump(look, block, np.zeros(3), np.array([17.5, 13.0, 12.5]), EXTRA + 2, face, nearer=1.4, square=0.42)

    def head(self, look, bone, pose):
        top = bone.at([14.0, 0, 55.0])
        head = Bone(top, pose.turn + pose.look, pose.nod, pose.tilt)

        def sack(seen, around, up):
            aside = np.abs(around)
            folds = 0.45 * np.cos(around * 5 + 2 * up) * (up < -0.25)
            value = 0.42 + 0.72 * (seen.light - 0.52) + 0.3 * folds + 0.05 * ((np.floor(seen.u / 1.5) + np.floor(seen.v / 1.5)) % 2)
            colours = tones("wrap", np.clip(value, 0.02, 0.95))
            colours[(np.abs(aside - 1.75) < 0.05)] = INK
            # He breathes through it, and has bled through it.
            stain = 0.85 - ((aside) / 0.62) ** 2 - ((up + 0.28) / 0.42) ** 2
            colours = bloodied(seen, colours, stain, 461)
            colours[(stain + 0.15 * noise(around * 8, up * 6, 462) > 0.62)] = BLACK
            for a, u in ((-0.45, 0.22), (0.50, 0.30)):
                colours = bloodied(seen, colours, 0.5 - ((around - a) / 0.14) ** 2 - np.clip(u - up, 0, 9) * 1.3 - np.clip(up - u, 0, 9) * 9, 463)
            return frosted(seen, colours, 0.26 + pose.snow, 464)

        lump(look, head, np.array([0, 0, 1.0]), np.array([12.4, 11.6, 14.5]), HEAD, sack, nearer=2.0, square=0.9)
        # The nails that hold it, two of them where his eyes are.
        for aside, up in ((-0.45, 0.24), (0.50, 0.32), (-1.2, 0.55), (1.3, 0.50), (0.0, 0.80), (2.4, 0.4), (-2.4, 0.5)):
            way = np.array([np.cos(aside) * np.sqrt(1 - up * up), np.sin(aside) * np.sqrt(1 - up * up), up])
            start = way * [12.0, 11.2, 14.0] + [0, 0, 1.0]
            limb(look, [head.at(start), head.at(start + way * 3.6)], [1.5, 1.9], HAND + 6, lambda seen, share: iron(seen, 465, 0.15, 0.40 + 0.4 * (share > 0.5)), nearer=2.6, ends=(0.2, 0.3), detail=(50, 50))
        limb(look, [bone.at([10 * np.cos(a) + 5, 11 * np.sin(a), 47]) for a in np.linspace(-np.pi, np.pi, 13)], [1.7, 1.7], EXTRA + 3,
             lambda seen, share: tones("canvas", np.clip(0.5 + 0.7 * (seen.light - 0.5) + 0.2 * np.sin(seen.u * 1.5), 0.05, 0.95)), nearer=3.0, detail=(260, 50))


# ---- the face at the window --------------------------------------------------------------------------

class Face(Creature):
    """Somebody outside a window of a train that is moving, pressed flat against the glass. The skin has
    frozen to it, so the mouth has been pulled across half the face, and the eyes are not level."""

    name = "face"
    about = "Looks in through a window, so it is seen from one side only. Its feet are the middle of the window's lower edge. It has no body."
    directions = (1,)
    tiles = 0.0
    opened = {}

    def frames(self):
        base = Pose(jaw=0.25, tilt=0.10, hands=((0, 28, 17), (0, -27, 21)), heat=0.0)
        gapes = [replace(base, jaw=jaw, tilt=0.10 + 0.10 * number, hips=(0, 0, 46 + number % 2)) for number, jaw in enumerate((0.25, 0.5, 0.85, 0.5))]
        knock = replace(base, jaw=1.1, tilt=-0.15, hands=((-7, 28, 30), (0, -27, 21)))
        return {
            "idle": Frames(tuple(gapes), 0.45, True), "knock": Frames((knock, replace(knock, hands=((1, 27, 20), (0, -27, 21)), jaw=0.7)), 0.12),
            "hit": Frames((replace(base, jaw=1.4, tilt=0.5, hands=((-6, 33, 28), (-6, -33, 32))),), 0.12),
        }

    def paint(self, look, pose):
        head = Bone([0, 0, 24], 0.0, 0.0, pose.tilt)
        gape = 0.24 + 0.34 * pose.jaw

        def flat(seen, around, up):
            across = np.sin(around)
            # Hollow cheeks and a narrow chin.
            seen.mask &= np.abs(across) < 1.02 - 0.55 * np.clip(-up - 0.10, 0, 1) ** 1.3
            colours = skin(seen, 501, 0.56)
            # What touches the glass is white, and frost grows out from there.
            pressed = 1 - (across / 0.70) ** 2 - ((up - 0.12) / 0.62) ** 2 + 0.22 * noise(across * 9, up * 9, 503)
            colours[pressed > 0.35] = tones("dead", np.clip(0.74 + 0.25 * (seen.light - 0.5), 0, 0.99))[pressed > 0.35]
            strand = 0.30 * noise(across * 8, 0 * up, 505)
            hair = (up > 0.74 + 0.5 * strand) | ((np.abs(across) > 0.88 + 0.2 * strand) & (up > -0.10))
            colours[hair] = cloth(seen, 507, "dark", middle=0.34)[hair]
            colours = frosted(seen, colours, 0.10, 509)
            for a, u, wide in ((-0.40, 0.34, 1.0), (0.44, 0.16, 1.25)):
                eye = ((across - a) / (0.27 * wide)) ** 2 + ((up - u) / (0.20 * wide)) ** 2
                colours[eye < 1.5] = RAMP["dead"][1]
                colours[eye < 1.0] = BLACK
                colours[eye < 0.22] = RAMP["frost"][3]
            skew = up + 0.34 - 0.42 * across
            mouth = (across + 0.10) ** 2 / 0.62**2 + (skew / gape) ** 2
            colours[mouth < 1.35] = RAMP["gore"][2]
            colours[mouth < 1] = BLACK
            teeth = (mouth < 1) & (mouth > 0.34) & (np.abs(skew) > 0.36 * gape) & ((across * 4.6) % 1 < 0.62)
            colours[teeth] = RAMP["dead"][5]
            return colours

        lump(look, head, np.zeros(3), np.array([7.5, 16.0, 20.0]), HEAD, flat, square=0.92)
        for index, side in SIDES:
            forward, aside, up = pose.hands[index]
            palm = np.array([3.0 + forward, aside, up])
            pale = lambda seen, share=0, more=0: frosted(seen, bloodied(seen, skin(seen, 521, 0.66), 0 * seen.u - 0.12, 523), 0.18, 525)
            for finger in range(4):
                spread = (finger - 1.5) * 0.30 + side * 0.12
                long = (15.0, 18.5, 17.0, 13.0)[finger if side > 0 else 3 - finger]
                root = palm + [0, (finger - 1.5) * 2.7, 4.5]
                limb(look, [root, root + [0.6, np.sin(spread) * long * 0.55, np.cos(spread) * long * 0.55], root + [0, np.sin(spread) * long * 1.1, np.cos(spread) * long]], [1.8, 1.5, 1.7], HAND + index, pale, nearer=1.0, detail=(80, 50))
            limb(look, [palm + [0, -side * 4, 0], palm + [0, -side * 9.5, 7.5]], [2.0, 1.7], HAND + index, pale, nearer=1.0, detail=(60, 50))
            lump(look, Bone(palm), np.zeros(3), np.array([2.6, 5.8, 6.6]), HAND + index, lambda seen, around, up: pale(seen), nearer=0.8)
            limb(look, [palm + [-1, 0, -4], palm + [-6, side * 1.5, -15]], [3.4, 3.0], ARM + index, lambda seen, share: bloodied(seen, skin(seen, 527, 0.44), share - 0.35, 529))


class Remains(Creature):
    """What flies off when one of them bursts: a hand at a splintered bone, a shoulder in its rusted plate,
    and half a head."""

    name = "remains"
    about = "Three pieces that fly off when one of them bursts. Every frame of idle is a piece of its own, not a movement."
    directions = (1,)
    tiles = 0.0
    opened = {}

    def frames(self):
        return {"idle": Frames(tuple(Pose(jaw=float(piece)) for piece in range(3)), 0.0)}

    def paint(self, look, pose):
        (self.hand, self.shoulder, self.skull)[int(pose.jaw)](look)

    def hand(self, look):
        meat = lambda seen, share: bloodied(seen, frosted(seen, skin(seen, 601, 0.46), 0.20, 603), 0.55 - 1.7 * share, 605)
        limb(look, [[-13, -4, 5], [-4, -1, 6]], [1.5, 2.0], EXTRA, lambda seen, share: tones("dead", np.clip(0.62 + 0.6 * (seen.light - 0.5) + 0.2 * share, 0, 0.99)), nearer=1.0)
        limb(look, [[-6, -1.5, 6], [2, 0, 6.5], [9, 2, 4.5]], [4.6, 4.2, 3.0], ARM, meat)
        claws(look, np.array([9.0, 2.0, 4.5]), [0.9, 0.35, 0.1], 0.9, HAND, length=11.0)

    def shoulder(self, look):
        bone = Bone([0, 0, 6], 0.5, 0.3, 0.2)
        lump(look, bone, np.array([-3.0, 0, -1.0]), np.array([8.5, 8.0, 5.0]), CHEST, lambda seen, around, up: bloodied(seen, skin(seen, 611, 0.40), 0.5 - up, 613))

        def plate(seen, around, up):
            seen.mask &= up > -0.15 + 0.12 * np.sin(around * 5)
            colours = iron(seen, 615, 0.36)
            colours[(np.abs(up - 0.12) < 0.07) & (np.sin(around * 7) > 0.55)] = RAMP["iron"][4]
            return frosted(seen, bloodied(seen, colours, -0.15 - up, 617), 0.22, 619)

        lump(look, bone, np.array([1.0, 0, 0.0]), np.array([10.5, 10.0, 5.2]), SHOULDER, plate, nearer=0.8)
        for aside, long in ((-4.0, 9.0), (0.5, 12.0), (4.5, 8.0)):
            root = bone.at([-8.0, aside, -1.0])
            limb(look, [root, root + [-long * 0.6, aside * 0.2, 2.0], root + [-long, aside * 0.4, -2.5]], [1.7, 1.5, 0.9], EXTRA, lambda seen, share: tones("dead", np.clip(0.60 + 0.6 * (seen.light - 0.5) - 0.2 * share, 0, 0.99)), detail=(60, 40))

    def skull(self, look):
        head = Bone([0, 0, 8], 0.10, -0.30, 0.42)

        def face(seen, around, up):
            aside = np.abs(around)
            colours = skin(seen, 621, 0.50)
            broken = up > 0.60 + 0.22 * np.sin(around * 4) + 0.15 * noise(around * 5, 0 * up, 623)
            colours = frosted(seen, bloodied(seen, colours, up - 0.30, 625), 0.10, 627)
            colours[broken] = tones("gore", np.clip(0.18 + 0.5 * (seen.light - 0.4), 0, 0.9))[broken]
            colours[seams(seen, broken.astype(int))] = RAMP["dead"][4]
            colours[((aside - 0.55) / 0.34) ** 2 + ((up - 0.12) / 0.24) ** 2 < 1] = BLACK
            colours[(aside < 0.62) & (up < -0.36)] = BLACK
            colours[(aside < 0.60) & (up < -0.36) & (up > -0.58) & ((around * 6.5) % 1 < 0.62)] = RAMP["dead"][5]
            return colours

        lump(look, head, np.zeros(3), np.array([9.0, 7.8, 9.6]), HEAD, face)


class Passenger(Creature):
    """Somebody who is still alive, in a cage that is too low to stand in, wrapped in a blanket that has
    frozen. One hand holds a bar, the other reaches out."""

    name = "passenger"
    about = "A prisoner on the train behind, with the cage around them. Harmless and alive. The feet are the middle of the cage."
    directions = (1,)
    tiles = 0.0
    opened = {}
    HALF, HIGH = 17.0, 62.0

    def frames(self):
        base = Pose(hips=(-2, 0, 5), lean=0.26, nod=-0.05, tilt=0.10, look=-0.05, hands=((17, 6, 30), (30, -6, 26)), spread=0.6)
        return {"idle": Frames((base, replace(base, hips=(-2, 0, 4), nod=0.03, hands=((17, 6, 30), (29, -6, 25))),
                                replace(base, nod=-0.20, tilt=-0.08, look=0.10, hands=((17, 6, 30), (33, -7, 30)), spread=1.0), replace(base, nod=0.34, tilt=0.16, hands=((17, 6, 30), (28, -6, 20)), spread=0.2)), 0.7, True)}

    def paint(self, look, pose):
        self.body(look, pose)
        self.cage(look)

    def body(self, look, pose):
        bone = Bone(pose.hips, pose.turn, pose.lean)
        for index, side in SIDES:
            knee, toe = np.array([8.0, side * 6.5, 17.0]), np.array([10.0, side * 6.0, 5.0])
            limb(look, [bone.at([0, side * 5, 2]), knee, toe], [6.4, 6.0, 4.6], LEG + index, lambda seen, share: frosted(seen, cloth(seen, 641, "navy", middle=0.50), 0.14, 643))
            lump(look, Bone(toe), np.array([2.5, 0, -1.2]), np.array([7.0, 4.4, 3.8]), BOOT + index, lambda seen, around, up: tones("rags", np.clip(0.4 + 0.8 * (seen.light - 0.5), 0, 0.99)), square=0.8)

        def blanket(seen, angle, up):
            colours = cloth(seen, 645, "wrap", fold=0.35 * np.cos(angle * 7), middle=0.72)
            stripe = np.abs(up - 9) < 1.6
            colours[stripe] = cloth(seen, 647, "wine", middle=0.60)[stripe]
            opening = np.abs(angle) < 0.34 - 0.006 * up
            colours[opening] = cloth(seen, 649, "teal", middle=0.42)[opening]
            colours[seams(seen, opening.astype(int))] = INK
            return frosted(seen, colours, 0.26, 651)

        trunk(look, bone, [-4, 6, 18, 27, 33], [16.0, 15.0, 13.5, 11.0, 6.0], [13.0, 12.0, 10.5, 9.0, 5.5], CHEST, blanket, torn=5.0, seed=4)
        top = bone.at([3.0, 0, 41.0])
        head = Bone(top, pose.turn + pose.look, pose.nod, pose.tilt)

        def face(seen, around, up):
            aside = np.abs(around)
            colours = tones("skin", np.clip(0.70 + 0.95 * (seen.light - 0.52), 0.02, 0.97))
            hair = (up > 0.52 + 0.25 * noise(around * 5, 0 * up, 653)) | (aside > 1.35)
            colours[hair] = cloth(seen, 655, "dark", middle=0.50)[hair]
            beard = (up < -0.34) & (aside < 1.4) & ~hair
            colours[beard] = cloth(seen, 657, "grey", middle=0.62)[beard]
            eye = ((aside - 0.42) / 0.20) ** 2 + ((up - 0.10) / 0.12) ** 2
            colours[eye < 1.9] = RAMP["skin"][0]
            colours[eye < 0.9] = RAMP["frost"][3]
            colours[((aside - 0.42) / 0.09) ** 2 + ((up - 0.10) / 0.12) ** 2 < 1] = BLACK
            colours[(aside < 0.24) & (np.abs(up + 0.46) < 0.09)] = BLACK
            return colours

        lump(look, head, np.zeros(3), np.array([9.0, 8.8, 10.0]), HEAD, face, nearer=1.0)

        def hood(seen, around, up):
            seen.mask &= (np.abs(around) > 1.02 - 0.45 * np.clip(-up, 0, 1)) | (up > 0.66)
            return frosted(seen, cloth(seen, 659, "wrap", fold=0.3 * np.cos(around * 5), middle=0.68), 0.30, 661)

        lump(look, head, np.array([-1.6, 0, 0.4]), np.array([11.4, 11.2, 12.2]), JAW, hood, nearer=0.6)
        for index, side in SIDES:
            hand = np.array(pose.hands[index], float)
            shoulder = bone.at([3.0, side * 10.5, 26])
            elbow = bend(shoulder, hand, [-0.5, 0.0, -1.0], 15.0, 16.0)[0]
            limb(look, [shoulder, elbow, hand], [5.2, 4.8, 4.2, 3.4], ARM + index, lambda seen, share: frosted(seen, cloth(seen, 663, "teal", middle=0.52), 0.16, 665), nearer=1.0)
            warm = lambda seen, share=0: tones("skin", np.clip(0.55 + 0.9 * (seen.light - 0.52), 0.02, 0.97))
            lump(look, Bone(hand), np.array([1.0, 0, 0]), np.array([3.6, 3.4, 3.6]), HAND + index, lambda seen, around, up: warm(seen), nearer=1.6)
            for finger in range(4):
                spread = (finger - 1.5) * 0.36 * pose.spread
                if index == RIGHT:
                    root = hand + [1.5, 0, (finger - 1.5) * 1.9]
                    line = [root, root + [3.2, -1.2, 0], root + [1.2, -3.2, 0]]
                else:
                    way = np.array([0.95, np.sin(spread) * 1.4, 0.25 - 0.10 * abs(finger - 1.5)])
                    line = [hand + [2.0, spread * 4, 0.5], hand + [2.0, spread * 4, 0.5] + way * 4.5, hand + [2.0, spread * 4, -0.6] + way * 8.5]
                limb(look, line, [1.25, 1.2, 1.0], HAND + index, warm, nearer=2.4, detail=(40, 30))

    def cage(self, look):
        half, high = self.HALF, self.HIGH
        rusty = lambda seed: lambda seen, share: frosted(seen, iron(seen, seed, 0.42, 0.50), 0.16, seed + 1)

        def slab(seen, around, up):
            return frosted(seen, iron(seen, 671, 0.44, 0.46), 0.20, 673)

        lump(look, Bone([0, 0, 2.0]), np.zeros(3), np.array([half + 2.5, half + 2.5, 2.6]), SKIRT, slab, square=0.16)
        corners = [(-1, -1), (-1, 1), (1, 1), (1, -1)]
        for number, (a, b) in enumerate(zip(corners, corners[1:] + corners[:1])):
            a, b = np.array(a) * half, np.array(b) * half
            # Fewer bars in front, so that one sees who is in there.
            count = 3 if number in (1, 2) else 4
            for step in range(count):
                x, y = a + (b - a) * step / count
                wide = 1.7 if step == 0 else 0.8
                limb(look, [[x, y, 3], [x, y, high]], [wide, wide], PIPE + 10 + number * 4 + step, rusty(675 + number), detail=(170, 30))
            limb(look, [[*a, high], [*b, high]], [2.2, 2.2], ICE + 40 + number, rusty(683 + number), detail=(120, 30))
        for step in (-0.5, 0.0, 0.5):
            limb(look, [[-half, step * half * 1.2, high], [half, step * half * 1.2, high]], [1.1, 1.1], ICE + 60 + int(step * 4), rusty(691), detail=(120, 30))
        lump(look, Bone([half + 1.8, 9.5, 33.0]), np.zeros(3), np.array([2.4, 4.0, 4.6]), EXTRA, lambda seen, around, up: iron(seen, 695, 0.12, 0.66), nearer=2.0, square=0.7)
        edge = [[half, y, high - 1.5] for y in (-14.0, -9.5, -4.5, 9.0, 13.5)] + [[x, half, high - 1.5] for x in (-11.0, -3.0, 4.5, 10.0)]
        icicles(look, edge, [7, 10, 5, 8, 6, 8, 12, 5, 7], ICE)


# ---- those that look like people ----------------------------------------------------------------------

FLESH_TONES = np.unique(PALETTE[np.concatenate([RAMP[name] for name in ("skin", "bald", "pale", "pink")])], axis=0)


class Guise:
    """Somebody who can be taken for one of the people. It is made from their finished sheets."""

    name: str
    about: str

    def turn(self, sheet, size, legs, dead):
        """The whole sheet. Its first columns are legs, which have no face, and in one of them he lies."""
        out = sheet.copy()
        for row in range(sheet.shape[0] // size):
            for column in range(sheet.shape[1] // size):
                cell = out[row * size : (row + 1) * size, column * size : (column + 1) * size]
                if cell[..., 3].any():
                    self.dress(cell)
                    if column >= legs:
                        self.unmask(cell, row, lies=column == dead)
        return out

    def dress(self, cell):
        raise NotImplementedError

    def unmask(self, cell, row, lies):
        raise NotImplementedError


def tinted(cell, weights, share, bright=1.0):
    """Between its own colours and one hue, by how light each is."""
    rgb = cell[..., :3].astype(float)
    luma = rgb @ [0.30, 0.55, 0.15]
    mixed = rgb * (1 - share) + luma[..., None] * np.array(weights) * share
    cell[..., :3] = np.where(cell[..., 3:] > 0, np.clip(mixed * bright + 0.5, 0, 255), 0).astype(np.uint8)


def grown(mask, times):
    for _ in range(times):
        mask = mask | np.roll(mask, 1, 0) | np.roll(mask, -1, 0) | np.roll(mask, 1, 1) | np.roll(mask, -1, 1)
    return mask


def bare_skin(cell):
    """Where skin shows in the upper part of a cell, with the eyes, the nose and the mouth in it."""
    shows = (cell[..., None, :3] == FLESH_TONES).all(-1).any(-1) & (cell[..., 3] > 0)
    shows[int(len(cell) * 0.56) :] = False
    # A cloth wound over the face counts as part of it, a patch on a sleeve does not.
    cover = (cell[..., None, :3] == PALETTE[RAMP["wrap"]]).all(-1).any(-1) & grown(shows, 5)
    if cover.sum() > 4:
        shows |= cover
    # Lone pixels of the same colour are cloth or leather.
    shows &= grown(shows & np.roll(shows, 1, 1), 1)
    solid = cell[..., 3] > 0
    # Eyes and nose lie between skin on both sides, even where a hat is right above them.
    between = np.maximum.accumulate(shows, 1) & np.maximum.accumulate(shows[:, ::-1], 1)[:, ::-1]
    return shows, (shows | between) & solid


def window(cell):
    """The glass of a helmet through which somebody looks, and how far each pixel is from its middle."""
    solid = cell[..., 3] > 0
    glass = (cell[..., None, :3] == PALETTE[RAMP["rim"]]).all(-1).any(-1) & ~grown(~solid, 2)
    glass[int(len(cell) * 0.5) :] = False
    # A lone one is only a light on the metal.
    thick = glass & np.roll(glass, 1, 1) & np.roll(glass, 1, 0)
    if thick.sum() < 5:
        return thick & False, 0.0
    # The one he looks through is the one farthest to the front, and the biggest of those above each other.
    front = np.nonzero(thick)[1].max()
    pane = thick & (np.arange(len(cell)) == front)
    pane[: np.nonzero(pane)[0].max() - 1] = False
    for _ in range(12):
        pane = grown(pane, 1) & glass
    rows, columns = np.nonzero(pane)
    y, x = np.mgrid[0 : len(cell), 0 : len(cell)]
    return pane, np.hypot(x - columns.mean(), y - rows.mean()) / max(np.ptp(columns), np.ptp(rows), 1)


class Double(Guise):
    """Whoever is playing, seen in a bad mirror. The skin goes on where the face should be."""

    name = "double"
    about = ("Looks like the player and moves only while nobody looks. The same person in colder colours, and there is no face. Lay it out like the sheets in figures.json; "
             "the tint that the code gives it is not needed any more.")

    def dress(self, cell):
        self.shows, self.all = bare_skin(cell)
        self.pane, self.far = window(cell)
        tinted(cell, (0.80, 0.98, 1.22), 0.42, 0.97)

    def unmask(self, cell, row, lies):
        skin_there = self.all
        if skin_there.sum() < 6:
            cell[self.pane, :3] = PALETTE[tones("dead", np.clip(0.75 - 0.6 * self.far + 0 * cell[..., 0], 0.18, 0.80))][self.pane]
            return
        rows, columns = np.nonzero(skin_there)
        top, bottom, left, right = rows.min(), rows.max(), columns.min(), columns.max()
        y, x = np.mgrid[0 : len(cell), 0 : len(cell)]
        light = 0.80 - 0.42 * (y - top) / max(1, bottom - top) - 0.30 * (x - left) / max(1, right - left)
        colours = PALETTE[tones("dead", np.clip(light, 0.18, 0.80))]
        cell[skin_there, :3] = colours[skin_there]
        if row < 3 or lies:
            # Only a seam where a mouth would close.
            seam = skin_there & (np.abs(y - (top + 0.74 * (bottom - top)) - 0.0) < 0.5) & (np.abs(x - (left + right) / 2) < 0.30 * (right - left))
            cell[seam, :3] = PALETTE[RAMP["dead"][1]]


class Driver(Guise):
    """The one who had this train before. He wears the coat of somebody you know, burnt from the inside, and
    where his face was there is the open door of a fire."""

    name = "driver"
    about = ("Drives the train behind. One of the people as well, scorched, with a fire where the face was. Lay it out like the sheets in figures.json, whose weapons fit; "
             "the tint that the code gives him is not needed any more.")

    def dress(self, cell):
        self.shows, self.all = bare_skin(cell)
        self.pane, self.far = window(cell)
        tinted(cell, (1.16, 0.90, 0.78), 0.50, 0.92)
        # Soot from the shoulders down, ash on what faces up.
        solid = cell[..., 3] > 0
        y, x = np.mgrid[0 : len(cell), 0 : len(cell)]
        soot = solid & (noise(x / 3.0, y / 3.0, 611) > 0.62)
        cell[soot, :3] = (cell[soot, :3] * 0.62).astype(np.uint8)
        edge = solid & ~np.roll(solid, 2, 0) & (noise(x / 2.0, y / 2.0, 613) > 0.25) & (cell[..., :3].max(-1) > 30)
        cell[edge, :3] = PALETTE[tones("frost", 0.30 + 0.0 * x)][edge]

    def unmask(self, cell, row, lies):
        there = self.all
        if there.sum() < 6:
            cell[self.pane, :3] = PALETTE[tones("ember", np.clip(1.02 - 0.95 * self.far + 0 * cell[..., 0], 0.02, 0.98))][self.pane]
            return
        rows, columns = np.nonzero(there)
        top, bottom, left, right = rows.min(), rows.max(), columns.min(), columns.max()
        y, x = np.mgrid[0 : len(cell), 0 : len(cell)]
        charred = 0.62 - 0.4 * (y - top) / max(1, bottom - top) 
        cell[there, :3] = PALETTE[tones("burnt", np.clip(charred, 0.02, 0.60))][there]
        if row > 2 and not lies:
            crack = there & (np.abs(x - (left + right) / 2 - 0.7 * np.sin(y * 1.8)) < 0.6)
            cell[crack, :3] = PALETTE[RAMP["ember"][1]]
            return
        # Of a bald head only the lower half is face.
        tall, wide = bottom - top, right - left
        middle = (left + wide * (0.5, 0.60, 0.74)[row], top + tall * (0.66 if tall > 7 else 0.48))
        far = np.hypot((x - middle[0]) / max(2.6, wide * (0.40, 0.36, 0.26)[row]), (y - middle[1]) / max(2.8, min(tall * 0.44, 3.8)))
        solid = cell[..., 3] > 0
        hole = solid & (far < 1.0)
        cell[solid & (far >= 1.0) & (far < 1.35), :3] = PALETTE[RAMP["burnt"][0]]
        cell[hole, :3] = PALETTE[tones("ember", np.clip(1.02 - 0.85 * far, 0.02, 0.98))][hole]
        glow = solid & (far >= 1.35) & (far < 3.4) & (y > middle[1]) & (0.5 * noise(x, y, 625) + 1.6 - 0.75 * far > 0)
        cell[glow, :3] = (cell[glow, :3] * 0.55 + PALETTE[RAMP["burnt"][3]] * 0.45).astype(np.uint8)


# They are made of the pieces above, so they come last.
from city import CITY  # noqa: E402

# These build on what is above.
import ice  # noqa: E402

CREATURES = [Walker(), Crawler(), Shooter(), Brute(), Face(), Remains(), Passenger(), ice.Burrower(), ice.Maw()]
CREATURES += CITY

from institute import FROM_THE_INSTITUTE  # noqa: E402, they are built from what is above

CREATURES += FROM_THE_INSTITUTE
# They build on what is above.
import works  # noqa: E402

CREATURES += works.NATIVES

from woods import Drowned, Icebound, Sawyer, Stalker  # noqa: E402

CREATURES += [Stalker(), Sawyer(), Icebound(), Drowned()]
GUISES = [Double(), Driver()]
