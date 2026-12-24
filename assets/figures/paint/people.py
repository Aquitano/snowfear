"""Who is painted: how each person is built, what he wears, and where he is in the reference."""
from dataclasses import dataclass, field

import numpy as np

import body
import wardrobe
from body import Sleeves, woven
from colours import BLACK, INK, RAMP
from kit import DIRECTIONS, Lying
from wardrobe import Cut


@dataclass(frozen=True)
class Build:
    """How somebody differs from the lineman, who is the measure."""

    shoulder: float = 17.5
    wide: float = 1.0
    deep: float = 1.0
    leg: float = 1.0
    hand: float = 1.0


class Person:
    """One entry a person. The cuts are polygons in pixels of the figure as it is read off the reference."""

    name: str
    # The part of the reference that holds him: corner and size in pixels of the picture, and how many
    # of its pixels make one of the figure.
    corner: tuple
    size: tuple
    step = 4.4
    # The spot between the feet.
    feet: tuple
    near_arm: tuple
    far_arm: tuple
    head: tuple
    # What moves with the shoulders: fur, scarf, lapels.
    collar: tuple
    # Everything that belongs to the upper body.
    upper: tuple
    # What hangs at the hip, beside the arm, and must not be cut away with it.
    hip = ()
    # Whether he can stand as he does in the reference, or needs his arms painted.
    arms_as_painted = True

    # The ramps he is painted with, besides those that everybody has.
    wears: tuple
    build = Build()
    sleeves: Sleeves
    gloves = "dark"
    trousers = "dark"

    def trunk(self, w):
        """What is under the pieces of the reference and shows when they move apart."""
        raise NotImplementedError

    def dress(self, w):
        """Everything but the arms."""
        raise NotImplementedError

    def over_arms(self, w):
        """What lies on the shoulders, over the sleeves."""


@dataclass
class Wearer:
    """Somebody who is being dressed: the cell, the view, and how he holds himself."""

    figure: object
    view: object
    chest: object
    head: object
    breath: float = 0.0
    # Whether the chest of the reference comes on top, so that only plain cloth is wanted.
    under: bool = False
    lying: bool = field(init=False)

    def __post_init__(self):
        self.lying = isinstance(self.view, Lying)

    def face(self, faces, colours, eyes=9.2):
        if self.lying:
            body.closed_eyes(self.figure, self.view, self.head, eyes)
        else:
            body.face(self.figure, self.view, self.head, faces, DIRECTIONS[self.view], colours)


# Faces are drawn by hand. Letters are the greys of the beard, numbers the skin.
LINEMAN_FACES = {
    "down": (-8, 2, """
        kkkkkkkkkkkkkkkk
        2kkk1kkkkkk1kkk1
        32kkkk1231kkkk21
        321123344321121k
        k2b22334432221bk
        kbbb12344321bbbk
        kabbba2332abbbak
        kaabbba11abbbaak
        kabbbbbbbbbbbbak
        .kabbba11abbbak.
        .kaabbbbbbbbaak.
        ..kaabbccbbaak..
        ...kaabbbbaak...
        ....kkaaaakk...."""),
    "right": (-4, 2, """
        kkkkkkkkkkkkkk..
        k21kkkkkkk1kkk..
        k232bbkk12kk2k..
        k3321bb122k233k.
        k1321bbb1233343k
        kk12bbbbb123332k
        .kabbbbbbab122k.
        .kabbbbbbbbaabk.
        .kaabbbbccbbb1k.
        ..kaabbbbccbbbbk
        ..kkaabbbbccbbk.
        ....kaabbbbbbak.
        .....kkaabbaak..
        .......kkkkkk..."""),
    "up_right": (3, 2, """
        kkkkkkkk
        k21kkkk.
        k331bb1k
        k232bb2k
        kk2bbb1k
        .kabbbbk
        ..kabbk.
        ...kkk.."""),
}


