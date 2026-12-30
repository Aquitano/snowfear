"""The big ones of the sawmill, the breakwater and the flooded station, and the one that lives in the woods."""
from contextlib import contextmanager
from dataclasses import replace

import numpy as np

import flesh
import kit
from body import bend, seams, unit
from colours import BLACK, INK, RAMP
from creatures import (ARM, BOOT, CHEST, EXTRA, FOREARM, HAND, HEAD, ICE, LEG, PIPE, SHOULDER, SIDES, SKIRT, Brute, Crawler, Frames, Walker, burning_pipe, claws)
from flesh import Bone, bloodied, cloth, ember_glow, frosted, icicles, iron, leather, limb, lit_by_fire, lump, skin, trunk
from kit import Lying, noise, on_screen, tones


@contextmanager
def larger(scale):
    """Everything about its feet, with as many spots of the cloth for each pixel as before."""
    project, grid = kit._project, flesh.grid
    kit._project = lambda places, ahead, aside: project(places, ahead, aside) * scale
    flesh.grid = lambda u0, u1, v0, v1, n=260, m=200: grid(u0, u1, v0, v1, n * scale, m * scale)
    try:
        yield
    finally:
        kit._project, flesh.grid = project, grid


class Large:
    scale = 1.2

    def cells(self, view, pose):
        # Whoever lies there is as long as the cell is wide.
        with larger(1.0 if pose.lies else self.scale):
            return super().cells(view, pose)

    @property
    def lying(self):
        return Lying(axes=((0, 0, 1), (0.05, 1, 0), (-1, 0.05, 0)), origin=(42, -20, 22))


def poses(frames, change):
    """The same frames with every pose changed."""
    return {name: Frames(tuple(change(pose) for pose in it.poses), it.seconds, it.loops) for name, it in frames.items()}


def disc(look, middle, way, axle, radius, part, turn=0.0, nearer=2.0):
    """A saw blade: flat, bright at the rim, with teeth that lean into the cut."""
    axle, way = unit(axle), unit(way)
    over = unit(np.cross(axle, way))
    way = np.cross(over, axle)

    def surface(angle, far):
        teeth = 1 + 0.17 * (1 - ((angle * 14 / (2 * np.pi) + turn) % 1)) * (far > 0.86)
        reach = (far * radius * teeth)[..., None]
        return np.asarray(middle) + reach * (np.cos(angle)[..., None] * way + np.sin(angle)[..., None] * over) + (1.8 * (1 - far))[..., None] * axle

    seen = kit.see(look.view, surface, *kit.grid(-np.pi, np.pi, 0.0, 1.0, 620, 190), both_sides=True)
    angle, far = seen.u.copy(), seen.v.copy()
    value = 0.42 + 0.5 * (seen.light - 0.4) + 0.22 * np.abs(np.sin(angle + 0.8)) ** 6 + 0.32 * (far > 0.84)
    colours = tones("blade", np.clip(value, 0.02, 0.97))
    rust = seen.mask & (far < 0.80) & (noise(angle * 4, far * 6, 511) > 0.45)
    colours[rust] = tones("scale", np.clip(value, 0.02, 0.97))[rust]
    colours = bloodied(seen, colours, (far - 0.86) * 2.2 + 0.35 * np.sin(angle * 2 + 1) - 0.15, 513, 0.10)
    colours[seen.mask & (np.abs(far - 0.80) < 0.025)] = INK
    colours[seen.mask & (far < 0.24)] = RAMP["iron"][1]
    colours[seen.mask & (far < 0.12)] = RAMP["iron"][4]
    look.figure.add(seen, colours, part, nearer)


# ---- the sawyer -------------------------------------------------------------------------------------

