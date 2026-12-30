"""The creatures of the city: the blind one that goes by its ears, and the last tenant of the tower."""
from dataclasses import replace

import numpy as np

from body import bend, seams, unit
from colours import BLACK, INK, RAMP
from creatures import (ARM, BOOT, CHEST, EXTRA, HAND, HEAD, ICE, JAW, LEG, PIPE, SHOULDER, SIDES, SKIRT, Creature, Frames, Pose, Walker, burning_pipe, claws, stepping)
from flesh import Bone, bloodied, cloth, ember_glow, frosted, icicles, iron, limb, lit_by_fire, lump, shade, skin, trunk
from kit import Lying, noise, on_screen, tones


# ---- the listener -----------------------------------------------------------------------------------

class Listener(Walker):
    """She connected the calls of the city. Skin has closed over her eyes, and the horns of two gramophones
    have grown into her head where the ears were."""

    name = "listener"
    about = "Blind, and goes for noise. Two horns for ears. In 'waiting' it holds its hands to them and listens."
    trousers, coat = "teal", "wine"
    arm, forearm = 25.0, 27.0
    wide = 0.86

    def frames(self):
        usual = super().frames()
        base = Pose(hips=(0, 0, 40), lean=0.42, hands=((24, 15, 34), (20, -17, 30)), elbows=((-0.5, 0.8, 0.1), (-0.5, -0.8, 0.1)), claws=((1, 0.1, -0.1), (1, -0.1, -0.1)),
                    nod=-0.20, tilt=0.0, jaw=0.05, heat=0.0, feet=((9, 1, 0, 0), (-9, 1, 0, 0)))
        # It feels ahead of itself, one hand after the other, and turns one ear and then the other.
        idle = (base, replace(base, tilt=0.45, look=0.5, hips=(0, 0, 39)), replace(base, hands=((18, 17, 30), (27, -14, 38))), replace(base, tilt=-0.45, look=-0.5, hips=(0, 0, 39)))
        walk = []
        for step in range(6):
            swing = np.cos(2 * np.pi * step / 6)
            walk.append(replace(base, hips=(3, -1.5 * swing, 39 + 1.2 * np.cos(4 * np.pi * step / 6 + 0.6)), lean=0.62, turn=0.12 * swing, feet=stepping(step, 6, 19, 9),
                                hands=((31 - 6 * swing, 13, 44), (31 + 6 * swing, -13, 42)), nod=-0.42, tilt=0.10 * swing))
        # Upright and still, both hands behind the horns.
        listens = Pose(hips=(0, 0, 46), lean=0.02, hands=((9, 27, 100), (9, -27, 100)), elbows=((0.1, 1, -0.5), (0.1, -1, -0.5)), claws=((0.3, -0.2, 1), (0.3, 0.2, 1)), spread=0.7, nod=0.0, tilt=0.0,
                       jaw=0.0, heat=0.0, feet=((3, 0, 0, 0), (-3, 0, 0, 0)))
        cold = {name: Frames(tuple(replace(pose, heat=0.0) for pose in frames.poses), frames.seconds, frames.loops) for name, frames in usual.items()}
        return cold | {
            "idle": Frames(idle, 0.42, True), "walk": Frames(tuple(walk), 0.0, True),
            "waiting": Frames((listens, replace(listens, tilt=0.30, look=0.35, hips=(0, 0, 45.4))), 0.5, True),
        }

    def burnt_through(self, seen, colours, angle, up, heat):
        """No fire in this one: a row of plugs on her chest, their cables torn out."""
        board = seen.mask & (np.abs(angle) < 0.66) & (np.abs(up - 25) < 7.5)
        colours[board] = tones("timber", np.clip(shade(seen, 0.42), 0.02, 0.95))[board]
        colours[seams(seen, board.astype(int))] = INK
        across, high = (angle + 0.66) / 0.33, (up - 17.5) / 5.0
        hole = board & (np.hypot((across % 1) - 0.5, (high % 1) - 0.5) < 0.30)
        colours[hole] = BLACK
        lit = hole & ((np.floor(across) * 3 + np.floor(high) * 5) % 7 == 1)
        colours[lit] = RAMP["ember"][3]
        return colours

    def pipes(self, look, bone, pose):
        # The cables hang from the board and drag behind.
        for index, (side, long) in enumerate(((4, 30), (-1, 22), (-5, 36))):
            line = [bone.at([8.6, side, 21]), bone.at([13, side * 1.4, 12]), bone.at([11, side * 2.2, 21 - long])]
            limb(look, line, [1.3, 1.2, 1.4], PIPE + index, lambda seen, share, index=index: tones(("gore", "canvas", "gore")[index], np.clip(shade(seen, 0.5), 0.02, 0.95)), nearer=1.2, detail=(110, 40))

    def skull(self, look, head, pose):
        def face(seen, around, up):
            aside = np.abs(around)
            colours = skin(seen, 705, 0.60)
            hair = (aside > 1.75) | (up > 0.80)
            colours[hair] = cloth(seen, 709, "bald", middle=0.40)[hair]
            # Two folds where the eyes have grown shut, and a small mouth that is sewn.
            shut = (np.abs(aside - 0.50) < 0.30) & (np.abs(up - 0.22 + 0.25 * (aside - 0.5) ** 2) < 0.07)
            colours[(np.abs(aside - 0.50) < 0.36) & (np.abs(up - 0.24) < 0.20)] = RAMP["dead"][2]
            colours[shut] = RAMP["dead"][0]
            colours = bloodied(seen, colours, np.where(shut, 0.0, -1.0) + np.where((np.abs(aside - 0.5) < 0.08) & (up < 0.2) & (up > -0.4), 0.7, 0.0), 712)
            mouth = (aside < 0.34) & (np.abs(up + 0.50) < 0.06)
            colours[mouth] = BLACK
            colours[(aside < 0.36) & (np.abs(up + 0.50) < 0.13) & ((around * 9) % 1 < 0.35)] = RAMP["dead"][0]
            return frosted(seen, colours, 0.14 + pose.snow, 711)

        lump(look, head, np.array([0, 0, 0.5]), np.array([8.2, 7.0, 10.4]), HEAD, face, nearer=1.5)
        for index, side in SIDES:
            def horn(seen, share, index=index):
                colours = tones("gold", np.clip(shade(seen, 0.50, 1.0) + 0.05 * noise(seen.u / 3, seen.v / 3, 721 + index), 0.02, 0.97))
                rib = seen.mask & (np.abs(np.sin(seen.v / 3.6)) < 0.12) & (share > 0.45)
                colours[rib] = RAMP["gold"][1]
                eaten = noise(seen.u / 3.0, seen.v / 3.0, 723 + index) > 0.62
                colours[eaten & seen.mask] = RAMP["scale"][1]
                colours[seen.mask & (share > 0.93)] = RAMP["gold"][4]
                colours[seen.mask & (share > 1.0)] = RAMP["gold"][0]
                return colours

            line = [head.at([-1, side * 5.5, 1]), head.at([-1.5, side * 12, 2.5]), head.at([1, side * 19, 8]), head.at([5, side * 27, 14])]
            limb(look, line, [2.6, 2.8, 3.6, 5.4, 8.4, 13.0], EXTRA + 3 + index, horn, nearer=1.8, ends=(0.5, 0.06), detail=(240, 170))
            # The dark in it, where it is open to the viewer.
            mouth = Bone(head.at([5.4, side * 27.8, 14.6]))
            way = unit(head.at([5, side * 27, 14]) - head.at([1, side * 19, 8]))
            over = unit(np.cross(way, [0.3, 0.1, 1.0]))
            mouth.axes = np.stack([way, over, np.cross(way, over)])
            lump(look, mouth, np.zeros(3), np.array([0.8, 9.6, 9.6]), EXTRA + 5 + index, lambda seen, around, up: 0 * seen.mask + BLACK, nearer=2.0)

    def paint(self, look, pose):
        self.legs(look, pose)
        bone = self.chest(look, pose)
        self.pipes(look, bone, pose)
        self.arms(look, bone, pose)
        self.head(look, bone, pose)