class Lineman(Person):
    name = "lineman"
    corner= (75, 0)
    size= (270, 425)
    feet= (30, 84)
    near_arm= ((0, 18), (8, 18), (9, 28), (13, 30), (20, 34), (22, 38), (22, 48), (20, 53), (18, 54), (18, 72), (0, 72))
    far_arm= ((49, 24), (58, 24), (58, 60), (46, 60), (46, 56), (48, 52), (48, 40), (49, 33))
    head= ((20, 8), (24, 0), (40, 0), (47, 8), (48, 18), (46, 20), (45, 30), (41, 33), (36, 33), (31, 30), (26, 25), (22, 21), (20, 19))
    collar= ((8, 26), (8, 18), (14, 8), (20, 8), (22, 21), (26, 25), (31, 30), (36, 33), (41, 33), (45, 30), (46, 16), (51, 16), (51, 28), (48, 35), (45, 36), (42, 41), (36, 43), (34, 43), (33, 40), (28, 39), (20, 36), (14, 31), (11, 29))
    upper= ((0, 0), (58, 0), (58, 59), (46, 59), (45, 60), (42, 62), (38, 65), (34, 66), (33, 71), (18, 71), (18, 68), (16, 71), (0, 71))
    hip= ((18, 53), (34, 53), (34, 71), (18, 71))

    wears = ("jacket", "fur", "scarf", "skin", "bag", "brass")
    sleeves = Sleeves("jacket", band="band")

    def trunk(self, w):
        body.torso(w.figure, w.view, w.chest, "jacket", w.breath)

    def dress(self, w):
        self.trunk(w)
        body.strap(w.figure, w.view, w.chest)
        body.scarf(w.figure, w.view, w.chest, "scarf", w.breath)
        body.hood_shell(w.figure, w.view, w.chest, "jacket", w.breath)
        body.hood(w.figure, w.view, w.chest, "fur", w.breath)
        body.skull(w.figure, w.view, w.head)
        body.cap(w.figure, w.view, w.head)
        w.face(LINEMAN_FACES, body.letters())
        body.bag(w.figure, w.view, w.chest, "bag")


# ---- the officer ------------------------------------------------------------------------------------

