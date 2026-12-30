"""What the institute has kept: the subjects on its floors, and the one from the vault with what splits off
it. Instead of a fire they have the light of the tanks in them."""
from dataclasses import dataclass, replace

import numpy as np

import body
from body import bend, seams, unit
from colours import BLACK, INK, RAMP
from creatures import ARM, BOOT, CHEST, EXTRA, FOREARM, HAND, HEAD, JAW, LEG, PIPE, SHOULDER, SIDES, SKIRT, Creature, Frames, Pose, burning_pipe, claws, stepping
from flesh import Bone, bloodied, cloth, finish, iron, leather, limb, lump, shade, trunk
from kit import Lying, noise, tones


def wan(seen, seed, middle=0.56):
    """Skin through which one sees the veins, and they are green."""
    value = shade(seen, middle, 0.85) + 0.05 * noise(seen.u / 3.2, seen.v / 3.0, seed)
    colours = tones("wan", np.clip(value, 0.02, 0.97))
    vein = np.abs(np.sin(seen.u * 0.17 + 2.0 * np.sin(seen.v * 0.21 + seed))) < 0.06
    colours[vein] = tones("broth", np.clip(value * 0.55, 0.02, 0.6))[vein]
    return colours


def glow(seen, heat, seed):
    """The light of the tanks: `heat` is 1 in its middle and 0 at its edge."""
    return tones("broth", np.clip(heat + 0.12 * noise(seen.u / 1.8, seen.v / 1.8, seed), 0.02, 0.98))


def gown(seen, seed, middle=0.56):
    return cloth(seen, seed, "gown", middle=middle)


# ---- the subject ------------------------------------------------------------------------------------