# ---- the tenant -------------------------------------------------------------------------------------

class Tenant(Creature):
    """The last one who lives in the tower, and by now he is most of it: storeys with lit windows for a
    trunk, a roof with aerials for shoulders, a searchlight for a head and a street lamp in his fist."""

    name = "tenant"
    about = "The boss of the city. A walking tower with a searchlight for a head. It lifts the street lamp before it throws light, and runs bent over when the power has failed."
    tiles = 2.4
    # With those of the pipe.
    colours = 36
    opened = {2: 0.36, 3: 0.10}

    def frames(self):
        base = Pose(hips=(0, 0, 58), lean=0.06, hands=((19, 35, 60), (12, -31, 46)), elbows=((-0.5, 0.9, 0), (-0.5, -0.9, 0)), claws=((0.06, 0.05, 1), None), spread=0.6, nod=0.22, tilt=0.0, heat=0.8,
                    feet=((6, 0, 0, 0), (-6, 0, 0, 0)))
        idle = (base, replace(base, hips=(0, 0, 57), look=0.25), replace(base, look=0.45, heat=0.95), replace(base, hips=(0, 0, 57), look=-0.2))
        walk = []
        for step in range(6):
            swing = np.cos(2 * np.pi * step / 6)
            walk.append(replace(base, hips=(1, -3.0 * swing, 57 + 1.8 * np.cos(4 * np.pi * step / 6 + 0.6)), lean=0.14, tip=-0.06 * swing, turn=0.10 * swing, feet=stepping(step, 6, 23, 11),
                                hands=((20 - 5 * swing, 35, 60 + 3 * swing), (13 + 9 * swing, -31, 47))))
        aims = replace(base, hips=(-3, 0, 55), lean=-0.05, hands=((14, 37, 84), (32, -24, 92)), claws=((-0.25, 0.10, 1), (1, 0.1, 0.1)), nod=0.32, heat=1.3, feet=((13, 2, 0, 0), (-12, 2, 0, 0)))
        aimed = replace(aims, hips=(-5, 0, 53), lean=-0.10, hands=((8, 38, 92), (35, -20, 96)), claws=((-0.45, 0.15, 1), (1, 0.1, 0.2)), heat=1.6)
        swings = replace(base, hips=(8, 0, 53), lean=0.34, turn=-0.20, hands=((36, 18, 74), (8, -38, 60)), claws=((0.85, -0.1, 0.35), None), nod=-0.10, heat=1.5, feet=((18, 2, 0, 0), (-16, 2, 0, 0.3)))
        through = replace(swings, hips=(10, 0, 49), lean=0.50, turn=-0.30, hands=((37, 8, 46), (4, -40, 56)), claws=((1, -0.2, -0.12), None), heat=1.2)
        rush = []
        for step in range(4):
            swing = np.cos(2 * np.pi * step / 4 + 0.5)
            rush.append(replace(base, hips=(4, -2 * swing, 46 + 2.5 * abs(swing)), lean=0.80, turn=0.08 * swing, feet=stepping(step, 4, 29, 15), hands=((26 - 6 * swing, 33, 50), (48 + 5 * swing, -20, 40)),
                                claws=((-0.95, 0.15, 0.30), (1, 0, -0.4)), nod=-0.30, heat=0.35))
        leap = replace(rush[0], hips=(6, 0, 56), feet=((14, 0, 22, 0.5), (-26, 0, 16, 0.9)))
        hit = replace(base, hips=(-4, 0, 56), lean=-0.14, turn=0.22, hands=((14, 41, 62), (14, -38, 70)), nod=-0.25, tilt=0.35, heat=0.4)
        # Bent over, the lamp hangs down and flickers. This is the time to hit it.
        reel = replace(base, hips=(-3, -3, 45), lean=0.42, turn=-0.18, tip=-0.12, hands=((22, 31, 47), (26, -28, 22)), claws=((0.02, 0.15, 1), None), nod=1.05, tilt=-0.35, heat=0.25, feet=((15, 3, 0, 0), (-13, 4, 0, 0)))
        reeled = replace(reel, hips=(-2, 3, 43), lean=0.52, turn=0.08, tip=0.08, nod=1.15, tilt=0.30, heat=0.55)
        burst = replace(base, hips=(-4, 0, 46), lean=-0.22, hands=((4, 44, 78), (4, -44, 92)), claws=((0.1, 0.7, 0.8), (0, -0.6, 0.8)), nod=-0.5, tilt=0.3, heat=1.7, feet=((11, 3, 0, 0), (-11, 4, 0, 0)))
        kneels = replace(base, hips=(-6, 0, 28), lean=0.50, hands=((28, 32, 22), (28, -28, 8)), claws=((0.5, 0.8, 0.4), (1, -0.2, -0.1)), nod=0.9, tilt=0.4, heat=0.4, feet=((-22, 3, 0, 1.2), (-26, 3, 0, 1.2)))
        falls = replace(base, lies=True, lean=0.0, hands=((4, 40, 74), (4, -40, 52)), elbows=((0.3, 1, 0), (0.3, -1, 0)), claws=((0, 0.35, -0.95), None), nod=0.0, tilt=0.30, heat=0.3, feet=((3, 4, 2, -0.3), (8, 6, 4, -0.3)))
        dead = replace(falls, hands=((-4, 42, 66), (-4, -42, 52)), tilt=0.5, heat=0.0, snow=0.16, feet=((0, 5, 0, -0.3), (0, 7, 0, -0.3)))
        return {
            "idle": Frames(idle, 0.45, True), "walk": Frames(tuple(walk), 0.0, True), "wind": Frames((aims, aimed), 0.18), "attack": Frames((swings, through), 0.11), "rush": Frames(tuple(rush), 0.07, True),
            "leap": Frames((leap,), 0.0), "hit": Frames((hit,), 0.09), "reel": Frames((reel, reeled), 0.28, True), "die": Frames((burst, kneels, falls), 0.26), "dead": Frames((dead,), 0.0),
        }

    @property
    def lying(self):
        return Lying(axes=((0, 0, 1), (0.05, 1, 0), (-1, 0.05, 0)), origin=(66, 2, 20))

    def paint(self, look, pose):
        self.legs(look, pose)
        bone = self.tower(look, pose)
        self.roof(look, bone, pose)
        self.arms(look, bone, pose)
        self.searchlight(look, bone, pose)

    def legs(self, look, pose):
        hips = Bone(pose.hips, pose.turn * 0.4)
        for index, side in SIDES:
            forward, aside, lift, pitch = pose.feet[index]
            ankle = np.array([forward, side * (11.0 + aside), 7.0 + lift])
            knee, ankle = bend(hips.at([0, side * 9.0, 0]), ankle, [1, side * 0.25, 0.1], 28.0, 26.0)

            def trouser(seen, share, index=index):
                return frosted(seen, cloth(seen, 801 + index, "navy", middle=0.44), 0.10 + pose.snow, 803 + index)

            limb(look, [hips.at([0, side * 9.0, 0]), knee, ankle], [8.4, 7.6, 5.8, 6.0, 5.0, 4.6], LEG + index, trouser)
            foot = Bone(ankle, pose.turn * 0.4 + side * 0.12, pitch)
            lump(look, foot, np.array([4.0, 0, -1.8]), np.array([11.0, 6.4, 6.2]), BOOT + index, lambda seen, around, up, index=index: frosted(seen, iron(seen, 807 + index, 0.2, 0.36), 0.10 + pose.snow, 809), nearer=0.6, square=0.7)

    TOWER = np.array([12.0, 20.0, 29.0])

    def tower(self, look, pose):
        bone = Bone(pose.hips, pose.turn, pose.lean, pose.tip)

        def skirt(seen, angle, up):
            return frosted(seen, cloth(seen, 811, "navy", fold=0.5 * np.cos(angle * 6), middle=0.36), 0.08 + pose.snow, 813)

        trunk(look, Bone(pose.hips, pose.turn * 0.7, pose.lean * 0.3), [-27, -10, 4], [22.0, 20.0, 18.0], [16.0, 14.0, 11.0], SKIRT, skirt, nearer=2.5, torn=11.0, seed=5)

        def storeys(seen, around, up):
            # Where on the box each pixel lies: across one of its four sides, and up.
            power = 2.0 / 0.30
            b = seen.v / self.TOWER[2]
            way = np.stack([np.cos(b) * np.cos(around), np.cos(b) * np.sin(around), np.sin(b)], -1)
            box = way / ((np.abs(way) ** power).sum(-1, keepdims=True) ** (1 / power)) * self.TOWER
            is_front = np.abs(box[..., 0]) / self.TOWER[0] > np.abs(box[..., 1]) / self.TOWER[1]
            across = np.where(is_front, box[..., 1], box[..., 0])
            side = np.where(is_front, np.sign(box[..., 0]), 2 + np.sign(box[..., 1])).astype(int)
            high = box[..., 2] + 29.0
            value = shade(seen, 0.50, 0.80) + 0.07 * noise(across / 4, high / 5, 821) + 0.05 * noise(across / 1.6, high / 1.6, 822)
            # Damp has run down from every sill.
            value -= 0.10 * (noise(across / 1.5, 0 * high, 823) > 0.3)
            colours = tones("grey", np.clip(value, 0.02, 0.97))
            wide, tall = 8.0, 9.6
            column, row = np.floor((across + 24) / wide), np.floor(high / tall)
            x, y = (across + 24) % wide, high % tall
            colours[seen.mask & (y < 1.3)] = RAMP["grey"][1]
            pane = seen.mask & (x > 1.5) & (x < 6.7) & (y > 2.6) & (y < 8.6) & (high < 56)
            lot = (np.sin(column * 12.9898 + row * 78.233 + side * 37.7) * 43758.5453) % 1
            on = pane & (lot < 0.20 + 0.42 * min(pose.heat, 1.5))
            colours[pane] = RAMP["navy"][0]
            colours[on] = tones("ember", np.clip(0.55 + 0.30 * (y - 2.6) / 6 + 0.12 * noise(across, high, 827), 0.42, 0.98))[on]
            colours[on & (lot < 0.06)] = tones("lens", np.clip(0.5 + 0.1 * y, 0, 0.98))[on & (lot < 0.06)]
            colours[pane & (np.abs(x - 4.1) < 0.5)] = RAMP["line"][1]
            return frosted(seen, colours, 0.24 + pose.snow, 829)

        lump(look, bone, np.array([0, 0, 28.0]), self.TOWER, CHEST, storeys, nearer=1.0, square=0.30)
        return bone

    def roof(self, look, bone, pose):
        slab = lambda seen, around, up: frosted(seen, iron(seen, 831, 0.22, 0.44), 0.55 + pose.snow, 833)
        lump(look, bone, np.array([0, 0, 57.5]), np.array([14.5, 25.5, 3.6]), SHOULDER, slab, nearer=1.6, square=0.35)
        # Where the others have a back it goes up the wall and out through the roof.
        burning_pipe(look, bone.at([(-8, 2, 0), (-15, 2, 5), (-15, 2, 28), (-16, 2, 54), (-15, 6, 64), (-12, 17, 72), (-12, 18, 85)]), -bone.axes[0], 4.6, pose)
        wire = lambda seen, share: iron(seen, 835, 0.1, 0.40)
        for number, (x, y, long) in enumerate(((-6, 17, 25), (-8, -19, 19), (-9, 10, 13))):
            root, top = bone.at([x, y, 60]), bone.at([x - 1.5, y * 1.06, 60 + long])
            limb(look, [root, top], [1.4, 1.0], PIPE + number * 3, wire, detail=(110, 30))
            for rung in (0.55, 0.80):
                middle = root + (top - root) * rung
                arm = bone.at([x, y + 4.4, 60]) - bone.at([x, y, 60])
                limb(look, [middle - arm, middle + arm], [0.9, 0.9], PIPE + number * 3 + 1, wire, detail=(60, 24))
        if not pose.lies:
            icicles(look, [bone.at([14, y, 54.5]) for y in (-21, -13, -4, 6, 15, 22)], (8, 5, 9, 5, 7, 10), ICE)

    def arms(self, look, bone, pose):
        for index, side in SIDES:
            shoulder = bone.at([0, side * 24.0, 51])
            elbow, wrist = bend(shoulder, pose.hands[index], pose.elbows[index], 29.0, 29.0)

            def sleeve(seen, share, index=index):
                return frosted(seen, cloth(seen, 841 + index, "navy", middle=0.50), 0.18 + pose.snow, 843 + index)

            limb(look, [shoulder, elbow, wrist], [7.4, 6.6, 5.4, 5.2, 4.6, 4.2], ARM + index, sleeve, nearer=0.6)
            lump(look, Bone(wrist), np.zeros(3), np.array([5.0, 4.8, 5.0]), HAND + index, lambda seen, around, up: skin(seen, 847, 0.50), nearer=1.4)
            if side > 0:
                self.street_lamp(look, wrist, unit(pose.claws[0]), bone, pose)
            else:
                claws(look, wrist, pose.claws[1] if pose.claws[1] is not None else wrist - elbow, pose.spread, HAND + 4, length=16.0, thick=1.9)

    def street_lamp(self, look, wrist, way, bone, pose):
        """Torn out of the pavement. Its neck bends outwards, where one sees it, and the lamp still burns."""
        ahead = bone.axes[0] * 0.45 + bone.axes[1]
        ahead = unit(ahead - way * (ahead @ way))
        # Held flat it slips back in his fist, or it would reach out of the cell.
        long = 58 if way[2] > 0.8 else 36 if abs(way[0]) > 0.7 else 20
        foot, neck = wrist - way * (38 if long > 20 else 26), wrist + way * long
        if not pose.lies:
            foot[2] = max(foot[2], 1.5)
        post = lambda seen, *_: frosted(seen, iron(seen, 851, 0.22, 0.42), 0.12 + pose.snow, 853)
        end = neck + way * 7 + ahead * 17
        limb(look, [foot, wrist, neck, neck + way * 7 + ahead * 6, end], [3.0, 2.3, 2.1, 2.0, 1.9, 1.9], EXTRA + 1, post, nearer=1.2, detail=(330, 40))
        shade_ = Bone(end + ahead * 4)
        lump(look, shade_, np.array([0, 0, 0.5]), np.array([8.0, 6.4, 3.0]), EXTRA + 2, post, nearer=1.6)
        lit = lambda seen, around, up: ember_glow(seen, 0.35 + 0.45 * min(pose.heat, 1.4) - 0.10 * np.abs(up), 855) if pose.heat > 0.1 else 0 * seen.mask + BLACK
        lump(look, shade_, np.array([0, 0, -3.0]), np.array([5.6, 4.6, 3.4]), EXTRA + 3, lit, nearer=1.8)

    def searchlight(self, look, bone, pose):
        neck = bone.at([2, 0, 60])
        top = bone.at([5, 0, 74])
        limb(look, [neck, (neck + top) / 2, top], [5.4, 4.0, 4.4], EXTRA + 5, lambda seen, share: iron(seen, 861, 0.2, 0.40), detail=(80, 80))
        head = Bone(top, pose.turn + pose.look, pose.nod, pose.tilt)

        def drum(seen, share):
            colours = iron(seen, 863, 0.20, 0.52)
            colours[seen.mask & ((np.abs(share - 0.22) < 0.03) | (np.abs(share - 0.60) < 0.03))] = INK
            colours[seen.mask & (share > 0.88)] = RAMP["iron"][4]
            return frosted(seen, colours, 0.28 + pose.snow, 865)

        limb(look, [head.at([-10, 0, 5]), head.at([12, 0, 5])], [8.0, 12.6, 13.8, 14.4, 14.4], HEAD, drum, nearer=2.0, ends=(0.6, 0.04), detail=(150, 260))
        heat = pose.heat

        glass = Bone(head.at([12.6, 0, 5]))
        glass.axes = head.axes

        def shines(seen, around, up):
            b = seen.v / 12.0
            y, z = np.cos(b) * np.sin(around), np.sin(b)
            far = np.hypot(y, z)
            value = np.clip(0.40 + 0.62 * min(heat, 1.3) - 0.55 * far, 0.02, 0.98)
            colours = tones("ember", value)
            if heat < 0.1:
                colours = tones("navy", np.clip(0.5 - 0.4 * far, 0, 0.98))
            # Three bars before it, like the grate of a stove.
            colours[seen.mask & (np.abs(z * 2.1 - np.round(z * 2.1)) < 0.10)] = RAMP["iron"][1]
            return colours

        lump(look, glass, np.zeros(3), np.array([2.4, 12.0, 12.0]), JAW, shines, nearer=2.4)
        x, y, _ = on_screen(look.view, head.at([16, 0, 3]))
        if (look.lying or look.view < 3) and heat > 0.2:
            lit_by_fire(look.figure, x, y, 14 + 12 * heat, 0.35 + 0.22 * heat)


CITY = [Listener(), Tenant()]
