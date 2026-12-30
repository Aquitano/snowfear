"""What lives in the works and in the waste, and the big ones there: the smelter, the stargazer, the stoker
and the drifter. Places are as in creatures.py."""
from dataclasses import replace

import numpy as np

from body import bend, seams, unit
from colours import BLACK, INK, RAMP
from creatures import ARM, BOOT, CHEST, EXTRA, FOREARM, HAND, HEAD, LEG, PIPE, RIGHT, SHOULDER, SIDES, SKIRT, Brute, Frames, Shooter, Walker, burning_pipe, claws
from flesh import Bone, cloth, ember_glow, frosted, iron, leather, limb, lit_by_fire, lump, skin, trunk
from kit import noise, on_screen, tones


# ---- the smelter --------------------------------------------------------------------------------------

class Smelter(Brute):
    """A cupola furnace that has got up: a bricked barrel in iron hoops, the tap hole glowing in its belly,
    a chimney where a head would be, and a ladle on each arm that it pours from."""

    name = "smelter"
    about = "The boss of the foundry, a furnace on two legs. Lifts both ladles before it pours or slams, and runs with its mouth ahead."
    tiles = 2.2
    HOLE = 22.0

    def frames(self):
        both = lambda pose, hands, ways: replace(pose, hands=hands, claws=ways)
        frames = super().frames()
        hang = ((0.35, 0.0, -1), (0.35, 0.0, -1))
        up, out = ((0.2, 0.0, 1), (0.2, 0.0, 1)), ((1, 0.0, -0.25), (1, 0.0, -0.25))
        named = {
            "idle": [(((18, 47, 36), (18, -47, 36)), hang)] * 4,
            "walk": [(((18 - 8 * np.cos(2 * np.pi * s / 6), 47, 36), (18 + 8 * np.cos(2 * np.pi * s / 6), -47, 36)), hang) for s in range(6)],
            "wind": [(((14, 44, 84), (14, -44, 84)), up), (((6, 38, 100), (6, -38, 100)), up)],
            "attack": [(((48, 26, 50), (48, -26, 50)), out), (((46, 24, 26), (46, -24, 26)), ((0.7, 0, -0.7),) * 2)],
            "rush": [(((-8, 48, 42), (-8, -48, 42)), ((-0.8, 0.2, -0.4), (-0.8, -0.2, -0.4)))] * 4,
            "leap": [(((20, 40, 92), (20, -40, 92)), up)],
            "hit": [(((10, 50, 44), (10, -50, 44)), hang)],
            "reel": [(((4, 52, 30), (4, -52, 34)), hang), (((22, 46, 24), (22, -46, 28)), hang)],
            "die": [(((2, 50, 76), (2, -50, 76)), up), (((24, 40, 18), (24, -40, 18)), out), (((4, 46, 60), (4, -46, 44)), hang)],
            "dead": [(((-4, 48, 54), (-4, -46, 46)), hang)],
        }
        done = {}
        for name, pictures in frames.items():
            poses = [both(pose, *held) for pose, held in zip(pictures.poses, named[name])]
            if name == "reel":
                # It has cracked, and everything glows through.
                poses = [replace(pose, heat=1.5) for pose in poses]
            done[name] = Frames(tuple(poses), pictures.seconds, pictures.loops)
        return done

    def chest(self, look, pose):
        bone = Bone(pose.hips, pose.turn, pose.lean * 0.8, pose.tip)
        heat = pose.heat

        def barrel(seen, angle, up):
            # Bricks, with hoops of iron around them.
            row = np.floor(up / 5.0)
            stone = np.floor(angle * 5 + 0.5 * (row % 2)) + 40 * row
            value = 0.44 + 0.7 * (seen.light - 0.52) + 0.10 * noise(stone * 3.1, stone * 1.7, 701) + 0.05 * noise(seen.u / 2, seen.v / 2, 702)
            colours = tones("scale", np.clip(value - 0.06, 0.02, 0.95))
            colours[seams(seen, stone.astype(int))] = RAMP["burnt"][0]
            sooty = seen.mask & (up + 5 * noise(seen.u / 5, 0 * up, 703) > 47)
            colours[sooty] = tones("dark", np.clip(value, 0.02, 0.95))[sooty]
            for at in (-2.0, 11.0, 38.0, 53.0):
                hoop = seen.mask & (np.abs(up - at) < 2.1)
                colours[hoop] = iron(seen, 704, 0.22, 0.56)[hoop]
                colours[hoop & (np.abs(np.sin(angle * 6)) < 0.16)] = RAMP["iron"][4]
                colours[seams(seen, hoop.astype(int))] = INK
            # Where it is hot the joints glow, all of them once it has cracked.
            glows = seams(seen, stone.astype(int)) & (noise(seen.u / 7, seen.v / 7, 705) > 1.25 - heat)
            colours[glows] = RAMP["ember"][2 if heat > 1.1 else 1]
            if heat > 1.4:
                crack = seen.mask & (np.abs(angle + 0.55 * np.sin(up / 5.0) + 0.2 * np.sin(up / 1.9)) < 0.13) & (up > 5)
                colours[crack] = RAMP["ember"][4]
            colours = frosted(seen, colours, 0.10 + pose.snow, 706)
            return self.mouth(seen, colours, angle, up, heat)

        trunk(look, bone, [-8, 2, 16, 34, 48, 58, 63], [21.0, 28.0, 32.0, 32.0, 28.0, 20.0, 15.0], [18.0, 25.0, 29.0, 29.0, 25.0, 18.0, 14.0], CHEST, barrel)
        return bone

    def mouth(self, seen, colours, angle, up, heat):
        """An arch, with the fire behind it and slag that has run out of it over the bricks."""
        across, high = angle * 29 / 14.5, (up - self.HOLE + 3) / 13.0
        inside = seen.mask & (np.abs(across) < 1) & (high > -0.75) & (across**2 + np.clip(high, 0, 9) ** 2 < 1)
        frame = seen.mask & (np.abs(across) < 1.28) & (high > -1.0) & (across**2 / 1.6 + np.clip(high, 0, 9) ** 2 / 1.5 < 1)
        colours[frame] = iron(seen, 711, 0.2, 0.58)[frame]
        colours[inside] = ember_glow(seen, 0.25 + 0.75 * heat - 0.45 * (across**2 + 0.5 * high**2), 712)[inside] if heat > 0.05 else BLACK
        colours[seams(seen, frame.astype(int) + inside)] = BLACK
        teeth = inside & (((angle * 29 + 2.5) % 7.5) < 2.2)
        colours[teeth] = RAMP["iron"][1]
        runs = seen.mask & (high < -0.75) & (np.abs(across) < 0.85) & (up > -4 + 6 * np.abs(np.sin(angle * 11)))
        colours[runs] = (ember_glow(seen, 0.35 + 0.35 * heat + 0.02 * (up - 10), 713) if heat > 0.2 else tones("iron", np.clip(0.2 + 0 * up, 0, 1)))[runs]
        return colours

    def pipes(self, look, bone, pose):
        # A blast pipe around its back, down on one side.
        line = [bone.at(at) for at in ((-22, 20, 12), (-31, 14, 26), (-32, 0, 34), (-30, -14, 40), (-20, -22, 50))]
        limb(look, line, [4.6, 4.8, 4.8, 4.8, 4.4], PIPE, lambda seen, share: self.sooty(seen, share, pose), detail=(200, 110))
        burning_pipe(look, bone.at([(-18, 2, -2), (-31, 2, 8), (-35, 2, 20), (-34, 2, 38), (-27, 5, 52), (-22, 20, 60), (-21, 24, 74)]), -bone.axes[0], 5.2, pose)

    def arms(self, look, bone, pose):
        for index, side in SIDES:
            shoulder = bone.at([0, side * 30.0, 44])
            elbow, wrist = bend(shoulder, pose.hands[index], pose.elbows[index], 29.0, 28.0)
            rod = lambda seen, share, index=index: frosted(seen, iron(seen, 721 + index, 0.35, 0.44), 0.10 + pose.snow, 723)
            limb(look, [shoulder, elbow], [8.0, 7.0, 6.6], ARM + index, rod)
            limb(look, [elbow, wrist], [6.0, 6.6, 6.0], FOREARM + index, rod, nearer=0.4)
            lump(look, Bone(elbow), np.zeros(3), np.array([8.6, 8.6, 8.6]), EXTRA + 7 + index, lambda seen, around, up: iron(seen, 725, 0.5, 0.40), nearer=0.8)
            lump(look, Bone(shoulder, pose.turn, pose.lean), np.array([0, side * 1.0, 1.0]), np.array([12.5, 11.0, 12.0]), SHOULDER + index,
                 lambda seen, around, up: frosted(seen, iron(seen, 726, 0.4, 0.46), 0.34 + pose.snow, 727), nearer=1.0, square=0.8)
            self.ladle(look, wrist, unit(pose.claws[index]), pose, index)

    def ladle(self, look, wrist, way, pose, index):
        """A bucket of iron, white hot at its brim."""
        side = unit(np.cross(way, [0.0, 0.2, 1.0] if abs(way[2]) < 0.9 else [0.2, 1.0, 0.0]))
        cup = Bone(wrist + way * 10)
        cup.axes = np.stack([side, np.cross(way, side), way])

        def pot(seen, angle, up):
            colours = iron(seen, 731, 0.30, 0.44)
            colours[seen.mask & (np.abs(up + 5) < 1.4)] = INK
            brim = seen.mask & (up > 4.5)
            if pose.heat > 0.2:
                colours[brim] = ember_glow(seen, 0.35 + 0.35 * pose.heat + 0.05 * (up - 6), 732)[brim]
            return colours

        trunk(look, cup, [-11, -8, 2, 10], [6.0, 10.5, 12.5, 13.5], [6.0, 10.5, 12.5, 13.5], HAND + index * 2, pot, nearer=1.2)
        fire = lambda seen, around, up: ember_glow(seen, 0.35 + 0.5 * pose.heat, 733) if pose.heat > 0.2 else tones("iron", 0.15 + 0 * up)
        lump(look, cup, np.array([0, 0, 9.5]), np.array([11.5, 11.5, 3.0]), HAND + index * 2 + 1, fire, nearer=1.6)

    def head(self, look, bone, pose):
        """Its chimney, with a cowl. It has no face, only two peepholes under the rim."""
        base, top = bone.at([0, 0, 58]), bone.at([-3, 0, 84])

        def stack(seen, share):
            colours = iron(seen, 741, 0.42, 0.46)
            colours[seen.mask & (np.abs(share - 0.55) < 0.035)] = INK
            if pose.heat > 0.8:
                hot = seen.mask & (share > 1.12 - 0.12 * pose.heat)
                colours[hot] = ember_glow(seen, 0 * share + 0.45, 742)[hot]
            return frosted(seen, colours, 0.10 + pose.snow, 743)

        limb(look, [base, top], [12.0, 10.0, 9.4, 9.4], HEAD, stack, nearer=1.0, ends=(0.2, 0.2))
        cowl = Bone(top, pose.turn, pose.lean * 0.8, pose.tip)
        trunk(look, cowl, [-2, 1, 5], [13.5, 13.5, 11.0], [13.5, 13.5, 11.0], HEAD + 6, lambda seen, angle, up: frosted(seen, iron(seen, 744, 0.3, 0.52), 0.24 + pose.snow, 745), nearer=1.5)
        if pose.heat > 0.2:
            for aside in (-0.42, 0.42):
                eye = bone.at([12.0 * np.cos(aside), 12.0 * np.sin(aside), 65])
                lump(look, Bone(eye), np.zeros(3), np.array([2.6, 2.6, 2.2]), HEAD + 7, lambda seen, around, up: tones("ember", np.clip(0.8 + 0 * up, 0, 1)), nearer=2.5)