class Officer(Person):
    """A long double-breasted coat with epaulettes and a belt, collar up, and a bald head."""

    name = "officer"
    corner = (487, 15)
    size = (241, 409)
    feet = (31, 83)
    near_arm = ((0, 14), (14, 14), (18, 18), (20, 28), (20, 38), (20, 80), (0, 80))
    far_arm = ((48, 22), (55, 22), (55, 60), (50, 60), (47, 52), (47, 38))
    head = ((27, 0), (41, 0), (45, 8), (44, 16), (42, 24), (38, 27), (34, 25), (31, 20), (27, 16), (26, 7))
    collar = ((19, 26), (17, 17), (17, 9), (22, 3), (28, 3), (27, 16), (31, 20), (35, 25), (38, 27), (42, 24), (44, 9), (53, 14), (50, 22), (45, 36), (40, 44), (35, 43), (24, 37), (21, 29))
    upper = ((0, 0), (55, 0), (55, 64), (49, 66), (45, 71), (42, 71), (38, 74), (35, 78), (28, 79), (11, 80), (9, 77), (0, 72))

    wears = ("bald", "piping", "gilt")
    build = Build(shoulder=16.5, wide=0.95, deep=0.92, leg=0.95)
    sleeves = Sleeves("dark", "plain", thick=0.93)
    cut = Cut(hem=11.5, wide=0.95, deep=0.92, flare=1.16)

    FACES = {
        "down": (-9, -3, """
            .1223333443333221.
            21kkkk123321kkkk12
            3212kk234432kk2123
            23223323443233223 2
            .k22331255213322k.
            .kb22bbb11bbb22bk.
            .kabbbb1221bbbbak.
            .kkabbbbbbbbbbakk.
            ..kkabbbbbbbbakk..
            ...kkkaaaaaakkk...""".replace(" 2\n", "2\n")),
        "right": (-4, -3, """
            1122233334433321
            k32122231kkkk1kk
            k4321223321k333k
            k2312bb23332345k
            kk2bbbbb2332233k
            .kabbbbbbb11bbk.
            .kabbbbbbbb221k.
            .kkabbbbbbbbbbk.
            ..kkabbbbbbbbk..
            ....kkkaaaakk..."""),
        "up_right": (3, -1, """
            k32k2k
            k43k3k
            k32b2k
            .kkbbk
            ..kbk."""),
    }

    def cloth(self, seen, angle, up):
        folds = 0.45 * np.cos(angle * 6 + 0.6) * np.clip((33 - up) / 12, 0, 1)
        colours = woven(seen, 11, "dark", fold=folds, dim=0.07)
        panel = np.where(np.abs(angle) < 0.62, 1, 0) * (up > 33) + 2 * (angle > 0.02) * (up > 34) * (np.abs(angle) < 1.5)
        lines = body.seams(seen, panel) & (seen.normal[..., 2] > 0.35)
        colours[lines] = INK
        # Below the belt the coat falls open in front, and has a slit behind.
        colours[(np.abs(angle - 0.05) < 0.03 + np.clip(31 - up, 0, 30) * 0.013) & (up < 31)] = BLACK
        colours[(np.abs(angle) > np.pi - 0.05) & (up < 30)] = BLACK
        colours[(np.abs(np.abs(angle) - 2.35) < 0.05) & (up > 14) & (up < 31)] = INK
        colours[seen.mask & (up < self.cut.hem + 1.3)] = INK
        return colours

    def trunk(self, w):
        wardrobe.garment(w, self.cut, self.cloth)
        wardrobe.belt(w, self.cut, 33.5)
        if w.under:
            return
        wardrobe.buckle(w, self.cut, 0.0, 33.5)
        for up in (45, 39, 27, 19):
            for angle in (-0.62, 0.62):
                wardrobe.button(w, self.cut, angle, up)
        for angle in (2.6, -2.6):
            wardrobe.button(w, self.cut, angle, 33.5)

    def collar_cloth(self, seen, angle, across):
        colours = woven(seen, 13, "dark", dim=0.02)
        colours[across > 0.86] = np.where(seen.light > 0.62, RAMP["piping"][1], RAMP["piping"][0])[across > 0.86]
        colours[across < 0.10] = INK
        return colours

    def dress(self, w):
        self.trunk(w)
        wardrobe.loft(
            w, [0.2, 0.55, 0.9, 1.4, 1.95, 2.55, np.pi],
            [(14.0, 1.0, 36), (13.0, 4.4, 45), (10.6, 7.4, 55), (4.6, 9.8, 63.5), (-3.4, 9.6, 69), (-7.4, 6.2, 71), (-8.8, 0, 71.5)],
            [(14.8, 4.6, 39), (15.4, 10.6, 47), (13.4, 13.8, 54), (5.0, 14.4, 58), (-5.4, 13.0, 58), (-10.4, 9.0, 57), (-12.0, 0, 56.5)],
            self.collar_cloth, thick=2.4, behind_from=1.25)
        wardrobe.bald(w, "bald")
        wardrobe.beard(w, "dark", radii=(7.4, 6.6, 6.0))
        w.face(self.FACES, body.letters("bald"), 9.0)

    def over_arms(self, w):
        wardrobe.epaulettes(w, self.build.shoulder)


# ---- the trapper ------------------------------------------------------------------------------------