class Sawyer(Large, Walker):
    """The one who fed the saw. The great blade has grown on where his right hand went, a second one sits
    in his back, and what he has cut has taken root in his shoulders."""

    name = "sawyer"
    about = "The boss of the sawmill. Raises its blade before it throws or rushes, and hangs over when it is stuck."
    trousers, coat = "dark", "wine"
    arm, forearm = 27.0, 27.0
    tiles = 2.6
    scale = 1.18

    def frames(self):
        frames = super().frames()
        frames.pop("waiting")

        def changed(pose):
            (forward, aside, up), left = pose.hands
            if pose.lies:
                return replace(pose, hands=((forward, aside, up + 14), left))
            left = (left[0], left[1], min(left[2], 104))
            # The blade is heavy, and longer than any hand.
            hands = ((min(forward + 6, 40), aside + 5, min(up, 84) if up > 60 else up + (12 if pose.hips[2] > 25 else 26)), left)
            return replace(pose, hands=hands, lean=pose.lean + (0 if pose.lies else 0.12), snow=pose.snow * 0.5)

        frames = poses(frames, changed)
        leap = frames["leap"].poses[0]
        low = replace(leap, hips=(8, 0, 40), lean=0.95, hands=((44, 8, 38), (-8, -30, 50)), feet=((22, 0, 6, 0.2), (-26, 0, 8, 0.9)), nod=-0.6)
        return frames | {"leap": Frames((low, replace(low, hips=(8, 0, 43), hands=((45, 6, 41), (-12, -28, 54)), feet=((-24, 0, 9, 0.9), (20, 0, 5, 0.2)))), 0.09, True)}

    def arms(self, look, bone, pose):
        super().arms(look, bone, pose)
        shoulder = bone.at([0, 14.5, 34])
        elbow, wrist = bend(shoulder, pose.hands[0], pose.elbows[0], self.arm, self.forearm)
        way = unit(pose.claws[0] if pose.claws[0] is not None else wrist - elbow)
        spin = pose.hips[2] * 0.37
        middle = wrist + way * 17
        limb(look, [wrist - way * 3, middle], [4.6, 4.2, 3.6], EXTRA + 3, lambda seen, share: iron(seen, 521, 0.3, 0.5), nearer=2.4)
        disc(look, middle, way, unit(np.array([0.15, 1.0, 0.30])), 21.0, EXTRA + 4, spin, nearer=3.0)

    def pipes(self, look, bone, pose):
        """Instead of pipes: the blade in his back, and a young fir with bare branches."""
        disc(look, bone.at([-11, -3, 30]), bone.axes[2], bone.at([0, 1, 0]) - bone.origin, 17.0, PIPE + 3, 0.3, nearer=0.0)

        def bark(seen, share):
            value = 0.44 + 0.8 * (seen.light - 0.5) + 0.12 * noise(seen.u / 5, seen.v / 1.3, 523)
            return frosted(seen, tones("timber", np.clip(value, 0.02, 0.95)), 0.34 + pose.snow, 525)

        for index, (side, high) in enumerate(((1, 27), (-1, 33))):
            root = bone.at([-4, side * 12, 36])
            top = bone.at([-13, side * 24, 38 + high])
            limb(look, [root, (root + top) / 2 + [-2, side * 3, 0], top], [4.2, 3.4, 2.4, 1.0], EXTRA + 8 + index, bark, nearer=1.0, detail=(120, 60))
            for share, out, up in ((0.45, 13, 9), (0.65, -8, 12), (0.80, 9, 7)):
                fork = root + (top - root) * share
                limb(look, [fork, fork + [-3, side * out, up]], [1.9, 1.5, 0.8], EXTRA + 8 + index, bark, nearer=1.0, detail=(60, 40))

    def skull(self, look, head, pose):
        """A sawyer's leather hood with one bright slit, so that the blade is what one looks at."""
        def hood(seen, around, up):
            aside = np.abs(around)
            colours = leather(seen, 531, 0.42)
            colours[seams(seen, (aside > 1.15).astype(int))] = INK
            colours = frosted(seen, colours, 0.30 + pose.snow, 533)
            slit = (aside < 0.78) & (np.abs(up - 0.18) < 0.17)
            colours[seen.mask & (aside < 0.95) & (np.abs(up - 0.18) < 0.27)] = BLACK
            if pose.heat > 0.05:
                colours[slit] = ember_glow(seen, 0.35 + 0.6 * pose.heat - 0.4 * aside, 535)[slit]
            bars = (aside < 0.75) & (up < -0.22) & ((around * 5) % 1 < 0.42)
            colours[bars] = BLACK
            return colours

        lump(look, head, np.array([0, 0, 1.0]), np.array([9.6, 8.6, 11.4]), HEAD, hood, nearer=1.5, square=0.86)


# ---- the icebound -----------------------------------------------------------------------------------

def ice(seen, seed, middle=0.52):
    """Old ice: flat faces with a bright edge between them, and dark deep inside."""
    face = np.floor(noise(seen.u / 9.0, seen.v / 11.0, seed) * 2.5) * 0.10
    value = middle + 0.95 * (seen.light - 0.5) + face
    colours = tones(np.concatenate([RAMP["rim"][1:4], RAMP["frost"]]), np.clip(value, 0.02, 0.98))
    crack = np.abs(np.sin(seen.u * 0.16 + 2.2 * np.sin(seen.v * 0.13 + seed))) < 0.07
    colours[crack & seen.mask] = RAMP["frost"][3]
    return colours