# ---- the stargazer ------------------------------------------------------------------------------------

class Stargazer(Walker):
    """An astronomer as tall as a door, in a gown of frost, whose head is the brass tube of a telescope with
    one cold eye. Rings of an armillary sphere turn around it, and its long arms point at the sky."""

    name = "stargazer"
    about = "The boss of the observatory. Raises both arms to the sky before stars fall, and lowers its tube before the beam."
    tiles = 2.2
    # With those of the pipe.
    colours = 36
    arm, forearm = 34.0, 36.0
    TALL = 16.0

    def frames(self):
        raised = lambda pose, more=self.TALL: replace(pose, hips=(pose.hips[0], pose.hips[1], pose.hips[2] + more))
        frames = super().frames()
        named = {}
        for name, pictures in frames.items():
            if name == "waiting":
                continue
            poses = [pose if pose.lies else raised(replace(pose, tilt=pose.tilt * 0.3, spread=0.35), 6 if name == "die" else self.TALL) for pose in pictures.poses]
            named[name] = [poses, pictures.seconds, pictures.loops]
        base = named["idle"][0][0]
        idle = replace(base, hands=((12, 22, 44), (10, -22, 40)), nod=-0.12, lean=0.04)
        named["idle"][0] = [idle, replace(idle, hips=(0, 0, 61), nod=-0.18), replace(idle, look=0.35, nod=-0.30), replace(idle, look=0.35, nod=-0.26, hips=(0, 0, 61))]
        named["walk"][0] = [replace(pose, lean=0.10, nod=-0.10, hands=((12, 22, 46 + 3 * np.cos(n)), (12, -22, 44 - 3 * np.cos(n)))) for n, pose in enumerate(named["walk"][0])]
        calls = replace(idle, hips=(-1, 0, 62), lean=-0.10, hands=((8, 34, 118), (8, -34, 118)), elbows=((0, 1, -0.4), (0, -1, -0.4)), claws=((0.2, 0.1, 1), (0.2, -0.1, 1)), nod=-0.70, heat=1.0)
        named["wind"][0] = [calls, replace(calls, hips=(-2, 0, 64), hands=((4, 26, 126), (4, -26, 126)), nod=-0.80, heat=1.25)]
        shines = replace(idle, hips=(2, 0, 60), lean=0.16, hands=((-10, 36, 66), (-10, -36, 66)), claws=((-0.4, 0.8, 0.2), (-0.4, -0.8, 0.2)), nod=0.02, heat=1.3)
        named["attack"][0] = [shines, replace(shines, hips=(0, 0, 60), heat=1.0)]
        named["leap"][0] = [replace(pose, hips=(4, 0, 54), hands=((30, 20, 70), (28, -20, 66)), nod=-0.1) for pose in named["leap"][0]]
        named["reel"][0] = [replace(pose, hands=((10, 30, 34), (4, -30, 30)), nod=0.7, heat=0.3) for pose in named["reel"][0]]
        return {name: Frames(tuple(poses), seconds, loops) for name, (poses, seconds, loops) in named.items()}

    def legs(self, look, pose):
        """Nothing but the hem of the gown, down to the snow."""
        hips = Bone(pose.hips, pose.turn * 0.4)
        for index, side in SIDES:
            forward, aside, lift, pitch = pose.feet[index]
            ankle = np.array([forward, side * (7.0 + aside), 5.0 + lift])
            hip = hips.at([0, side * 5.0, 0])
            knee, ankle = bend(hip, ankle, [1, side * 0.2, 0.1], 29.0, 29.0)
            limb(look, [hip, knee, ankle], [5.0, 4.2, 3.6, 3.4], LEG + index, lambda seen, share: cloth(seen, 751, "navy", middle=0.35))
            lump(look, Bone(ankle, pose.turn * 0.4), np.array([3.0, 0, -2.0]), np.array([8.0, 4.2, 3.6]), BOOT + index, lambda seen, around, up: leather(seen, 752, 0.34))

    def chest(self, look, pose):
        bone = Bone(pose.hips, pose.turn, pose.lean, pose.tip)

        def gown(seen, angle, up):
            colours = cloth(seen, 761, "navy", fold=0.4 * np.cos(angle * 6), middle=0.50)
            # Stars sewn on it, and a brass clasp all the way down.
            star = seen.mask & (noise(np.floor(angle * 7) * 3.7, np.floor(up / 3.4) * 5.1, 762) > 0.62) & (np.abs((angle * 7) % 1 - 0.5) < 0.20) & (np.abs((up / 3.4) % 1 - 0.5) < 0.26)
            colours[star] = RAMP["frost"][3]
            clasp = seen.mask & (np.abs(angle) < 0.10)
            colours[clasp] = tones("gold", np.clip(0.5 + 0.6 * (seen.light - 0.5), 0, 0.99))[clasp]
            return frosted(seen, colours, 0.24 + pose.snow, 763)

        trunk(look, bone, [-4, 8, 22, 34, 41, 44], [9.5, 9.0, 11.0, 15.5, 12.0, 6.0], [7.5, 7.2, 8.2, 9.0, 7.5, 5.0], CHEST, gown)
        trunk(look, Bone(pose.hips, pose.turn * 0.7, pose.lean * 0.3), [-46 if not pose.lies else -36, -22, 2], [23.0, 15.0, 10.0], [21.0, 13.5, 8.6], SKIRT, gown, nearer=2.5, torn=13.0, seed=5)

        def collar(seen, angle, up):
            seen.mask &= np.abs(angle) > 0.7
            return frosted(seen, cloth(seen, 765, "wine", middle=0.5), 0.35 + pose.snow, 766)

        trunk(look, bone, [36, 44, 52], [12.0, 14.0, 17.0], [8.0, 11.0, 13.0], SKIRT + 40, collar, nearer=0.5)
        return bone

    def pipes(self, look, bone, pose):
        burning_pipe(look, bone.at([(-4, 0, 0), (-9, 0, 6), (-10, 0, 20), (-12, 0, 36), (-15, 3, 46), (-15, 13, 54), (-15, 14, 63)]), -bone.axes[0], 4.0, pose)

    def arms(self, look, bone, pose):
        for index, side in SIDES:
            shoulder = bone.at([0, side * 14.0, 37])
            elbow, wrist = bend(shoulder, pose.hands[index], pose.elbows[index], self.arm, self.forearm)
            sleeve = lambda seen, share, index=index: frosted(seen, cloth(seen, 771 + index, "navy", middle=0.52), 0.24 + pose.snow, 773)
            limb(look, [shoulder, elbow], [5.4, 5.0, 4.8], ARM + index, sleeve)
            limb(look, [elbow, elbow + (wrist - elbow) * 0.75], [4.8, 6.0, 8.0], FOREARM + index, sleeve, nearer=0.3, ends=(1.0, 0.2))
            limb(look, [elbow + (wrist - elbow) * 0.7, wrist], [3.0, 2.6], EXTRA + index, lambda seen, share: skin(seen, 775, 0.56), nearer=0.2)
            claws(look, wrist, pose.claws[index] if pose.claws[index] is not None else wrist - elbow, pose.spread, HAND + index, length=17.0, thick=1.4)

    def head(self, look, bone, pose):
        neck, top = bone.at([0, 0, 42]), bone.at([2, 0, 54])
        limb(look, [neck, top], [4.4, 3.8], EXTRA + 2, lambda seen, share: iron(seen, 781, 0.2, 0.4))
        head = Bone(top, pose.turn + pose.look, pose.nod, pose.tilt)
        cold = pose.heat

        def brass(seen, share):
            colours = tones("gold", np.clip(0.46 + 0.85 * (seen.light - 0.52), 0.02, 0.99))
            for at in (0.16, 0.42, 0.72, 0.94):
                band = seen.mask & (np.abs(share - at) < 0.030)
                colours[band] = RAMP["gold"][0]
            return frosted(seen, colours, 0.14 + pose.snow, 782)

        limb(look, [head.at([-17, 0, 4]), head.at([4, 0, 6]), head.at([30, 0, 8])], [5.6, 6.4, 7.6, 8.4, 10.4], HEAD, brass, nearer=2.0, ends=(0.4, 0.15))
        lens = Bone(head.at([30.5, 0, 8]))
        lens.axes = head.axes
        bright = np.clip(0.45 + 0.45 * cold, 0.1, 0.99) if cold > 0.05 else 0.08
        lump(look, lens, np.zeros(3), np.array([3.4, 8.8, 8.8]), HEAD + 6, lambda seen, around, up: tones("frost", np.clip(bright + 0.25 * noise(around * 3, up * 3, 783), 0, 0.99)), nearer=3.0)
        # Three rings around it, each in a plane of its own.
        if not pose.lies:
            for number, (tilt, wide) in enumerate(((0.35, 25.0), (1.25, 22.0), (-0.75, 28.0))):
                along = np.linspace(-np.pi, np.pi, 41)
                spin = pose.hips[2] * 0.12 + pose.look
                circle = [head.at([wide * np.cos(a) * np.cos(tilt + 0.1 * spin), wide * np.sin(a), 6 + wide * np.cos(a) * np.sin(tilt + 0.1 * spin)]) for a in along]
                limb(look, circle, [1.5, 1.5], HEAD + 7 + number, lambda seen, share: tones("gold", np.clip(0.62 + 0.8 * (seen.light - 0.5), 0.05, 0.99)), nearer=0.5, detail=(420, 40))

    def paint(self, look, pose):
        self.legs(look, pose)
        bone = self.chest(look, pose)
        self.pipes(look, bone, pose)
        self.arms(look, bone, pose)
        self.head(look, bone, pose)