class Trapper(Person):
    """A hat with ear flaps, a quilted plaid jacket and a full grey beard."""

    name = "trapper"
    corner = (885, 13)
    size = (267, 405)
    feet = (32, 82)
    near_arm = ((0, 14), (13, 14), (14, 28), (22, 33), (22, 42), (20, 46), (20, 72), (0, 72))
    far_arm = ((50, 28), (61, 28), (61, 60), (49, 61), (49, 52), (50, 40))
    head = ((19, 6), (24, 0), (41, 0), (49, 5), (52, 10), (52, 20), (55, 23), (54, 28), (50, 30), (47, 34), (43, 41), (40, 41), (34, 37), (30, 32), (22, 32), (14, 28), (14, 18), (18, 14))
    collar = ()
    upper = ((0, 0), (61, 0), (61, 59), (50, 60), (47, 61), (44, 64), (36, 67), (20, 68), (18, 70), (8, 70), (0, 66))

    wears = ("olive", "plaid", "skin")
    build = Build(shoulder=17.6, wide=1.04, deep=1.02)
    sleeves = Sleeves("plaid", plaid=True)

    FACES = {
        "down": (-8, 7, """
            kkkkkkkkkkkkkkkk
            kk1kk122221kk1kk
            kk22kk2332kk22kk
            kb232233332232bk
            kbbc2c2442c2cbbk
            abbccdd11ddccbba
            abccddckkcddccba
            abbccdccccdccbba
            abccdccddccdccba
            .abccdccccdccba.
            .aabccdccdccbaa.
            ..aabccddccbaa..
            ...aabccccbaa...
            ....aabccbaa....
            ......abba......"""),
        "right": (-1, 7, """
            kkkkkkkkkkkkk..
            k11122kkk12kk..
            k1222332k123k..
            kb122332223332k
            abcc222dd2233k.
            abccdddddd21kk.
            abbcdccdddddck.
            .abccdcccckkck.
            .abbcdcccdddck.
            ..abbccdccdcck.
            ...aabbccccck..
            ....aabbcccbk..
            ......aabbbk...
            ........kkk...."""),
        "up_right": (6, 6, """
            k21k
            k32k
            kcdk
            kbck
            .kbk"""),
    }

    def trunk(self, w):
        body.torso(w.figure, w.view, w.chest, "plaid", w.breath, self.build.wide, self.build.deep, plaid=True)
        body.hood_shell(w.figure, w.view, w.chest, "olive", w.breath)

    def dress(self, w):
        self.trunk(w)
        body.skull(w.figure, w.view, w.head, beard=False)
        wardrobe.long_beard(w, "band")
        wardrobe.ear_flap_hat(w, "olive")
        w.face(self.FACES, body.letters("skin", "band"), 9.4)


# ---- the welder -------------------------------------------------------------------------------------

class Welder(Person):
    """Goggles under a grey hood, and a burnt leather apron on straps that cross on the back."""

    name = "welder"
    corner = (80, 430)
    size = (239, 393)
    step = 4.28
    feet = (30, 80)
    near_arm = ((0, 20), (9, 21), (14, 25), (19, 30), (21, 37), (19, 44), (17, 52), (17, 71), (0, 71))
    far_arm = ((47, 28), (55, 34), (55, 55), (49, 59), (47, 61), (46, 44))
    head = ((11, 19), (17, 12), (17, 6), (24, 0), (34, 0), (46, 9), (50, 15), (50, 24), (46, 27), (44, 31), (40, 37), (33, 37), (27, 31), (19, 27), (11, 22))
    collar = ()
    upper = ((0, 0), (55, 0), (55, 57), (49, 62), (46, 65), (42, 67), (36, 71), (31, 73), (24, 73), (23, 67), (17, 69), (13, 70), (0, 70))
    hip = ((17, 50), (25, 50), (25, 68), (17, 68))

    wears = ("grey", "apron", "skin", "brass")
    build = Build(shoulder=16.8, wide=0.96, deep=0.95)
    sleeves = Sleeves("grey", "plain", thick=0.97)
    suit = Cut(hem=23.0, wide=0.96, deep=0.95)
    bib = Cut(hem=13.0, wide=0.96, deep=0.95, flare=1.0)

    FACES = {
        "down": (-9, -1, """
            .kkkkkk....kkkkkk.
            kkoppnkkkkkkoppnkk
            kopixnmkkkkopixnmk
            kpixxxnkkkkpixxxnk
            kpxxyxnkmmkpxxyxnk
            konxxxmkkkkonxxxmk
            kknnnmkkkkkknnnmkk
            .kkkkkk1221kkkkkk.
            ..kkk12344321kkk..
            ....k12322321k....
            ....kk211112kk....
            .....kk1221kk.....
            ......kkkkkk......"""),
        "right": (7, -1, """
            .kkkkk.kkk
            kkoppnkkok
            kopixnkkpk
            kpixxmnkpk
            kpxxymmkok
            koxxxmkknk
            kknnmkk.kk
            .kkkk221k.
            .k1233432k
            .k1223321k
            .kk12112k.
            ..kk121k..
            ...kkkk..."""),
    }

    def cloth(self, seen, angle, up):
        colours = woven(seen, 121, "grey", fold=0.4 * np.cos(angle * 4 + up * 0.3))
        colours[seen.mask & (up < self.suit.hem + 1.6)] = INK
        return colours

    def trunk(self, w):
        wardrobe.garment(w, self.suit, self.cloth)
        wardrobe.apron(w, self.bib, "apron")
        wardrobe.crossed_straps(w, self.suit, "apron")
        wardrobe.belt(w, self.suit, 29, 3.4, "apron", (np.pi - 2.2, np.pi + 2.2))

    def dress(self, w):
        self.trunk(w)
        wardrobe.pouch(w, self.suit, 1.05, 30, "bag")
        wardrobe.hood_up(w, "grey", radii=(11.6, 11.4, 14.6), lift=2.6)
        if w.lying:
            wardrobe.goggles_of_the_fallen(w)
        else:
            w.face(self.FACES, body.letters())