class Subject(Creature):
    """Somebody in a gown who was given one arm too large for him. The other one is strapped to his chest.
    On his back hangs the bottle from which he still gets it, and a steel band with three lamps covers
    his eyes."""

    name = "subject"
    about = "The usual one in the institute. Draws its large arm far back before a blow."
    tiles = 1.7

    def frames(self):
        base = Pose(hips=(0, 0, 43), lean=0.30, tip=0.10, hands=((13, 25, 14), (10, -3, 62)), elbows=((-0.4, 1, 0.1), (0.2, -1, -0.5)), spread=0.6, nod=0.0, tilt=-0.18)
        idle = (base, replace(base, hips=(0, 0, 42), nod=0.08), replace(base, look=0.5, tilt=-0.3), replace(base, look=0.5, tilt=-0.3, hips=(0, 0, 42)))
        walk = []
        for step in range(6):
            swing = np.cos(2 * np.pi * step / 6)
            walk.append(replace(base, hips=(2, 2.4 * swing, 42 + 1.6 * np.cos(4 * np.pi * step / 6 + 0.6)), lean=0.40, turn=0.16 * swing, tip=0.10 + 0.06 * swing,
                                feet=stepping(step, 6, 15, 8), hands=((15 - 12 * swing, 25, 14 + 3 * abs(swing)), (10, -3, 62))))
        draw = replace(base, hips=(-3, 0, 41), lean=0.02, turn=0.45, hands=((-20, 34, 62), (12, -4, 60)), claws=((-0.6, 0.4, 0.7), None), nod=-0.1, jaw=0.8, heat=0.9, feet=((-9, 1, 0, 0), (10, 1, 0, 0)))
        drawn = replace(draw, hips=(-6, 0, 38), lean=-0.10, turn=0.75, hands=((-32, 26, 84), (12, -4, 57)), claws=((-0.8, 0.0, 0.7), None), heat=1.1)
        strike = replace(base, hips=(9, 0, 39), lean=0.55, turn=-0.45, hands=((47, 4, 44), (16, -8, 56)), claws=((1, -0.4, -0.3), None), nod=-0.3, jaw=1.0, heat=1.1, feet=((18, 0, 0, 0), (-13, 0, 0, 0.3)))
        through = replace(strike, hips=(11, 0, 36), lean=0.70, turn=-0.75, hands=((36, -22, 20), (14, -8, 50)), claws=((0.4, -0.9, -0.3), None), heat=0.8)
        leap = replace(strike, hips=(4, 0, 50), hands=((38, 14, 80), (14, -5, 66)), feet=((10, 0, 22, 0.5), (-22, 0, 16, 0.9)))
        hit = replace(base, hips=(-4, 0, 42), lean=-0.18, turn=-0.3, hands=((8, 36, 40), (8, -4, 62)), nod=-0.5, tilt=0.4, jaw=0.9, heat=1.0)
        reel = replace(base, hips=(-5, -3, 37), lean=-0.25, tip=-0.24, hands=((2, 40, 34), (6, -5, 58)), nod=-0.5, tilt=-0.6, heat=0.4, feet=((14, 2, 0, -0.2), (-12, 3, 0, 0)))
        reeled = replace(reel, hips=(-2, 3, 36), lean=0.35, tip=0.24, hands=((26, 30, 12), (14, -4, 48)), nod=0.4, tilt=0.5)
        burst = replace(base, hips=(-3, 0, 33), lean=-0.35, hands=((4, 40, 70), (6, -8, 62)), nod=-0.7, jaw=1.4, heat=1.3)
        kneels = replace(base, hips=(-2, 0, 21), lean=0.62, hands=((26, 24, 6), (18, -4, 36)), nod=0.5, heat=0.5, feet=((-20, 1, 0, 1.2), (-22, 1, 0, 1.2)))
        falls = Pose(lies=True, lean=0.0, hands=((4, 38, 46), (9, -4, 62)), elbows=((0.3, 1, 0), (0.2, -1, -0.4)), nod=0.0, tilt=0.35, jaw=0.8, heat=0.35, feet=((3, 3, 2, -0.3), (9, 5, 4, -0.3)))
        dead = replace(falls, hands=((-6, 40, 40), (9, -4, 62)), tilt=0.7, heat=0.0, feet=((0, 4, 0, -0.3), (0, 6, 0, -0.3)))
        still = replace(base, lean=0.12, hands=((4, 22, 15), (9, -3, 62)), nod=0.45, tilt=0.0, heat=0.2, feet=((0, 0, 0, 0), (0, 0, 0, 0)))
        return {
            "idle": Frames(idle, 0.30, True), "walk": Frames(tuple(walk), 0.0, True), "wind": Frames((draw, drawn), 0.14), "attack": Frames((strike, through), 0.11),
            "leap": Frames((leap,), 0.0), "hit": Frames((hit,), 0.09), "reel": Frames((reel, reeled), 0.22, True), "die": Frames((burst, kneels, falls), 0.17), "dead": Frames((dead,), 0.0),
            "waiting": Frames((still, replace(still, look=0.4, nod=0.3)), 1.4, True),
        }

    def paint(self, look, pose):
        hips = Bone(pose.hips, pose.turn * 0.4)
        for index, side in SIDES:
            forward, aside, lift, pitch = pose.feet[index]
            ankle = np.array([forward, side * (7.0 + aside), 6.0 + lift])
            hip = hips.at([0, side * 5.0, 0])
            knee, ankle = bend(hip, ankle, [1, side * 0.3, 0.1], 20.5, 20.0)
            limb(look, [hip, knee, ankle], [6.2, 5.6, 4.4, 4.6, 3.6, 3.2], LEG + index, lambda seen, share, index=index: wan(seen, 601 + index, 0.50))
            body.boot(look.figure, look.view, ankle, pose.turn * 0.4 + side * 0.1, pitch, BOOT + index)
        bone = Bone(pose.hips, pose.turn, pose.lean, pose.tip)

        def front(seen, angle, up):
            colours = gown(seen, 611)
            aside = np.abs(angle)
            # Opened from the collar down, and closed with stitches between which it shines.
            cut = seen.mask & (aside < 0.16) & (up > 6)
            colours[seen.mask & (aside < 0.42) & (up > 5)] = wan(seen, 613, 0.52)[seen.mask & (aside < 0.42) & (up > 5)]
            colours[cut] = glow(seen, 0.35 + 0.55 * pose.heat - 2.0 * aside, 615)[cut]
            colours[seen.mask & (aside < 0.34) & (up > 6) & (up % 5.6 < 1.5)] = INK
            strap = (np.abs(up - 22 - angle * 4) < 2.2) | (np.abs(up - 9 + angle * 3) < 2.0)
            colours[strap] = leather(seen, 617, 0.60)[strap]
            colours[seams(seen, strap.astype(int))] = INK
            return bloodied(seen, colours, 0.12 - ((angle - 1.1) / 0.5) ** 2 - ((up - 14) / 9.0) ** 2, 619)

        trunk(look, bone, [-2, 8, 20, 32, 38, 41], [10.5, 10.0, 12.0, 15.0, 11.5, 6.0], [7.6, 7.0, 8.6, 9.4, 7.8, 5.0], CHEST, front)
        trunk(look, Bone(pose.hips, pose.turn * 0.7, pose.lean * 0.3), [-23, -8, 3], [17.0, 13.5, 11.0], [15.0, 12.0, 8.4], SKIRT, lambda seen, angle, up: bloodied(seen, gown(seen, 621, 0.52), -0.35 - up / 26, 623),
              nearer=2.5, torn=6.0, seed=5)
        self.bottle(look, bone, pose)
        self.arms(look, bone, pose)
        self.head(look, bone, pose)

    def bottle(self, look, bone, pose):
        def shell(seen, around, up):
            colours = iron(seen, 631, 0.08, 0.60)
            window = seen.mask & (np.abs(up) < 0.55)
            colours[window] = glow(seen, 0.40 + 0.4 * pose.heat + 0.2 * up, 633)[window]
            colours[seams(seen, window.astype(int))] = INK
            return colours

        lump(look, bone, np.array([-14.5, 2, 23]), np.array([6.4, 7.4, 14.0]), PIPE, shell, square=0.7)
        for index, line in enumerate(([(-13, 5, 36), (-12, 9, 47), (0, 8, 48)], [(-13, 4, 14), (-10, 16, 18), (-1, 20, 30)])):
            limb(look, [bone.at(place) for place in line], [2.0, 2.0], PIPE + 1 + index, lambda seen, share: glow(seen, 0.32 + 0.35 * pose.heat, 635), detail=(130, 70))

    def arms(self, look, bone, pose):
        # The large one: swollen out of its sleeve, down to three hooks.
        shoulder = bone.at([0, 16.5, 33])
        elbow, wrist = bend(shoulder, pose.hands[0], pose.elbows[0], 30.0, 30.0)
        limb(look, [shoulder, elbow], [8.6, 9.0, 7.6, 7.4], ARM, lambda seen, share: wan(seen, 641, 0.54))
        limb(look, [elbow, wrist], [7.6, 10.6, 10.0, 7.4], FOREARM, lambda seen, share: self.swollen(seen, share, pose), nearer=0.4)
        claws(look, wrist, pose.claws[0] if pose.claws[0] is not None else wrist - elbow, pose.spread, HAND, length=17.0, thick=2.4)

        def rag(seen, around, up):
            return gown(seen, 645, 0.58)

        lump(look, Bone(shoulder, pose.turn, pose.lean), np.array([0, 1.0, 1.0]), np.array([10.0, 9.4, 8.6]), SHOULDER, rag, nearer=1.0)
        # The other one, under the straps.
        shoulder = bone.at([0, -14.0, 33])
        elbow, wrist = bend(shoulder, pose.hands[1], pose.elbows[1], 17.0, 16.0)
        limb(look, [shoulder, elbow], [5.6, 5.0, 4.6], ARM + 1, lambda seen, share: gown(seen, 647, 0.54))
        limb(look, [elbow, wrist], [4.0, 3.6, 3.0], FOREARM + 1, lambda seen, share: tones("wrap", np.clip(shade(seen, 0.55, 0.6) - 0.35 * ((share * 5) % 1 < 0.22), 0.02, 0.95)), nearer=1.2)

    def swollen(self, seen, share, pose):
        colours = wan(seen, 643, 0.56)
        blister = noise(seen.u / 6.0, seen.v / 6.0, 649) > 0.42
        colours[blister & seen.mask] = glow(seen, 0.30 + 0.45 * pose.heat, 651)[blister & seen.mask]
        return bloodied(seen, colours, (share - 0.88) * 5, 653)

    def head(self, look, bone, pose):
        neck, top = bone.at([1.5, 0, 38]), bone.at([8.0, 0, 47.0])
        limb(look, [neck, top], [4.4, 4.0], EXTRA, lambda seen, share: wan(seen, 661, 0.44))
        head = Bone(top, pose.turn + pose.look, pose.nod, pose.tilt)

        def face(seen, around, up):
            aside = np.abs(around)
            colours = wan(seen, 663, 0.60)
            # Shaved, and sewn up over the crown.
            sewn = (aside < 0.10) & (up > 0.55) | (up > 0.52) & (up < 0.60)
            colours[sewn] = RAMP["gore"][2]
            band = (up > -0.10) & (up < 0.42)
            colours[band] = iron(seen, 665, 0.05, 0.62)[band]
            colours[seams(seen, band.astype(int))] = BLACK
            for lamp in (-0.62, 0.0, 0.62):
                eye = ((around - lamp) / 0.24) ** 2 + ((up - 0.16) / 0.17) ** 2
                colours[eye < 1.6] = BLACK
                colours[eye < 0.9] = RAMP["broth"][4 if pose.heat > 0.1 else 0]
            mouth = (aside < 0.50) & (up < -0.36) & (up > -0.44 - 0.16 * pose.jaw)
            colours[mouth] = BLACK
            colours[(aside < 0.56) & (up < -0.30) & (up > -0.62) & ((around * 5) % 1 < 0.25)] = INK
            return colours

        lump(look, head, np.array([0, 0, 3.0]), np.array([9.4, 8.6, 10.4]), HEAD, face, nearer=1.5)