class Icebound(Large, Brute):
    """A bargeman who went down with his chain and came up with the floe around him. There is more ice than
    man: blocks for shoulders, a ridge of shards on the back, and a ship's anchor in his right hand."""

    name = "icebound"
    about = "The boss of the breakwater. Lifts the anchor before it stamps or hurls. Its rush is a slide on its belly of ice."
    tiles = 1.7
    scale = 1.08

    def frames(self):
        def changed(pose):
            (forward, aside, up), (f, a, u) = pose.hands
            return replace(pose, hands=((forward, aside + 5, min(up, 92)), (f, a - 5, u)), snow=pose.snow + 0.12)

        frames = poses(super().frames(), changed)
        slide = frames["rush"].poses[0]
        slide = replace(slide, hips=(4, 0, 27), lean=1.05, turn=-0.2, hands=((40, 26, 24), (10, -46, 18)), claws=((1, 0.1, 0.1), None), feet=((-22, 4, 3, 1.1), (-28, 4, 2, 1.2)), nod=-0.55)
        return frames | {"rush": Frames((slide, replace(slide, hips=(4, 0, 29), tip=0.10), slide, replace(slide, hips=(4, 0, 28), tip=-0.10)), 0.09, True)}

    def paint(self, look, pose):
        # Without the fire in the chest that the brute has.
        self.legs(look, pose)
        bone = self.chest(look, pose)
        self.pipes(look, bone, pose)
        self.arms(look, bone, pose)
        self.head(look, bone, pose)

    def legs(self, look, pose):
        hips = Bone(pose.hips, pose.turn * 0.4)
        for index, side in SIDES:
            forward, aside, lift, pitch = pose.feet[index]
            ankle = np.array([forward, side * (15.0 + aside), 9.0 + lift])
            hip = hips.at([0, side * 11.0, 0])
            knee, ankle = bend(hip, ankle, [1, side * 0.35, 0.1], 23.0, 21.0)
            limb(look, [hip, knee, ankle], [12.5, 11.5, 10.0, 11.0, 12.0], LEG + index,
                 lambda seen, share, index=index: frosted(seen, cloth(seen, 541 + index, "navy", middle=0.44), 0.24 + 0.5 * share, 543 + index))
            foot = Bone(ankle, pose.turn * 0.4 + side * 0.12, pitch)
            lump(look, foot, np.array([4.0, 0, -0.5]), np.array([17.0, 13.0, 11.0]), BOOT + index, lambda seen, around, up, index=index: ice(seen, 545 + index, 0.46), nearer=0.6, square=0.55)

    def chest(self, look, pose):
        bone = Bone(pose.hips, pose.turn, pose.lean, pose.tip)

        def shell(seen, angle, up):
            colours = ice(seen, 551, 0.46)
            # The coat still shows where the ice is thin, and something burns cold behind it.
            thin = seen.mask & (np.abs(angle) < 0.85) & (up < 33) & (up > 2)
            far = np.sqrt((angle / 0.80) ** 2 + ((up - 19) / 16.0) ** 2) + 0.12 * noise(angle * 5, up / 4, 553)
            thin &= far < 1
            colours[thin] = cloth(seen, 555, "navy", middle=0.40)[thin]
            colours[thin & (far > 0.88)] = RAMP["frost"][3]
            chain = thin & (np.abs((up - 19) - angle * 14) < 2.6)
            colours[chain] = iron(seen, 557, 0.55, 0.62)[chain]
            colours[chain & (seen.u % 4.0 < 1.0)] = BLACK
            return colours

        trunk(look, bone, [-6, 6, 18, 32, 42, 50], [23.0, 27.0, 30.0, 31.0, 27.0, 14.0], [19.0, 22.5, 25.0, 25.0, 20.0, 11.0], CHEST, shell)

        def hem(seen, angle, up):
            return ice(seen, 559, 0.40)

        trunk(look, Bone(pose.hips, pose.turn * 0.7, pose.lean * 0.3), [-24, -10, 4], [22.0, 25.0, 24.0], [19.0, 22.0, 20.0], SKIRT, hem, nearer=3.0, torn=12.0, seed=11)
        return bone

    def pipes(self, look, bone, pose):
        """The ridge on his back."""
        for index, (f, r, u, high, thick) in enumerate(((-15, 0, 38, 36, 8.0), (-13, -15, 36, 34, 7.0), (-13, 15, 36, 30, 7.0), (-20, -7, 24, 30, 6.0), (-20, 8, 24, 27, 6.0))):
            root = bone.at([f, r, u])
            limb(look, [root, bone.at([f - high * 0.55, r * 1.7, u + high])], [thick, thick * 0.9, thick * 0.55, 0.6], PIPE + index, lambda seen, share, index=index: ice(seen, 561 + index, 0.42 + 0.3 * share), detail=(150, 60))
        burning_pipe(look, bone.at([(-14, 0, -4), (-28, 0, 4), (-32, 0, 16), (-33, 0, 34), (-25, 4, 48), (-18, 12, 60), (-18, 13, 76)]), -bone.axes[0], 5.0, pose)

    def arms(self, look, bone, pose):
        for index, side in SIDES:
            shoulder = bone.at([0, side * 28.0, 42])
            elbow, wrist = bend(shoulder, pose.hands[index], pose.elbows[index], 31.0, 30.0)
            limb(look, [shoulder, elbow], [12.0, 11.0, 10.0], ARM + index, lambda seen, share, index=index: frosted(seen, cloth(seen, 571 + index, "navy", middle=0.44), 0.30, 573))
            limb(look, [elbow, wrist], [11.0, 13.0, 12.0, 9.0], FOREARM + index, lambda seen, share, index=index: ice(seen, 575 + index, 0.50), nearer=0.4)
            top = Bone(shoulder, pose.turn + side * 0.3, pose.lean, side * 0.2)
            lump(look, top, np.array([0, side * 3.0, 5.0]), np.array([19.0, 18.0, 17.0]), SHOULDER + index * 7, lambda seen, around, up, index=index: ice(seen, 577 + index, 0.56), nearer=1.0, square=0.48)
            if not pose.lies:
                icicles(look, [elbow + [-4, 0, -8], elbow + [2, 0, -9], elbow + [6, 0, -8]], (10, 14, 8), ICE)
            if side > 0:
                self.anchor(look, wrist, unit(pose.claws[index]), pose)
            else:
                lump(look, Bone(wrist, 0), np.array([1.0, 0, -2.0]), np.array([10.0, 9.4, 9.4]), HAND + 1, lambda seen, around, up: ice(seen, 579, 0.48), nearer=0.8, square=0.6)

    def anchor(self, look, wrist, way, pose):
        metal = lambda seen, share: frosted(seen, iron(seen, 581, 0.42, 0.44), 0.16, 583)
        side = unit(np.cross(way, [0.0, 0.2, 1.0] if abs(way[2]) < 0.9 else [0.2, 1.0, 0.0]))
        foot = wrist + way * 28
        limb(look, [wrist - way * 10, foot], [3.8, 3.8, 5.0], EXTRA + 1, metal, nearer=1.6)
        limb(look, [wrist - way * 4 - side * 11, wrist - way * 4 + side * 11], [2.6, 2.6], EXTRA + 2, metal, nearer=1.8, detail=(90, 50))
        for turn in (1, -1):
            hook = [foot, foot + side * turn * 13 - way * 3, foot + side * turn * 22 - way * 13]
            limb(look, hook, [4.6, 4.2, 3.0], EXTRA + 3, metal, nearer=1.6, detail=(110, 60))
            limb(look, [hook[2] + side * turn * 4 + way * 4, hook[2] - side * turn * 6 - way * 6], [1.2, 5.0, 1.2], EXTRA + 4, metal, nearer=2.0, detail=(70, 60))

    def head(self, look, bone, pose):
        head = Bone(bone.at([17.0, 0, 52.0]), pose.turn + pose.look, pose.nod, pose.tilt)

        def block(seen, around, up):
            aside = np.abs(around)
            colours = ice(seen, 591, 0.60)
            window = np.sqrt((aside / 0.95) ** 2 + ((up - 0.02) / 0.66) ** 2)
            colours[seen.mask & (window < 1.0)] = RAMP["frost"][3]
            colours[seen.mask & (window < 0.86)] = RAMP["navy"][0]
            for a in (-0.38, 0.40):
                eye = ((around - a) / 0.20) ** 2 + ((up - 0.14) / 0.17) ** 2
                colours[seen.mask & (eye < 1.6)] = RAMP["frost"][0]
                if pose.heat > 0.05:
                    colours[seen.mask & (eye < 0.9)] = RAMP["ember"][4]
            beard = seen.mask & (aside < 0.6) & (up < -0.22) & (window < 0.95)
            colours[beard] = tones("frost", np.clip(0.4 + 0.3 * np.sin(around * 16), 0, 0.9))[beard]
            return colours

        lump(look, head, np.array([0, 0, 1.0]), np.array([13.0, 13.0, 14.0]), HEAD, block, nearer=2.0, square=0.62)