# ---- the stoker ---------------------------------------------------------------------------------------

class Stoker(Walker):
    """Bent under a basket of glowing coal that is chained to its back, with a shovel. The fire shows
    through the basket, so that one knows what is going to happen to it."""

    name = "stoker"
    about = "Lives in the works. Carries a fire basket on its back that bursts when it falls."
    coat, trousers = "apron", "dark"
    wide = 1.12

    def frames(self):
        frames = super().frames()
        frames.pop("waiting")
        bends = lambda pose: pose if pose.lies else replace(pose, lean=pose.lean + 0.30, hips=(pose.hips[0] - 3, pose.hips[1], pose.hips[2] - 3), heat=max(pose.heat, 0.7) if pose.heat > 0 else 0.0)
        return {name: Frames(tuple(bends(pose) for pose in pictures.poses), pictures.seconds, pictures.loops) for name, pictures in frames.items()}

    def burnt_through(self, seen, colours, angle, up, heat):
        apron = seen.mask & (np.abs(angle) < 1.0)
        colours[apron] = leather(seen, 801, 0.56)[apron]
        colours[seams(seen, apron.astype(int))] = INK
        return colours

    def pipes(self, look, bone, pose):
        basket = Bone(bone.at([-17, 0, 28]))
        basket.axes = bone.axes
        heat = pose.heat

        def coal(seen, around, up):
            colours = ember_glow(seen, 0.20 + 0.62 * heat + 0.3 * noise(seen.u / 2.6, seen.v / 2.6, 811), 812) if heat > 0.05 else tones("dark", np.clip(0.3 + 0.6 * (seen.light - 0.5), 0, 1))
            lumps = noise(seen.u / 2.2, seen.v / 2.2, 813) > 0.30
            colours[lumps] = RAMP["burnt"][0]
            return colours

        def cage(seen, angle, up):
            bars = (((angle * 13) % 6.8) < 2.0) | (np.abs(up + 12) < 1.6) | (np.abs(up - 2) < 1.4) | (up > 13)
            seen.mask &= bars
            return iron(seen, 814, 0.35, 0.42)

        lump(look, basket, np.array([0, 0, 6.0]), np.array([13.0, 16.0, 19.0]), PIPE, coal, square=0.8)
        trunk(look, basket, [-15, -6, 6, 16], [11.0, 15.5, 18.0, 19.0], [9.0, 12.5, 14.5, 15.5], PIPE + 1, cage, nearer=0.8)
        for index, side in SIDES:
            chain = [bone.at([-8, side * 11, 38]), bone.at([4, side * 11, 41]), bone.at([9, side * 7, 28]), bone.at([4, side * 11, 12])]
            limb(look, chain, [1.7, 1.7], EXTRA + 3 + index, lambda seen, share: tones("iron", np.clip(0.55 + 0.5 * np.sin(seen.u * 1.9), 0, 0.99)), nearer=2.0, detail=(160, 40))

    def arms(self, look, bone, pose):
        super().arms(look, bone, pose)
        # A shovel in its right hand.
        shoulder = bone.at([0, 14.5 * self.wide, 34])
        elbow, wrist = bend(shoulder, pose.hands[RIGHT], pose.elbows[RIGHT], self.arm, self.forearm)
        way = unit(pose.claws[RIGHT] if pose.claws[RIGHT] is not None else np.array([0.75, 0.15, -0.45]))
        limb(look, [wrist - way * 18, wrist + way * 20], [1.8, 1.8], EXTRA + 6, lambda seen, share: tones("wood", np.clip(0.5 + 0.8 * (seen.light - 0.5), 0, 0.99)), nearer=2.0)
        blade = Bone(wrist + way * 26)
        side = unit(np.cross(way, [0.0, 0.2, 1.0] if abs(way[2]) < 0.9 else [0.2, 1.0, 0.0]))
        blade.axes = np.stack([np.cross(way, side), side, way])
        lump(look, blade, np.zeros(3), np.array([2.4, 7.5, 9.0]), EXTRA + 7, lambda seen, around, up: iron(seen, 821, 0.35, 0.56), nearer=2.4, square=0.6)

    def skull(self, look, head, pose):
        """A leather hood with a glass in it, lit from behind."""
        def hood(seen, around, up):
            colours = leather(seen, 831, 0.42)
            colours[seams(seen, (np.abs(around) > 1.3).astype(int))] = INK
            return frosted(seen, colours, 0.12 + pose.snow, 832)

        lump(look, head, np.array([0, 0, 0.0]), np.array([9.6, 9.0, 11.5]), HEAD, hood, nearer=1.5, square=0.9)
        glass = tones("ember", np.array([[0.75 if pose.heat > 0.1 else 0.0]]))[0, 0]
        pane = Bone(head.at([8.6, 0, 1.5]))
        pane.axes = head.axes
        lump(look, pane, np.zeros(3), np.array([2.4, 6.4, 3.0]), JAW_GLASS, lambda seen, around, up: np.where(seen.mask, glass, BLACK), nearer=2.5, square=0.6)

    def paint(self, look, pose):
        self.legs(look, pose)
        bone = self.chest(look, pose)
        self.pipes(look, bone, pose)
        self.arms(look, bone, pose)
        x, y, _ = on_screen(look.view, bone.at([-17.0, 0, 38]))
        if pose.heat > 0.2:
            lit_by_fire(look.figure, x, y, 15 + 13 * pose.heat, 0.45 + 0.25 * pose.heat)
        self.head(look, bone, pose)