# ---- the one from the vault -------------------------------------------------------------------------

@dataclass(frozen=True)
class Many(Pose):
    """With the hands of a second pair of arms, which hangs under the first."""

    low: tuple = ((18, 22, 40), (18, -22, 40))
    low_claws: tuple = (None, None)


class Specimen(Creature):
    """Grown in a tank that was too small for it. Four arms that end in long hooks, no face but a mouth
    that opens to all sides, a back full of torn tubes, and ribs around a light. A ring of the tank is
    still around its hips."""

    name = "specimen"
    about = "The boss of the vault. Folds up before it lunges, and spreads all its arms for a blow around itself."
    tiles = 2.4
    size = 1.0
    opened = {2: 0.40, 3: 0.10}

    def frames(self):
        base = Many(hips=(0, 0, 60), lean=0.14, hands=((25, 40, 52), (22, -40, 48)), elbows=((-0.3, 1, 0.5), (-0.3, -1, 0.5)), spread=0.5, nod=-0.05, tilt=0.0, heat=0.6, jaw=0.15,
                    feet=((7, 2, 0, 0), (-7, 2, 0, 0)), low=((27, 17, 50), (29, -16, 46)))
        idle = (base, replace(base, hips=(0, 0, 58.5), nod=0.04), replace(base, tilt=0.4, look=0.3, jaw=0.5, heat=0.75), replace(base, tilt=0.4, look=0.3, jaw=0.4, hips=(0, 0, 58.5)))
        walk = []
        for step in range(6):
            swing = np.cos(2 * np.pi * step / 6)
            walk.append(replace(base, hips=(2, -2.5 * swing, 58 + 2.4 * np.cos(4 * np.pi * step / 6 + 0.6)), lean=0.32, turn=0.12 * swing, tip=-0.06 * swing, feet=stepping(step, 6, 23, 12),
                                hands=((27 - 13 * swing, 40, 46), (27 + 13 * swing, -40, 46)), low=((31 + 7 * swing, 16, 46), (31 - 7 * swing, -16, 46))))
        # Folded up low, all hooks behind it.
        gathers = replace(base, hips=(-6, 0, 45), lean=0.72, hands=((-14, 44, 74), (-14, -44, 74)), claws=((-0.8, 0.3, 0.5), (-0.8, -0.3, 0.5)), low=((-4, 26, 34), (-4, -26, 34)), nod=-0.55, jaw=0.7, heat=0.95,
                          feet=((13, 4, 0, 0), (-19, 4, 0, 0.3)))
        gathered = replace(gathers, hips=(-10, 0, 39), lean=0.85, hands=((-24, 45, 86), (-24, -45, 86)), nod=-0.7, jaw=1.1, heat=1.25)
        # All arms out, one half of them ahead.
        sweeps = replace(base, hips=(4, 0, 52), lean=0.34, turn=-0.5, hands=((40, 38, 56), (-6, -54, 58)), claws=((0.7, 0.7, -0.1), (-0.4, -0.9, 0)), low=((44, 8, 44), (8, -40, 36)), low_claws=((1, 0.2, -0.1), (0, -1, -0.1)), jaw=1.0, heat=1.2,
                         spread=0.9, feet=((16, 5, 0, 0), (-15, 5, 0, 0)))
        swept = replace(sweeps, turn=0.5, hands=((-6, 54, 58), (40, -38, 56)), claws=((-0.4, 0.9, 0), (0.7, -0.7, -0.1)), low=((8, 40, 36), (44, -8, 44)), low_claws=((0, 1, -0.1), (1, -0.2, -0.1)))
        leap = replace(base, hips=(6, 0, 52), lean=0.95, hands=((56, 24, 66), (56, -24, 62)), claws=((1, -0.2, 0), (1, 0.2, 0)), low=((50, 9, 46), (50, -9, 44)), low_claws=((1, 0, 0), (1, 0, 0)), nod=-0.85, jaw=1.3, heat=1.2,
                       feet=((-8, 2, 14, 0.8), (-34, 2, 18, 1.0)))
        hit = replace(base, hips=(-4, 0, 58), lean=0.02, turn=0.25, hands=((16, 48, 66), (8, -48, 72)), nod=-0.4, tilt=0.4, jaw=0.9, heat=1.0)
        reel = replace(base, hips=(-6, -4, 44), lean=0.10, tip=-0.24, hands=((14, 50, 26), (4, -46, 40)), low=((22, 24, 22), (18, -24, 30)), nod=0.3, tilt=-0.6, jaw=0.8, heat=0.35, feet=((17, 6, 0, -0.2), (-13, 7, 0, 0)))
        reeled = replace(reel, hips=(-2, 4, 42), lean=0.55, tip=0.20, hands=((24, 40, 26), (20, -44, 32)), low=((28, 18, 26), (26, -18, 28)), nod=0.6, tilt=0.5)
        burst = replace(base, hips=(-4, 0, 48), lean=-0.25, hands=((2, 54, 92), (2, -54, 96)), claws=((0, 0.6, 0.8), (0, -0.6, 0.8)), low=((14, 42, 60), (14, -42, 62)), nod=-0.7, jaw=1.7, heat=1.5, spread=0.9)
        kneels = replace(base, hips=(-8, 0, 26), lean=0.80, hands=((24, 32, 20), (22, -32, 20)), low=((20, 16, 20), (20, -16, 20)), nod=0.6, jaw=0.8, heat=0.5, feet=((-24, 4, 0, 1.2), (-26, 4, 0, 1.2)))
        falls = replace(base, lies=True, lean=0.0, hands=((4, 50, 70), (4, -48, 56)), low=((8, 38, 40), (8, -36, 30)), elbows=((0.3, 1, 0), (0.3, -1, 0)), nod=0.0, tilt=0.3, heat=0.35, feet=((3, 5, 2, -0.3), (9, 7, 4, -0.3)))
        dead = replace(falls, hands=((-4, 50, 62), (-4, -48, 60)), tilt=0.5, jaw=1.0, heat=0.0, feet=((0, 6, 0, -0.3), (0, 8, 0, -0.3)))
        # As it hangs in a tank, with its arms around itself.
        still = replace(base, hips=(0, 0, 54), lean=0.20, hands=((14, 13, 66), (14, -13, 62)), low=((14, 9, 46), (14, -9, 44)), nod=0.5, heat=0.25, jaw=0.0, feet=((0, 0, 0, 0.3), (0, 0, 0, 0.3)))
        poses = {
            "idle": Frames(idle, 0.34, True), "walk": Frames(tuple(walk), 0.0, True), "wind": Frames((gathers, gathered), 0.16), "attack": Frames((sweeps, swept), 0.12),
            "leap": Frames((leap,), 0.0), "hit": Frames((hit,), 0.09), "reel": Frames((reel, reeled), 0.32, True), "die": Frames((burst, kneels, falls), 0.26), "dead": Frames((dead,), 0.0),
            "waiting": Frames((still, replace(still, hips=(0, 0, 55), heat=0.4)), 0.9, True),
        }
        return {name: replace(frames, poses=tuple(self.sized(pose) for pose in frames.poses)) for name, frames in poses.items()}

    def sized(self, pose):
        def by(places):
            return tuple(None if place is None else tuple(v * self.size for v in place) for place in places)

        feet = tuple((f * self.size, a * self.size, up * self.size, pitch) for f, a, up, pitch in pose.feet)
        return replace(pose, hips=by((pose.hips,))[0], feet=feet, hands=by(pose.hands), low=by(pose.low))

    @property
    def lying(self):
        return Lying(axes=((0, 0, 1), (0.05, 1, 0), (-1, 0.05, 0)), origin=(56 * self.size, 0, 18 * self.size))

    def paint(self, look, pose):
        s = self.size
        hips = Bone(pose.hips, pose.turn * 0.4)
        for index, side in SIDES:
            forward, aside, lift, pitch = pose.feet[index]
            ankle = np.array([forward, side * (11.0 * s + aside), 9.0 * s + lift])
            hip = hips.at(np.array([0, side * 8.0, 0]) * s)
            knee, ankle = bend(hip, ankle, [1, side * 0.5, 0.2], 31.0 * s, 30.0 * s)
            limb(look, [hip, knee, ankle], np.array([9.6, 9.0, 6.0, 6.4, 4.6, 4.2]) * s, LEG + index, lambda seen, share, index=index: wan(seen, 701 + index, 0.48))
            toes = unit([np.cos(pitch), side * 0.25, -np.sin(pitch) - 0.25])
            claws(look, ankle, toes, 0.7, BOOT + index, length=17.0 * s, thick=2.6 * s)
        bone = Bone(pose.hips, pose.turn, pose.lean, pose.tip)

        def ribs(seen, angle, up):
            up = up / s
            colours = wan(seen, 711, 0.54)
            aside = np.abs(angle)
            # Open in front, and lit from within.
            inside = seen.mask & (aside < 0.95 - 0.012 * np.abs(up - 24)) & (up > 8) & (up < 44)
            far = np.sqrt((aside / 0.95) ** 2 + ((up - 26) / 20.0) ** 2)
            colours[inside] = glow(seen, 0.25 + 0.80 * pose.heat - 0.55 * far, 713)[inside] if pose.heat > 0.05 else RAMP["broth"][0]
            rib = inside & ((up + aside * 5.0) % 7.2 < 2.5)
            colours[rib] = tones("wan", np.clip(shade(seen, 0.70, 0.8), 0.02, 0.97))[rib]
            colours[seams(seen, inside.astype(int))] = INK
            spine = seen.mask & (np.pi - aside < 0.16) & (up % 6.0 < 3.6)
            colours[spine] = tones("wan", np.clip(shade(seen, 0.80, 0.6), 0.02, 0.97))[spine]
            return colours

        trunk(look, bone, np.array([-4, 6, 18, 32, 44, 50]) * s, np.array([12.0, 10.5, 15.0, 21.0, 19.0, 9.0]) * s, np.array([9.0, 8.0, 12.0, 15.5, 13.5, 7.0]) * s, CHEST, ribs)

        def ring(seen, around, up):
            colours = iron(seen, 721, 0.12, 0.58)
            mark = seen.mask & (np.abs(up) < 0.35) & ((around * 3.0) % 1 < 0.5)
            colours[mark] = RAMP["scale"][3]
            colours[seams(seen, mark.astype(int))] = INK
            return colours

        lump(look, Bone(pose.hips, pose.turn * 0.7, pose.lean * 0.3), np.array([0, 0, 2.0]) * s, np.array([15.0, 18.0, 5.6]) * s, SKIRT, ring, nearer=2.0, square=0.6)
        self.tubes(look, bone, pose)
        self.pipes(look, bone, pose)
        for index, side in SIDES:
            self.arm(look, bone, pose, index, side, (25.0, 16.0, 19.0), pose.low[index], pose.low_claws[index], (31.0, 29.0), 0.78, 20)
        for index, side in SIDES:
            self.arm(look, bone, pose, index, side, (42.0, 21.0, 0.0), pose.hands[index], pose.claws[index], (39.0, 38.0), 1.0, 0)
        self.head(look, bone, pose)

    def pipes(self, look, bone, pose):
        burning_pipe(look, bone.at([(-4, 0, 6), (-13, 0, 9), (-17, 0, 20), (-21, 0, 34), (-18, 1, 45), (-13, 13, 55), (-14, 15, 69)]), -bone.axes[0], 4.4, pose)

    def tubes(self, look, bone, pose):
        s = self.size
        for index, (up, aside, long) in enumerate(((44, 8, 21), (42, -9, 17), (31, 10, 15), (28, -8, 19), (17, 3, 13))):
            line = [(-11, aside, up), (-11 - long * 0.7, aside * 1.4, up + long * 0.55), (-11 - long * 1.2, aside * 1.7, up + long * 0.1)]

            def tube(seen, share):
                colours = iron(seen, 731, 0.0, 0.34)
                colours[seen.mask & (share > 0.86)] = RAMP["broth"][3 if pose.heat > 0.1 else 0]
                return colours

            limb(look, [bone.at(np.array(place) * s) for place in line], np.array([3.2, 2.8, 2.8, 3.2]) * s, PIPE + index % 2, tube, detail=(130, 80))

    def arm(self, look, bone, pose, index, side, at, hand, way, long, thick, part):
        s = self.size
        up, aside, ahead = at
        shoulder = bone.at(np.array([ahead * 0.35, side * aside, up]) * s)
        elbow, wrist = bend(shoulder, hand, pose.elbows[index], long[0] * s, long[1] * s)
        limb(look, [shoulder, elbow], np.array([8.4, 7.8, 5.6, 5.2]) * thick * s, ARM + part + index, lambda seen, share: wan(seen, 741 + index + part, 0.56))
        limb(look, [elbow, wrist], np.array([5.2, 6.2, 4.8, 3.8]) * thick * s, FOREARM + part + index, lambda seen, share: bloodied(seen, wan(seen, 745 + index + part, 0.52), (share - 0.80) * 3.4, 747), nearer=0.4)
        if part == 0:
            lump(look, Bone(shoulder, pose.turn, pose.lean), np.array([0, side * 1.5, 1.0]) * s, np.array([10.0, 9.4, 9.0]) * s, SHOULDER + index, lambda seen, around, up: wan(seen, 749, 0.62), nearer=0.8)
        claws(look, wrist, way if way is not None else wrist - elbow, pose.spread, HAND + part + index, length=23.0 * thick * s, thick=2.7 * thick * s)

    def head(self, look, bone, pose):
        s = self.size
        neck, top = bone.at(np.array([5.0, 0, 46]) * s), bone.at(np.array([18.0, 0, 62.0]) * s)
        limb(look, [neck, top], np.array([7.4, 5.4, 5.8]) * s, EXTRA, lambda seen, share: wan(seen, 751, 0.44))
        head = Bone(top, pose.turn + pose.look, pose.nod, pose.tilt)

        def skull(seen, around, up):
            aside = np.abs(around)
            colours = wan(seen, 753, 0.64)
            # Where a face would be there is only the mouth, a star of four lips.
            open_ = 0.30 + 0.42 * min(pose.jaw, 1.3)
            x, y = around / 0.95, (up + 0.02) / 0.80
            star = np.sqrt(np.abs(x)) + np.sqrt(np.abs(y))
            mouth = seen.mask & (aside < 1.3) & (star < 0.72 + open_)
            colours[seen.mask & (aside < 1.4) & (star < 0.88 + open_)] = RAMP["gore"][3]
            colours[mouth] = BLACK
            teeth = mouth & (star > 0.56 + open_) & (((np.arctan2(y, x) * 5.0) % 1) < 0.45)
            colours[teeth] = RAMP["dead"][5]
            throat = mouth & (star < 0.30 + open_)
            colours[throat] = glow(seen, 0.35 + 0.6 * pose.heat, 755)[throat] if pose.heat > 0.05 else BLACK
            return colours

        # Long towards the back, like something that never had to fit under a hat.
        lump(look, head, np.array([-4.0, 0, 4.0]) * s, np.array([19.0, 12.0, 13.0]) * s, HEAD, skull, nearer=2.0)


class Copied(Specimen):
    """What splits off it: the same, half as large."""

    name = "copied"
    about = "Two of these do whatever the one from the vault has just done. Nothing hurts them."
    size = 0.56
    tiles = 1.4

    def pipes(self, look, bone, pose):
        pass


FROM_THE_INSTITUTE = [Subject(), Specimen(), Copied()]