# ---- the drowned ------------------------------------------------------------------------------------

class Drowned(Large, Brute):
    """The diver who was sent down to the pumps. His brass helmet is as wide as he is, the lamp in it still
    burns, and the hoses that gave him air drag behind him like weed."""

    name = "drowned"
    about = "The boss of the flooded station. Raises both arms before it slams or sends a swell, and jumps out of the water."
    tiles = 1.6
    # With those of the pipe.
    colours = 36
    scale = 1.05

    def frames(self):
        def changed(pose):
            (forward, aside, up), (f, a, u) = pose.hands
            lifted = up > 80
            left = (forward, -aside, min(up, 96)) if lifted else (f, a, u - 4)
            claw = pose.claws[0] or (0.4, 0, -1)
            return replace(pose, hands=((forward, aside, min(up, 96) if lifted else up - 4), left), claws=(claw, (claw[0], -claw[1], claw[2])), spread=0.9)

        frames = poses(super().frames(), changed)
        frames["leap"] = Frames((replace(frames["leap"].poses[0], hips=(6, 0, 49)),), 0.0)
        frames.pop("rush")
        return frames

    def paint(self, look, pose):
        # Without the fire in the chest that the brute has.
        self.legs(look, pose)
        bone = self.chest(look, pose)
        self.pipes(look, bone, pose)
        self.arms(look, bone, pose)
        self.head(look, bone, pose)

    def legs(self, look, pose):
        hips = Bone(pose.hips, pose.turn * 0.4)
        for index, side in SIDES:
            forward, aside, lift, pitch = pose.feet[index]
            ankle = np.array([forward, side * (13.0 + aside), 9.0 + lift])
            hip = hips.at([0, side * 11.0, 0])
            knee, ankle = bend(hip, ankle, [1, side * 0.35, 0.1], 23.0, 21.0)
            limb(look, [hip, knee, ankle], [14.0, 14.5, 11.0, 12.0, 9.0], LEG + index, lambda seen, share, index=index: self.wet_canvas(seen, 601 + index, share * 0.5))
            foot = Bone(ankle, pose.turn * 0.4 + side * 0.12, pitch)
            lump(look, foot, np.array([4.0, 0, -2.0]), np.array([15.0, 10.0, 8.0]), BOOT + index, lambda seen, around, up, index=index: iron(seen, 605 + index, 0.5, 0.42), nearer=0.6, square=0.7)

    def wet_canvas(self, seen, seed, wet=0.0):
        """A diving dress, green from the water and black where it is wet."""
        colours = cloth(seen, seed, "leaf", middle=0.50 - 0.2 * np.asarray(wet))
        slime = seen.mask & (noise(seen.u / 4.5, seen.v / 9.0, seed + 2) + 0.4 * noise(seen.u / 1.6, seen.v / 3.0, seed + 3) > 0.62)
        colours[slime] = tones("teal", np.clip(0.55 + 0.7 * (seen.light - 0.5), 0.02, 0.95))[slime]
        return colours

    def chest(self, look, pose):
        bone = Bone(pose.hips, pose.turn, pose.lean, pose.tip)

        def dress(seen, angle, up):
            colours = self.wet_canvas(seen, 611, np.clip(0.8 - up / 30, 0, 1))
            belt = np.abs(up - 6) < 4.0
            colours[belt & seen.mask] = leather(seen, 613, 0.55)[belt & seen.mask]
            lead = belt & (np.abs(np.sin(angle * 3.5)) > 0.45)
            colours[lead & seen.mask] = iron(seen, 615, 0.1, 0.58)[lead & seen.mask]
            colours[seams(seen, belt.astype(int) + lead)] = INK
            return bloodied(seen, colours, 0.5 - (angle / 0.5) ** 2 - ((up - 22) / 10) ** 2, 617)

        # Swollen with water, widest at the belly.
        trunk(look, bone, [-8, 4, 16, 28, 38, 46], [23.0, 29.0, 31.0, 28.0, 25.0, 18.0], [20.0, 26.0, 28.0, 24.0, 19.0, 14.0], CHEST, dress)

        def collar(seen, angle, up):
            colours = tones("gold", np.clip(0.42 + 0.9 * (seen.light - 0.5), 0.02, 0.95))
            colours[(np.abs(np.sin(angle * 5)) < 0.16) & seen.mask & (up < 43)] = RAMP["line"][1]
            return colours

        trunk(look, bone, [38, 42, 47], [27.0, 24.0, 16.0], [22.0, 19.5, 14.0], EXTRA + 9, collar, nearer=1.0)
        return bone

    def pipes(self, look, bone, pose):
        """The hoses. They hang from the back of the helmet to the ground and trail there."""
        burning_pipe(look, bone.at([(-16, -2, -2), (-29, -2, 6), (-34, -2, 18), (-32, -2, 34), (-24, -5, 45), (-19, -20, 56), (-18, -23, 74)]), -bone.axes[0], 5.0, pose)
        if pose.lies:
            return
        x, y, _ = pose.hips
        for index, (side, far, thick) in enumerate(((1, 44, 4.4), (-1, 54, 4.0), (0.35, 34, 3.6))):
            root = bone.at([-13, side * 10, 58])
            sway = 6 * np.sin(pose.hips[1] + index * 2)
            points = [root, root + [-13, side * 7, 5], np.array([x - 30, y + side * 26 + sway, 34]), np.array([x - 28 - far * 0.3, y + side * 25, 5]), np.array([x - 24 - far * 0.55, y + side * 18 - sway, 3.5])]
            limb(look, points, [thick] * 6, PIPE + index,
                 lambda seen, share, index=index: np.where((seen.u % 5.0) < 1.6, INK, tones("scale" if index == 1 else "teal", np.clip(0.55 + 0.9 * (seen.light - 0.5), 0.02, 0.95))), detail=(420, 60))

    def arms(self, look, bone, pose):
        for index, side in SIDES:
            shoulder = bone.at([0, side * 25.0, 38])
            elbow, wrist = bend(shoulder, pose.hands[index], pose.elbows[index], 33.0, 32.0)
            limb(look, [shoulder, elbow], [12.0, 12.5, 10.5, 9.5], ARM + index, lambda seen, share, index=index: self.wet_canvas(seen, 621 + index, 0.2))
            limb(look, [elbow, wrist], [9.0, 10.5, 8.0, 6.4], FOREARM + index, lambda seen, share, index=index: bloodied(seen, skin(seen, 625 + index, 0.52), 0.1 - share, 627), nearer=0.4)
            cuff = wrist + (elbow - wrist) * 0.25
            limb(look, [cuff, cuff + (elbow - wrist) * 0.12], [9.4, 9.4], HAND + 4 + index, lambda seen, share: tones("gold", np.clip(0.4 + 0.9 * (seen.light - 0.5), 0.02, 0.95)), nearer=1.0, ends=(0.2, 0.2), detail=(70, 70))
            lump(look, Bone(wrist, 0), np.array([1.0, 0, -2.0]), np.array([8.6, 8.4, 8.0]), HAND + index, lambda seen, around, up, index=index: skin(seen, 629 + index, 0.50), nearer=0.8)
            way = pose.claws[index]
            claws(look, wrist + unit(way) * 5, way, pose.spread, HAND + 2 + index * 5, length=18.0, count=4, thick=2.4)
            if not pose.lies:
                # Weed hangs from him.
                for far, long in ((0.2, 15), (0.55, 20), (0.85, 12)):
                    root = shoulder + (elbow - shoulder) * far + [0, 0, -8]
                    limb(look, [root, root + [-1, side * 1.5, -long * 0.6], root + [1, 0, -long]], [1.8, 1.6, 0.7], EXTRA + 14 + index,
                         lambda seen, share: tones("leaf", np.clip(0.42 + 0.6 * (seen.light - 0.5), 0.02, 0.95)), nearer=1.0, detail=(70, 36))

    def head(self, look, bone, pose):
        head = Bone(bone.at([8.0, 0, 62.0]), pose.turn + pose.look * 0.6, pose.nod * 0.6, pose.tilt)

        def helmet(seen, around, up):
            aside = np.abs(around)
            value = 0.46 + 1.05 * (seen.light - 0.5) + 0.05 * noise(seen.u / 3, seen.v / 3, 631)
            colours = tones("gold", np.clip(value, 0.02, 0.98))
            green = seen.mask & (noise(seen.u / 5, seen.v / 7, 633) - 0.5 * up > 0.62)
            colours[green] = tones("leaf", np.clip(value, 0.02, 0.95))[green]
            for middle, wide in ((0.0, 0.66), (1.55, 0.34), (-1.55, 0.34)):
                far = np.sqrt(((around - middle) * np.cos(np.arcsin(np.clip(up, -0.99, 0.99))) / wide) ** 2 + ((up - 0.04) / (wide * 0.92)) ** 2)
                colours[seen.mask & (far < 1.22)] = INK
                rim = seen.mask & (far < 1.12) & (far > 0.80)
                colours[rim] = tones("gold", np.clip(value + 0.22, 0.02, 0.98))[rim]
                glass = seen.mask & (far <= 0.80)
                colours[glass] = BLACK
                if pose.heat > 0.05:
                    lit = glass & (far < 0.35 + 0.45 * min(pose.heat, 1.0))
                    colours[lit] = tones("ember", np.clip(0.95 * min(pose.heat + 0.25, 1.1) - 0.6 * far + 0.1, 0.02, 0.98))[lit]
                colours[glass & (np.abs(((around - middle) * 8 / wide) % 4 - 2) < 0.38)] = RAMP["gold"][0]
            colours[seen.mask & (np.abs(up + 0.80) < 0.05)] = INK
            return colours

        lump(look, head, np.array([0, 0, 4.0]), np.array([21.0, 21.0, 21.5]), HEAD, helmet, nearer=2.0)
        limb(look, [head.at([0, 0, 24]), head.at([0, 0, 30])], [5.0, 6.0], HEAD + 30, lambda seen, share: tones("gold", np.clip(0.45 + 0.9 * (seen.light - 0.5), 0.02, 0.95)), nearer=2.2, detail=(60, 60))
        if not pose.lies and look.view < 3 and pose.heat > 0.2:
            x, y, _ = on_screen(look.view, head.at([21, 0, 2]))
            lit_by_fire(look.figure, x, y + 20, 14 + 8 * pose.heat, 0.45)