JAW_GLASS = HEAD + 8


# ---- the drifter --------------------------------------------------------------------------------------

class Drifter(Shooter):
    """A sentry of the waste in a snow cape as white as the ground, a hood without a face in it, and a rifle
    with rags around it. Only two red points show."""

    name = "drifter"
    about = "Lives in the waste. A white cape in the snow. It levels a wrapped rifle and its eyes glow before it fires."
    coat, trousers = "canvas", "wrap"

    def chest(self, look, pose):
        bone = Bone(pose.hips, pose.turn, pose.lean, pose.tip)
        white = lambda seen, seed: frosted(seen, tones("dead", np.clip(0.80 + 0.55 * (seen.light - 0.55) + 0.06 * noise(seen.u / 4, seen.v / 4, seed), 0.30, 0.99)), 0.42 + pose.snow, seed + 1)
        trunk(look, bone, [-2, 10, 24, 34, 40], [10.0, 10.0, 12.0, 13.0, 7.0], [7.5, 7.5, 8.6, 8.6, 6.0], CHEST, lambda seen, angle, up: cloth(seen, 841, "canvas", middle=0.42))

        def cape(seen, angle, up):
            # It hangs open in front.
            seen.mask &= np.abs(angle) > 0.42 + 0.012 * (30 - up)
            colours = white(seen, 843)
            fold = seen.mask & (np.sin(angle * 7 + 0.05 * up) < -0.80)
            colours[fold] = tones("dead", np.clip(0.48 + 0.3 * (seen.light - 0.5), 0, 0.99))[fold]
            return colours

        # The wind pulls it to one side.
        blown = Bone(bone.origin, pose.turn, pose.lean * 0.6 + 0.10, pose.tip - 0.12)
        trunk(look, blown, [-30, -12, 12, 32, 42], [25.0, 21.0, 18.5, 17.0, 8.0], [21.0, 17.0, 13.5, 11.5, 7.0], SKIRT, cape, nearer=1.8, torn=12.0, seed=9)
        return bone

    def paint(self, look, pose):
        # No fire lights it, or one would see it in the snow.
        self.legs(look, pose)
        bone = self.chest(look, pose)
        self.arms(look, bone, pose)
        self.head(look, bone, pose)

    def arms(self, look, bone, pose):
        for index, side in SIDES:
            shoulder = bone.at([0, side * 14.0, 34])
            elbow, wrist = bend(shoulder, pose.hands[index], pose.elbows[index], self.arm, self.forearm)
            white = lambda seen, share: frosted(seen, tones("dead", np.clip(0.74 + 0.6 * (seen.light - 0.55), 0.25, 0.99)), 0.36 + pose.snow, 851)
            limb(look, [shoulder, elbow, wrist], [6.0, 5.4, 4.6, 4.0], ARM + index, white, nearer=2.0)
            lump(look, Bone(wrist), np.zeros(3), np.array([4.0, 3.8, 3.8]), HAND + index, lambda seen, around, up: leather(seen, 852, 0.36), nearer=2.2)
        _, wrist, way = self.held(bone, pose)

        def rifle(seen, share):
            colours = iron(seen, 853, 0.1, 0.42)
            rags = seen.mask & (share > 0.25) & (share < 0.80) & ((share * 14) % 1 < 0.72)
            colours[rags] = tones("wrap", np.clip(0.72 + 0.6 * (seen.light - 0.5), 0, 0.99))[rags]
            colours[seen.mask & (share < 0.2)] = tones("wood", np.clip(0.4 + 0.6 * (seen.light - 0.5), 0, 0.99))[seen.mask & (share < 0.2)]
            if pose.heat > 0.7:
                tip = seen.mask & (share > 0.95)
                colours[tip] = RAMP["ember"][3]
            return colours

        limb(look, [wrist - way * 15, wrist + way * self.MUZZLE], [3.4, 2.8, 2.2, 1.9, 1.9], EXTRA + 9, rifle, nearer=3.0, ends=(0.4, 0.2))

    MUZZLE = 30.0

    def skull(self, look, head, pose):
        def hood(seen, around, up):
            colours = frosted(seen, tones("dead", np.clip(0.80 + 0.5 * (seen.light - 0.55), 0.3, 0.99)), 0.42 + pose.snow, 861)
            hole = (np.abs(around) / 0.72) ** 2 + ((up + 0.05) / 0.58) ** 2
            colours[seen.mask & (hole < 1.35)] = RAMP["dead"][2]
            colours[seen.mask & (hole < 1.0)] = BLACK
            if pose.heat > 0.05:
                eye = seen.mask & (np.abs(np.abs(around) - 0.26) < 0.12) & (np.abs(up - 0.06) < 0.11)
                colours[eye] = RAMP["ember"][3 if pose.heat > 0.7 else 1]
            return colours

        lump(look, head, np.array([-0.5, 0, 1.0]), np.array([10.5, 9.8, 12.0]), HEAD, hood, nearer=2.5)
        limb(look, [head.at([-4, 0, 11]), head.at([-12, 1, 14]), head.at([-17, 2, 9])], [5.0, 3.0, 1.2], HEAD + 6, lambda seen, share: tones("dead", np.clip(0.78 + 0.5 * (seen.light - 0.55), 0.3, 0.99)), nearer=1.0)


NATIVES = [Smelter(), Stargazer(), Stoker(), Drifter()]