# ---- the student ------------------------------------------------------------------------------------

class Student(Person):
    """Slim, in a navy coat, with a long scarf and untidy hair."""

    name = "student"
    corner = (493, 429)
    size = (215, 400)
    feet = (27, 82)
    near_arm = ((0, 20), (8, 20), (14, 26), (17, 33), (17, 42), (20, 50), (19, 56), (12, 60), (8, 70), (0, 70))
    far_arm = ((42, 30), (49, 30), (49, 63), (41, 63), (41, 36))
    head = ((20, 8), (18, 3), (24, 0), (36, 0), (46, 8), (49, 12), (49, 19), (44, 22), (41, 27), (37, 29), (32, 27), (29, 24), (25, 18), (21, 13))
    collar = ((11, 20), (16, 11), (20, 8), (25, 18), (29, 24), (32, 28), (38, 29), (42, 24), (45, 23), (44, 30), (40, 35), (36, 36), (28, 34), (20, 28), (13, 23))
    upper = ((0, 0), (49, 0), (49, 62), (40, 62), (38, 64), (32, 66), (29, 69), (24, 70), (8, 70), (4, 66), (0, 60))
    # There his hand is in his pocket, but here it has to hold things.
    arms_as_painted = False

    wears = ("navy", "wine", "pale", "gilt")
    build = Build(shoulder=14.0, wide=0.80, deep=0.82, leg=0.86, hand=0.82)
    sleeves = Sleeves("navy", "plain", thick=0.82)
    cut = Cut(hem=17.0, wide=0.80, deep=0.82, flare=1.08)

    FACES = {
        "down": (-7, 0, """
            kakkbkakkbkakk
            k2k1k2k32k1k2k
            13kk12331kk231
            23ik134431ki32
            k233234432332k
            k123321123321k
            .k2332222332k.
            .k1233113321k.
            ..k12333321k..
            ...kk2222kk..."""),
        "right": (0, 0, """
            k3k2kkkkkkkk..
            k32k3k2kk1kk..
            k21k233kk13k..
            kk1k1343k243k.
            .kkk12344344k.
            .kk112333321k.
            ..k11223112k..
            ..kk1122332k..
            ....kk11221k..
            ......kkkkk..."""),
        "up_right": (6, 1, """
            k2k
            32k
            23k
            k2k"""),
    }

    def cloth(self, seen, angle, up):
        colours = woven(seen, 181, "navy", fold=0.4 * np.cos(angle * 5 + 1) * np.clip((36 - up) / 14, 0, 1), dim=0.03)
        colours[body.seams(seen, (angle > 0.0).astype(int)) & (np.abs(angle) < 1)] = INK
        colours[(np.abs(angle) > np.pi - 0.06) & (up < 29)] = BLACK
        pocket = (np.abs(np.abs(angle) - 1.05) < 0.30) & (np.abs(up - 31 - 3 * (np.abs(angle) - 1.05)) < 0.7)
        colours[pocket] = INK
        colours[seen.mask & (up < self.cut.hem + 1.3)] = INK
        return colours

    def trunk(self, w):
        wardrobe.garment(w, self.cut, self.cloth)
        if w.under:
            return
        for up in (45, 37, 29):
            for angle in (-0.58, 0.58):
                wardrobe.button(w, self.cut, angle, up, "gilt")

    def dress(self, w):
        self.trunk(w)
        wardrobe.scarf_end(w, self.cut, "wine")
        body.skull(w.figure, w.view, w.head, beard=False, skin="pale")
        wardrobe.untidy_hair(w)
        wardrobe.wound_scarf(w, "wine")
        w.face(self.FACES, body.letters("pale"), 9.4)


PEOPLE = [Lineman(), Officer(), Trapper(), Welder(), Student()]