# ---- the stalker ------------------------------------------------------------------------------------

class Stalker(Crawler):
    """What the woods have made of a deer and of the hunter who followed it: four long legs, a hide like
    birch bark, and branches on its head that look like all the others as long as it stands still."""

    name = "stalker"
    about = "Stands among the trees and circles while one looks at it. Rears up before it jumps."
    tiles = 2.0
    HIPS = 40.0

    def frames(self):
        def changed(pose):
            low = pose.hips[2] < 11 and pose.lean > 1.25
            x, y, z = pose.hips
            up = 10 if low else self.HIPS - 12
            hands = tuple((f - 4, side * 0.62, h) for f, side, h in pose.hands)
            return replace(pose, hips=(x - 2, y, z + up), lean=1.52 if low else min(pose.lean + 0.18, 1.45), hands=hands, elbows=((-0.8, 0.25, 0.4), (-0.8, -0.25, 0.4)), claws=((0.7, 0.1, -0.8), (0.7, -0.1, -0.8)), tilt=pose.tilt * 0.3)

        frames = super().frames()
        # Only the crawler gets on somebody's back.
        del frames["cling"]
        return poses(frames, changed)

    def bark(self, seen, seed, pose, middle=0.62):
        value = middle + 0.75 * (seen.light - 0.5) + 0.07 * noise(seen.u / 3, seen.v / 3, seed)
        colours = tones("dead", np.clip(value, 0.02, 0.97))
        scar = seen.mask & (noise(seen.v / 5.5, seen.u / 1.5, seed + 1) > 0.50)
        colours[scar] = RAMP["dark"][1]
        return frosted(seen, colours, 0.20 + pose.snow, seed + 2)

    def remains(self, look, bone, pose):
        """The hind legs."""
        x, y, z = pose.hips
        stride = pose.hands
        for index, side in SIDES:
            hip = bone.at([0, side * 6.5, 0])
            # Each goes with the front leg of the other side.
            forward = stride[1 - index][0] - 34
            lift = stride[1 - index][2] if stride[1 - index][2] < 20 else 3
            foot = np.array([x - 7 + forward * 0.8 if abs(forward) < 20 else x - 16, y + side * 9.0, max(3.0, lift) + max(0.0, z - self.HIPS - 4)])
            knee, foot = bend(hip, foot, [-1, side * 0.2, 0.1], 24.0, 27.0)
            limb(look, [hip, knee], [7.4, 6.2, 4.0], LEG + index, lambda seen, share, index=index: self.bark(seen, 651 + index, pose, 0.50))
            limb(look, [knee, foot], [3.6, 2.8, 2.4, 3.2], BOOT + index, lambda seen, share, index=index: self.bark(seen, 653 + index, pose, 0.44))

    def coat(self, look, bone, pose):
        trunk(look, bone, [-8, 0, 12, 24, 33, 38], [7.0, 9.0, 8.4, 10.5, 9.0, 5.0], [6.0, 9.0, 8.6, 12.0, 9.0, 5.0], CHEST, lambda seen, angle, up: self.ribs(seen, angle, up, pose))

    def ribs(self, seen, angle, up, pose):
        colours = self.bark(seen, 661, pose)
        gap = seen.mask & (np.abs(angle) > 0.5) & (np.abs(angle) < 2.2) & (up > 9) & (up < 29) & ((up + 2 * np.cos(angle * 2)) % 5.0 < 1.7)
        colours[gap] = RAMP["gore"][1]
        return colours

    def arms(self, look, bone, pose):
        for index, side in SIDES:
            shoulder = bone.at([0, side * 8.0, 29])
            elbow, wrist = bend(shoulder, pose.hands[index], pose.elbows[index], 25.0, 29.0)
            limb(look, [shoulder, elbow], [6.4, 5.2, 3.8], ARM + index, lambda seen, share, index=index: self.bark(seen, 671 + index, pose, 0.56))
            limb(look, [elbow, wrist], [3.4, 2.8, 2.4, 3.0], FOREARM + index, lambda seen, share, index=index: bloodied(seen, self.bark(seen, 673 + index, pose, 0.48), (share - 0.7) * 3, 675), nearer=0.4)
            claws(look, wrist, pose.claws[index], 0.5, HAND + index, length=10.0, count=2, thick=1.7)

    def head(self, look, bone, pose):
        neck = bone.at([0, 0, 34])
        ahead = np.array([np.cos(pose.turn), np.sin(pose.turn), 0])
        top = neck + ahead * 11 + np.array([0, 0, 17.0])
        limb(look, [bone.at([0, 0, 28]), neck + ahead * 4 + [0, 0, 5], top], [6.4, 5.0, 4.2], EXTRA + 6, lambda seen, share: self.bark(seen, 681, pose, 0.54))
        head = Bone(top, pose.turn + pose.look, 0.45 + pose.nod * 0.6, pose.tilt)

        def skull(seen, around, up):
            aside = np.abs(around)
            colours = tones("dead", np.clip(0.72 + 0.7 * (seen.light - 0.5), 0.02, 0.98))
            socket = ((aside - 0.85) / 0.38) ** 2 + ((up - 0.30) / 0.30) ** 2
            colours[seen.mask & (socket < 1.3)] = BLACK
            if pose.heat > 0.05:
                colours[seen.mask & (socket < 0.45)] = RAMP["ember"][3]
            colours[seen.mask & (aside < 0.22) & (np.abs(up + 0.10) < 0.16)] = BLACK
            return bloodied(seen, colours, -0.45 - up, 683)

        lump(look, head, np.array([4.0, 0, 0]), np.array([12.5, 5.8, 6.4]), HEAD, skull, nearer=2.0)
        jaw = Bone(head.at([3.0, 0, -4.0]), pose.turn + pose.look, 0.45 + pose.nod * 0.6 + 0.35 * pose.jaw, pose.tilt)
        lump(look, jaw, np.array([4.0, 0, -1.5]), np.array([8.5, 3.6, 2.4]), HEAD + 31, lambda seen, around, up: bloodied(seen, tones("dead", np.clip(0.55 + 0.7 * (seen.light - 0.5), 0.02, 0.95)), up, 685), nearer=1.6)

        def twig(seen, share):
            value = 0.46 + 0.8 * (seen.light - 0.5)
            return frosted(seen, tones("timber", np.clip(value, 0.02, 0.95)), 0.30 + pose.snow, 687)

        for index, side in SIDES:
            root = head.at([-3, side * 4.0, 5.0])
            crown = [root, root + [-5, side * 9, 11], root + [-3, side * 17, 26], root + [2, side * 15, 38]]
            limb(look, crown, [2.4, 2.2, 1.8, 0.9], PIPE + 6 + index, twig, nearer=1.5, detail=(130, 44))
            for start, way in ((1, [9, 3, 11]), (2, [-6, 8, 11]), (2, [9, -2, 9]), (1, [-7, 7, 5])):
                fork = np.asarray(crown[start])
                limb(look, [fork, fork + np.array(way) * [1, side, 1]], [1.7, 1.3, 0.7], PIPE + 6 + index, twig, nearer=1.5, detail=(56, 36))
