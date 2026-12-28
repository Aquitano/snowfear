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

    # Whoever is not drawn there is painted from every side, also from the corner.
    is_in_reference = True

    # The ramps he is painted with, besides those that everybody has.
    wears: tuple
    build = Build()
    sleeves: Sleeves
    gloves = "dark"
    trousers = "dark"
    # Where a cape lies on whatever is on his back: how far behind him that reaches at the neck, the
    # shoulders, the ribs, the waist and the hips, and how high up the neck it begins.
    back = (13, 16, 16, 15.5, 15.5)
    neck = 63.0
    # What he wears on his head: how wide it is where a ring would lie, how high that is, and its top.
    crown = (11.6, 8.0, 17.0)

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
    # What the things on his back hang on. The chest of the reference moves without turning, and so do they.
    back: object = None
    lying: bool = field(init=False)

    def __post_init__(self):
        self.lying = isinstance(self.view, Lying)
        self.back = self.back or self.chest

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
    back = (18, 21.5, 18.5, 16.5, 16)
    crown = (12.0, 9.0, 17.5)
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
    back = (13, 14.5, 15, 14.5, 15.5)
    crown = (9.4, 10.0, 16.4)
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
    back = (14, 19.5, 19.5, 17, 16.5)
    crown = (15.0, 7.0, 14.2)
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
    back = (14, 15.5, 13.5, 13, 13.5)
    crown = (11.4, 7.0, 13.8)
    build = Build(shoulder=14.0, wide=0.80, deep=0.82, leg=0.86, hand=0.82)
    sleeves = Sleeves("navy", "plain", thick=0.82)
    cut = Cut(hem=17.0, wide=0.80, deep=0.82, flare=1.08)

    FACES = {
        "down": (-7, 0, """
            kakkbkakkbkakk
            kk12k2k32k21kk
            k1233k11k3321k
            k233ik33ki332k
            k233234432332k
            k123321123321k
            .k2332222332k.
            .k1233113321k.
            ..k12333321k..
            ...kk2222kk..."""),
        "right": (0, 0, """
            ....21kkkkk...
            ....321kkk2k..
            ....3322k13k..
            ....33332344k.
            ....2333323k..
            ....1222kk2k..
            ....k112221k..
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


# ---- the hunter -------------------------------------------------------------------------------------

class Hunter(Person):
    """The biggest of them, bald, with a huge collar of fur and leather straps over a green jacket."""

    name = "hunter"
    corner = (868, 430)
    size = (301, 401)
    feet = (37, 81)
    near_arm = ((0, 27), (10, 27), (20, 32), (26, 37), (26, 48), (24, 52), (22, 62), (22, 75), (0, 75))
    far_arm = ((56, 29), (60, 26), (68, 30), (68, 57), (58, 57), (55, 52), (57, 40))
    head = ((33, 5), (38, 2), (45, 2), (50, 9), (50, 16), (49, 22), (45, 25), (40, 24), (37, 21), (33, 21), (32, 16), (32, 10))
    collar = ((5, 22), (12, 28), (19, 31), (22, 34), (28, 36), (34, 39), (40, 40), (44, 36), (47, 37), (50, 36), (54, 34), (59, 31), (63, 22), (60, 10), (50, 8), (40, 0), (20, 0), (8, 12))
    upper = ((0, 0), (68, 0), (68, 57), (58, 58), (55, 63), (52, 68), (42, 68), (38, 71), (15, 72), (0, 72))
    hip = ((23, 50), (35, 50), (35, 65), (23, 65))

    wears = ("olive", "fur", "pink", "apron")
    back = (21, 25.5, 21.5, 19, 19)
    crown = (10.2, 8.0, 14.4)
    build = Build(shoulder=20.5, wide=1.20, deep=1.15, hand=1.08)
    sleeves = Sleeves("olive", patch="fur", thick=1.10)
    gloves = "apron"
    cut = Cut(wide=1.20, deep=1.15)
    skirt = Cut(hem=16.5, wide=1.20, deep=1.15, flare=1.04)

    FACES = {
        "down": (-9, -3, """
            .1223333443333221.
            .2kkk1233321kkk12.
            .312kk234432kk213.
            .3223323443233223.
            .k22334255243322k.
            .kk233211112332kk.
            ..kkkk122221kkkk..
            ..kabbbkkkkbbbak..
            ...kaabbbbbbaak...
            ....kkkkkkkkkk...."""),
        "right": (-4, -3, """
            1122233334433321
            k32122231kkkk1kk
            k4321223321k333k
            k2312333332345k.
            .k21333332233k..
            .kk1233331112k..
            ..kkkkk12332k...
            ..kabbbkkkkbk...
            ...kaabbbbbk....
            ....kkkkkkk....."""),
        "up_right": (3, -1, """
            k32k2k
            k43k3k
            k3222k
            .kkkk."""),
    }

    def below_the_belt(self, seen, angle, up):
        colours = woven(seen, 191, "olive", fold=0.35 * np.cos(angle * 6 + 0.8), dim=0.04)
        panels = np.digitize(angle, [-2.3, -1.3, -0.45, 0.45, 1.3, 2.3])
        colours[body.seams(seen, panels) & (seen.normal[..., 2] > 0.35)] = INK
        colours[seen.mask & (up < self.skirt.hem + 1.6)] = INK
        return colours

    def trunk(self, w):
        body.torso(w.figure, w.view, w.chest, "olive", w.breath, self.build.wide, self.build.deep)
        wardrobe.garment(w, self.skirt, self.below_the_belt, ups=(self.skirt.hem, 29), nearer=0.3)
        wardrobe.belt(w, self.cut, 30, 4.6, "apron")
        wardrobe.band_over(w, self.cut, (-0.66, 58), (0.75, 32), "apron", 2.7)
        wardrobe.band_over(w, self.cut, (np.pi + 0.66, 58), (np.pi - 0.75, 32), "apron", 2.7)

    def dress(self, w):
        self.trunk(w)
        wardrobe.buckle(w, self.cut, 0.12, 30, 7, 7, "fur")
        wardrobe.pouch(w, self.cut, 0.95, 28, "apron", 9, 13)
        body.scarf(w.figure, w.view, w.chest, "dark", w.breath)
        body.hood(w.figure, w.view, w.chest, "fur", w.breath, size=1.08 if w.lying else 1.27)
        wardrobe.bald(w, "pink", 1.09, 3.4)
        wardrobe.beard(w, "dark", (2.8, 0, -6.4), (8.2, 7.6, 6.6))
        w.face(self.FACES, body.letters("pink", "dark"), 9.0)


# ---- the miner --------------------------------------------------------------------------------------

class Miner(Person):
    """A yellow helmet with a lamp, overalls with a pocket on the bib, and a wrench at the hip."""

    name = "miner"
    corner = (69, 833)
    size = (244, 416)
    feet = (31, 85)
    near_arm = ((0, 15), (21, 15), (22, 22), (18, 27), (19, 32), (21, 38), (19, 45), (18, 50), (17, 60), (17, 75), (0, 75))
    far_arm = ((47, 22), (52, 26), (54, 40), (54, 62), (47, 62), (46, 50), (48, 38))
    head = ((18, 11), (20, 5), (28, -1), (40, -1), (47, 4), (54, 7), (54, 19), (47, 23), (46, 30), (43, 33), (37, 34), (33, 31), (29, 25), (25, 21), (18, 17))
    collar = ()
    upper = ((0, 0), (54, 0), (54, 61), (47, 63), (44, 65), (36, 67), (30, 70), (22, 71), (14, 72), (0, 72))
    hip = ((17, 49), (28, 49), (28, 60), (23, 71), (17, 71))

    wears = ("shirt", "helmet", "lens", "skin", "brass")
    crown = (12.4, 10.5, 17.8)
    build = Build(shoulder=16.8, wide=0.96, deep=0.98)
    sleeves = Sleeves("shirt", "plain", thick=0.94, plaid=True)
    gloves = "shirt"
    cut = Cut(hem=22.0, wide=0.96, deep=0.98)

    FACES = Trapper.FACES

    def cloth(self, seen, angle, up):
        colours = woven(seen, 211, "shirt", fold=0.35 * np.cos(angle * 5 + up * 0.4))
        aside = np.abs(angle)
        # The bib in front, a smaller one behind, and low at the sides.
        top = np.where(aside < 1.5, np.interp(aside, [0.62, 0.72, 1.15], [47, 41, 35]), np.interp(aside, [2.2, 2.7], [35, 41]))
        overalls = up < top
        cloth = woven(seen, 213, "dark", fold=0.35 * np.cos(angle * 4 + 1) * np.clip((36 - up) / 8, 0, 1), dim=-0.10)
        colours[overalls] = cloth[overalls]
        colours[body.seams(seen, overalls.astype(int))] = INK
        colours[overalls & (up > top - 2.2) & (up < top - 1.2)] = RAMP["dark"][1]
        pocket = (aside < 0.40) & (up > 34.5) & (up < 43.5)
        colours[body.seams(seen, pocket.astype(int)) & (aside < 1)] = BLACK
        flap = pocket & (up > 41)
        colours[flap] = RAMP["dark"][4]
        colours[body.seams(seen, flap.astype(int)) & pocket] = INK
        return colours

    def trunk(self, w):
        wardrobe.garment(w, self.cut, self.cloth)
        for side in (1, -1):
            wardrobe.band_over(w, self.cut, (side * 0.50, 47), (side * 0.80, 58), "dark", 2.3, 1.2, wardrobe.APRON, edges=False, nearer=1.2)
            wardrobe.band_over(w, self.cut, (np.pi - side * 0.80, 58), (np.pi + side * 0.46, 37), "dark", 2.3, 0.9, wardrobe.APRON, edges=False, nearer=1.0)
            if not w.under:
                wardrobe.buckle(w, self.cut, side * 0.50, 47, 5, 6, "brass")

    def dress(self, w):
        self.trunk(w)
        wardrobe.wrench(w, self.cut, 0.66, 26)
        body.skull(w.figure, w.view, w.head, beard=False)
        wardrobe.beard(w, "band", (-2.2, 0, -0.5), (8.6, 9.4, 9.0))
        wardrobe.long_beard(w, "band", 9.0)
        wardrobe.helmet(w, "helmet", "lens")
        w.face(self.FACES, body.letters("skin", "band"), 9.4)


# ---- the hiker --------------------------------------------------------------------------------------

class Hiker(Person):
    """Dreadlocks, and a big pack with a rolled mat on top."""

    name = "hiker"
    corner = (451, 829)
    size = (289, 420)
    feet = (38, 86)
    near_arm = ((10, 29), (16, 27), (22, 28), (28, 32), (31, 38), (30, 46), (29, 50), (28, 54), (27, 62), (27, 75), (9, 75), (9, 56), (11, 46))
    far_arm = ((57, 31), (62, 31), (66, 42), (66, 60), (60, 64), (55, 60), (56, 50), (57, 42))
    head = ((30, 11), (27, 8), (28, 4), (33, 0), (43, 0), (48, 3), (54, 5), (58, 12), (59, 20), (57, 28), (54, 33), (50, 34), (46, 32), (41, 28), (39, 25), (36, 21), (34, 15))
    collar = ((20, 22), (24, 17), (31, 11), (34, 15), (39, 25), (46, 32), (50, 35), (54, 33), (57, 25), (61, 26), (61, 30), (57, 34), (54, 38), (51, 43), (48, 40), (40, 35), (30, 28))
    upper = ((0, 0), (66, 0), (66, 60), (60, 64), (53, 63), (50, 67), (42, 68), (38, 72), (0, 72))
    hip = ((27, 53), (38, 53), (38, 69), (27, 69))

    wears = ("teal", "canvas", "bald", "brass")
    # Over the pack, but under the mat on top of it.
    back = (24, 29, 32, 32, 30)
    neck = 60.0
    crown = (10.4, 8.0, 15.4)
    build = Build(shoulder=17.0, wide=0.98, deep=0.98)
    sleeves = Sleeves("teal", thick=0.97)
    cut = Cut(wide=0.98, deep=0.98)

    FACES = {
        "down": (-8, -3, """
            2333444444443332
            2333344444433332
            12kkk234432kkk21
            121kk123321kk121
            1223321331233221
            1233322442233321
            k13321155112331k
            kb2221bbbb1222bk
            kabbbbb11bbbbbak
            .kabbbbbbbbbbak.
            ..kaabbbbbbaak..
            ....kkkkkkkk...."""),
        "right": (-4, -3, """
            2222233334444432.
            2222223333444443.
            k1k2222223kkk233k
            k232122233k1k343.
            k1311b2333333345k
            k121bbb23332233kk
            kk1bbbbb222bb21k.
            .kabbbbbbbb111k..
            .kaabbbbbbbbbbk..
            ..kkaabbbbbbbk...
            ....kkkkkkkkk...."""),
        "up_right": (4, -1, """
            32k3k
            k33k3
            k3b2k
            .kbk."""),
    }

    def trunk(self, w):
        wardrobe.backpack(w, "canvas")
        wardrobe.rolled_mat(w, "canvas")
        body.torso(w.figure, w.view, w.chest, "teal", w.breath, self.build.wide, self.build.deep)
        for side in (1, -1):
            wardrobe.band_over(w, self.cut, (side * 0.72, 58), (side * 1.12, 33), "canvas", 2.4, 1.6, wardrobe.APRON, edges=False, nearer=1.4)

    def collar_cloth(self, seen, angle, across):
        colours = woven(seen, 241, "teal", dim=-0.04)
        colours[(across > 0.80) & (across < 0.88)] = RAMP["teal"][0]
        colours[across < 0.08] = INK
        return colours

    def dress(self, w):
        self.trunk(w)
        wardrobe.pouch(w, self.cut, 0.85, 29, "canvas", 8, 12)
        wardrobe.loft(
            w, [0.2, 0.55, 0.9, 1.4, 1.95, 2.55, np.pi],
            [(13.6, 1.0, 40), (12.6, 4.4, 47), (10.4, 7.4, 55), (4.6, 9.8, 62), (-3.4, 9.6, 66), (-7.4, 6.2, 67.5), (-8.8, 0, 68)],
            [(14.6, 4.0, 40), (15.0, 9.6, 47.5), (13.0, 13.0, 53), (5.0, 14.0, 57), (-5.4, 12.6, 57), (-10.4, 9.0, 56.5), (-12.0, 0, 56)],
            self.collar_cloth, thick=2.4, behind_from=1.25)
        wardrobe.bald(w, "bald", 0.97, 3.0)
        wardrobe.beard(w, "dark", radii=(7.4, 6.6, 6.0))
        wardrobe.dreadlocks(w)
        w.face(self.FACES, body.letters("bald"), 9.0)


# ---- the drifter ------------------------------------------------------------------------------------

class Drifter(Person):
    """Rags in layers, a hood, and a cloth wound over the face up to the eyes."""

    name = "drifter"
    corner = (868, 839)
    size = (319, 410)
    feet = (33, 84)
    near_arm = ((9, 29), (14, 26), (22, 30), (25, 36), (24, 44), (25, 54), (24, 62), (20, 68), (14, 72), (14, 81), (0, 81), (0, 40), (5, 34))
    # With the bar that he holds there.
    far_arm = ((47, 38), (54, 38), (75, 28), (75, 73), (45, 73), (45, 52), (46, 44))
    head = ((19, 20), (19, 13), (25, 6), (31, 0), (40, 0), (47, 5), (55, 11), (55, 18), (52, 26), (50, 31), (45, 37), (40, 36), (36, 31), (31, 26), (25, 23))
    collar = ((10, 27), (14, 21), (19, 18), (25, 23), (31, 26), (36, 31), (40, 37), (46, 37), (50, 31), (53, 23), (55, 26), (52, 34), (50, 38), (42, 42), (34, 40), (26, 36), (18, 30))
    upper = ((0, 0), (75, 0), (75, 72), (50, 72), (45, 71), (33, 68), (31, 73), (29, 80), (17, 80), (15, 73), (11, 75), (0, 78))
    arms_as_painted = False

    wears = ("rags", "rust", "wrap", "skin")
    build = Build(shoulder=16.6, wide=0.94, deep=0.94)
    sleeves = Sleeves("rags", "rags", patch="wrap", thick=0.95, under="dark", torn="rust")
    gloves = "rags"
    under_coat = Cut(hem=11.0, wide=0.94, deep=0.94, flare=1.06)
    cut = Cut(hem=20.0, wide=0.96, deep=0.96, flare=1.06)

    FACES = {
        "down": (-8, -1, """
            kkkkkkkkkkkkkkkk
            kkk1122222211kkk
            kkk2kk1331kk2kkk
            kkk23k2442k32kkk
            kkbcddeeeeddcbkk
            .kbcdeeeeeedcbk.
            .kbbccddddccbbk.
            .kkbcdeeeedcbkk.
            ..kbbccddccbbk..
            ..kkbbccccbbkk..
            ....kkkkkkkk...."""),
        "right": (3, -1, """
            kkkkkkkkkk.
            kk1222kk2k.
            kk2332k133k
            kbcdddddeek
            kbcdeeeeeek
            kbbccddddek
            .kbcdeeeek.
            .kkbbccdck.
            ..kkbbbbk..
            ....kkkk..."""),
    }

    def trunk(self, w):
        wardrobe.ragged_coat(w, self.under_coat, "rust", 3, torn=7.0)
        wardrobe.ragged_coat(w, self.cut, "rags", 8, torn=9.0, out=1.2, nearer=0.4)
        if not w.under:
            wardrobe.band_over(w, self.cut, (-0.66, 56), (1.30, 25), "rust", 2.1, 1.8, edges=False, nearer=0.8)
        wardrobe.band_over(w, self.cut, (np.pi + 0.66, 56), (np.pi - 1.30, 25), "rust", 2.1, 1.8, edges=False, nearer=0.8)

    def dress(self, w):
        self.trunk(w)
        wardrobe.torn_cape(w, "rags")
        wardrobe.hood_up(w, "rags", opening=(0.98, 0.80, -0.18), radii=(11.6, 11.4, 14.6), lift=2.6, lining="rust", mantle=False)
        if w.lying:
            wardrobe.beard(w, "wrap", (2.6, 0, -4.4), (8.8, 8.6, 7.4))
        w.face(self.FACES, body.letters("skin", "wrap"))


# ---- the four who came later ------------------------------------------------------------------------

class Newcomer(Person):
    """Not in the reference, so there is nothing to cut out of it."""

    is_in_reference = False
    corner = size = feet = near_arm = far_arm = head = collar = upper = ()


class Fisher(Newcomer):
    """A yellow oilskin down to the boots, a hat that covers the neck, and a red beard."""

    name = "fisher"
    wears = ("oilskin", "ginger", "pink")
    build = Build(shoulder=17.4, wide=1.02, deep=1.0)
    sleeves = Sleeves("oilskin", "plain", thick=1.0)
    trousers = "dark"
    back = (14, 16.5, 16.5, 16, 17)
    crown = (12.4, 9.0, 17.0)
    cut = Cut(hem=13.0, wide=1.02, deep=1.0, flare=1.24)

    def cloth(self, seen, angle, up):
        folds = 0.5 * np.cos(angle * 5 + 0.4) * np.clip((38 - up) / 16, 0, 1)
        colours = woven(seen, 541, "oilskin", fold=folds, dim=-0.03)
        # The storm flap over the buttons, and the yoke behind.
        colours[body.seams(seen, ((angle > 0.05) & (angle < 0.55)).astype(int)) & (np.abs(angle) < 1.2)] = RAMP["oilskin"][0]
        yoke = (np.abs(angle) > 1.7) & (up > 45 - 3 * np.cos(angle * 6))
        colours[body.seams(seen, yoke.astype(int)) & (np.abs(angle) > 1.75)] = RAMP["oilskin"][0]
        colours[(np.abs(angle) > np.pi - 0.05) & (up < 28)] = INK
        colours[seen.mask & (up < self.cut.hem + 1.8)] = RAMP["oilskin"][0]
        return colours

    def trunk(self, w):
        wardrobe.garment(w, self.cut, self.cloth)
        for up in (45, 36, 27, 18):
            wardrobe.button(w, self.cut, 0.30, up, "dark")

    def collar_cloth(self, seen, angle, across):
        colours = woven(seen, 543, "oilskin", dim=0.05)
        colours[across > 0.88] = RAMP["oilskin"][0]
        return colours

    def dress(self, w):
        self.trunk(w)
        wardrobe.loft(
            w, [0.2, 0.55, 0.9, 1.4, 1.95, 2.55, np.pi],
            [(13.6, 1.0, 44), (12.6, 4.4, 49), (10.4, 7.4, 55), (4.6, 9.8, 60), (-3.4, 9.6, 62), (-7.4, 6.2, 63), (-8.8, 0, 63)],
            [(15.0, 9.0, 45), (15.4, 12.6, 48), (13.4, 14.4, 51), (5.0, 15.0, 54), (-5.4, 13.6, 54), (-10.8, 9.4, 53), (-12.6, 0, 52)],
            self.collar_cloth, thick=1.4, behind_from=1.25)
        wardrobe.features(w, "pink")
        wardrobe.beard(w, "ginger", (-1.0, 0, -2.6), (8.8, 9.2, 7.4))
        wardrobe.long_beard(w, "ginger", 13.0)
        wardrobe.souwester(w, "oilskin")


class Diver(Newcomer):
    """A helmet of copper with round windows, a suit of rubbered canvas, and air on the back."""

    name = "diver"
    wears = ("diving", "brazen", "rim", "steel")
    build = Build(shoulder=17.8, wide=1.06, deep=1.04, leg=1.08)
    sleeves = Sleeves("diving", "plain", thick=1.06)
    gloves = "apron"
    trousers = "diving"
    back = (20, 26, 28.5, 28.5, 24)
    neck = 60.0
    crown = (13.6, 11.0, 17.4)
    cut = Cut(hem=22.0, wide=1.06, deep=1.04)

    def cloth(self, seen, angle, up):
        folds = 0.55 * np.sin(up * 0.75 + 1.4 * np.cos(angle * 2)) * np.clip((44 - up) / 10, 0, 1)
        colours = woven(seen, 551, "diving", fold=0.6 * folds)
        colours[seen.mask & (up < self.cut.hem + 1.6)] = INK
        return colours

    def trunk(self, w):
        wardrobe.garment(w, self.cut, self.cloth)
        wardrobe.belt(w, self.cut, 28.5, 5.0, "apron")
        for angle in (-0.75, 0.75, -1.5, 1.5, 2.4, -2.4):
            # Lead, so that he stays below.
            lead = np.full((7, 6), RAMP["iron"][2])
            lead[0], lead[:, 0], lead[-1], lead[:, -1] = RAMP["iron"][3], RAMP["iron"][3], BLACK, BLACK
            wardrobe.stamp_on(w, self.cut.at(np.float64(angle), np.float64(28.5), 1.4), [np.cos(angle), np.sin(angle), 0], lead, 0.25)
        wardrobe.buckle(w, self.cut, 0.0, 28.5, 7, 7)
        for side in (1, -1):
            wardrobe.band_over(w, self.cut, (side * 0.62, 57), (side * 0.72, 30), "apron", 2.2, 0.9, edges=False)
        wardrobe.bottle(w, "teal", "apron")

    def dress(self, w):
        self.trunk(w)
        wardrobe.breastplate(w, self.cut, "steel", "brazen")
        wardrobe.diving_helmet(w, "brazen")


class Nurse(Newcomer):
    """White cloth over the hair, a white apron with a red cross, and a long skirt."""

    name = "nurse"
    wears = ("slate", "linen", "pale", "signal")
    build = Build(shoulder=14.2, wide=0.82, deep=0.86, leg=0.86, hand=0.80)
    sleeves = Sleeves("slate", "plain", band="linen", thick=0.82)
    gloves = "linen"
    back = (14, 17.5, 17, 15, 17)
    crown = (11.0, 8.0, 15.0)
    cut = Cut(hem=7.0, wide=0.82, deep=0.86, flare=1.62)

    def cloth(self, seen, angle, up):
        folds = 0.75 * np.cos(angle * 8 + 0.3) * np.clip((32 - up) / 14, 0, 1)
        colours = woven(seen, 561, "slate", fold=folds)
        colours[seen.mask & (up < self.cut.hem + 1.8)] = RAMP["slate"][0]
        return colours

    def trunk(self, w):
        wardrobe.garment(w, self.cut, self.cloth)
        wardrobe.white_apron(w, self.cut, "linen", "signal")

    def collar_cloth(self, seen, angle, across):
        colours = woven(seen, 563, "linen", dim=-0.06)
        colours[across > 0.9] = RAMP["linen"][0]
        return colours

    def dress(self, w):
        self.trunk(w)
        wardrobe.loft(
            w, [0.12, 0.6, 1.2, 1.9, 2.6, np.pi],
            [(9.8, 0.6, 53), (8.8, 4.0, 55), (4.0, 7.4, 58), (-3.0, 7.4, 60), (-6.0, 4.0, 61), (-7.0, 0, 61)],
            [(12.6, 3.2, 47), (11.6, 9.0, 49), (5.0, 12.0, 52), (-4.6, 11.4, 54), (-9.6, 6.0, 54), (-10.8, 0, 54)],
            self.collar_cloth, thick=1.2)
        wardrobe.features(w, "pale", 0.96, 1.6, hair="ginger")
        wardrobe.kerchief(w, "linen", "signal")


class Conductor(Newcomer):
    """The cap and the red coat of the railway, a white moustache, and the bag for the fares."""

    name = "conductor"
    wears = ("burgundy", "linen", "skin", "gilt", "crown", "bag", "brass")
    build = Build(shoulder=16.8, wide=1.0, deep=1.04)
    sleeves = Sleeves("burgundy", "plain", thick=0.94)
    back = (13, 15.5, 16, 16, 17)
    crown = (13.2, 11.0, 16.0)
    cut = Cut(hem=16.0, wide=1.0, deep=1.04, flare=1.18)

    def cloth(self, seen, angle, up):
        folds = 0.45 * np.cos(angle * 6 + 0.2) * np.clip((34 - up) / 12, 0, 1)
        colours = woven(seen, 571, "burgundy", fold=folds)
        colours[body.seams(seen, (angle > 0.03).astype(int)) & (np.abs(angle) < 1)] = INK
        colours[(np.abs(angle) > np.pi - 0.05) & (up < 32)] = INK
        braid = (up > self.cut.hem + 2.4) & (up < self.cut.hem + 4.6)
        colours[braid] = RAMP["gilt"][2]
        colours[seen.mask & (up < self.cut.hem + 1.6)] = INK
        return colours

    def trunk(self, w):
        wardrobe.garment(w, self.cut, self.cloth)
        wardrobe.belt(w, self.cut, 32.5, 3.8)
        wardrobe.buckle(w, self.cut, 0.0, 32.5, 6, 6)
        for up in (46, 39.5, 25):
            for angle in (-0.42, 0.42):
                wardrobe.button(w, self.cut, angle, up)

    def collar_cloth(self, seen, angle, across):
        colours = woven(seen, 573, "burgundy", dim=0.08)
        colours[across > 0.80] = RAMP["gilt"][2]
        return colours

    def dress(self, w):
        self.trunk(w)
        body.strap(w.figure, w.view, w.chest)
        wardrobe.loft(
            w, [0.2, 0.7, 1.4, 2.1, 2.7, np.pi],
            [(11.0, 1.4, 55), (9.6, 5.6, 57), (2.4, 9.2, 60), (-4.6, 8.0, 63), (-7.4, 4.0, 64), (-8.2, 0, 64)],
            [(13.4, 2.8, 48), (12.0, 9.6, 50), (3.4, 12.4, 53), (-6.4, 10.8, 55), (-10.4, 5.4, 55), (-11.6, 0, 55)],
            self.collar_cloth, thick=1.6)
        wardrobe.features(w, "skin", hair="linen")
        wardrobe.whiskers(w, "linen")
        wardrobe.peaked_cap(w, "burgundy", "gilt")
        wardrobe.pouch(w, self.cut, 0.95, 29, "bag", 9, 12)


PEOPLE = [Lineman(), Officer(), Trapper(), Welder(), Student(), Hunter(), Miner(), Hiker(), Drifter(), Fisher(), Diver(), Nurse(), Conductor()]
