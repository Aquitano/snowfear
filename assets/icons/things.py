"""Everything that is not a gun: goods, parts, gear, machines, what lies out there, and the skills."""
from math import cos, pi, sin


# ---- goods ------------------------------------------------------------------------------------------

def lump(icon, x, y, r):
    """A piece of coal: broken faces, of which one shines."""
    icon.poly("iron", 1, (x - r, y), (x - r // 2, y - r + 1), (x + r // 2, y - r + 1), (x + r, y - 1), (x + r - 1, y + r // 2), (x + r // 3, y + r - 1), (x - r // 2, y + r - 1))
    icon.poly("iron", 0, (x + 1, y), (x + r, y - 1), (x + r - 1, y + r // 2), (x + r // 3, y + r - 1), (x - 1, y + r - 1))
    icon.poly("iron", 3, (x - r + 1, y), (x - r // 2, y - r + 2), (x, y - 1), (x - 2, y + 1))
    icon.poly("iron", 2, (x - r // 2 + 1, y - r + 2), (x + r // 2, y - r + 2), (x + r - 2, y - 1), (x + 1, y - 1))
    return icon.line("iron", 4, (x - r // 2, y - r + 2), (x - r // 2 + 2, y - r + 2)).dots("iron", 4, (x - r + 2, y - 1))


def coal(icon):
    return lump(lump(lump(icon, 12, 7, 6), 7, 15, 6), 16, 16, 6)


def plank(icon, x, y, right):
    icon.box("timber", (3, 2, 1), x, y, 4, right, 2)
    icon.line("timber", 2, (x - 1, y - 4), (x + right - 3, y - 2 - right // 2))
    return icon


def wood(icon):
    plank(icon, 6, 21, 15)
    plank(icon, 6, 15, 15)
    plank(icon, 6, 9, 15)
    return icon.dots("timber", 0, (9, 18), (17, 15), (12, 12), (18, 9), (10, 6), (3, 8), (3, 14), (3, 20))


def cog(icon, x, y, r, ramp="scale", teeth=8):
    for tooth in range(teeth):
        way = 2 * pi * (tooth + 0.5) / teeth
        cx, cy = x + (r - 0.4) * cos(way), y + (r - 0.4) * sin(way)
        icon.rect(ramp, 2 if cx + cy < x + y else 1, round(cx) - 1, round(cy) - 1, round(cx) + 1, round(cy) + 1)
    icon.ball(ramp, (3, 2, 2, 1), x, y, r - 1.2)
    icon.ball(ramp, (0, 1), x, y, r * 0.42)
    icon.ball("line", (0, 0), x, y, r * 0.27)
    return icon


def scrap(icon):
    icon.poly("iron", 2, (11, 12), (21, 9), (22, 18), (13, 22))
    icon.line("iron", 4, (11, 12), (21, 9)).line("iron", 1, (13, 21), (21, 18)).dots("iron", 4, (19, 12), (15, 19)).dots("iron", 0, (19, 15), (17, 18))
    cog(icon, 9, 9, 7.6)
    icon.tube("blade", (3, 1), 4, 21, 9, 18)
    return icon.rect("blade", 2, 2, 19, 5, 22).dots("blade", 3, (2, 19), (3, 19)).dots("blade", 0, (5, 22), (4, 22))


def cartridge(icon, x, y, high=9, tip=("blade", (3, 2, 1, 0))):
    icon.rect("gold", 3, x, y, x + 4, y + high)
    for step, tone in enumerate((3, 4, 3, 2, 1)):
        icon.line("gold", tone, (x + step, y), (x + step, y + high))
    icon.line("gold", 0, (x, y + high - 1), (x + 4, y + high - 1))
    ramp, tones = tip
    for step, tone in enumerate(tones[:3]):
        icon.line(ramp, tone, (x + 1 + step, y - 4), (x + 1 + step, y - 1))
    icon.line(ramp, tones[1], (x, y - 1), (x, y - 2)).line(ramp, tones[3], (x + 4, y - 1), (x + 4, y - 2)).dots(ramp, tones[0], (x + 2, y - 5))
    return icon


def rounds(icon):
    cartridge(icon, 13, 8, 11)
    cartridge(icon, 3, 8, 11)
    return cartridge(icon, 8, 10, 12)


# ---- parts for guns ---------------------------------------------------------------------------------

def drum(icon):
    icon.ball("iron", (3, 2, 2, 1), 12, 12, 10)
    for shot in range(8):
        way = 2 * pi * shot / 8 + 0.4
        x, y = round(12 + 6.8 * cos(way)), round(12 + 6.8 * sin(way))
        icon.rect("gold", 2, x - 1, y - 1, x + 1, y + 1).dots("gold", 4, (x - 1, y - 1)).dots("gold", 0, (x + 1, y + 1))
    icon.ball("blade", (3, 2, 1, 0), 12, 12, 3.6)
    return icon.rect("line", 0, 11, 11, 13, 13).dots("iron", 4, (5, 6), (6, 5), (7, 4), (4, 8))


def barrel(icon):
    for step, tone in enumerate((3, 2, 2, 1, 0)):
        icon.line("blade", tone, (2 + step, 17 + step), (16 + step, 3 + step)).line("blade", tone, (2 + step, 18 + step), (17 + step, 3 + step))
    for at in (0, 7):
        icon.line("iron", 2, (4 + at, 14 - at), (9 + at, 19 - at), wide=2).dots("iron", 4, (4 + at, 14 - at), (5 + at, 15 - at))
    icon.ball("blade", (3, 1), 19, 5, 2.9)
    return icon.ball("k", (0, 0), 19, 5, 1.6)


def hot(icon):
    icon.poly("ember", 0, (3, 11), (5, 4), (7, 6), (9, 1), (12, 5), (15, 1), (17, 6), (20, 4), (21, 11))
    icon.poly("ember", 1, (5, 11), (6, 7), (8, 8), (9, 4), (12, 8), (15, 4), (17, 8), (18, 7), (19, 11))
    cartridge(icon, 13, 12, 9, ("ember", (4, 3, 2, 1)))
    return cartridge(icon, 6, 12, 9, ("ember", (4, 3, 2, 1)))


def spike(icon):
    icon.poly("blade", 3, (21, 2), (9, 11), (11, 13))
    icon.poly("blade", 1, (21, 2), (11, 13), (13, 15))
    icon.line("blade", 2, (20, 3), (11, 12))
    icon.line("gold", 2, (6, 10), (14, 18), wide=2).line("gold", 4, (6, 10), (13, 17))
    icon.tube("timber", (3, 2, 1), 7, 14, 3, 18).tube("timber", (2, 2, 1), 8, 15, 4, 19)
    return icon.ball("gold", (4, 3, 1), 4, 20, 1.6)


# ---- gear -------------------------------------------------------------------------------------------

def jacket(icon, ramp, tones):
    """A coat that hangs there, without what makes it one coat and not the other."""
    light, middle, dark = tones
    icon.poly(ramp, middle, (7, 4), (16, 4), (21, 8), (22, 17), (18, 18), (17, 12), (18, 22), (5, 22), (6, 12), (5, 18), (1, 17), (2, 8))
    icon.poly(ramp, light, (7, 5), (2, 9), (2, 16), (4, 16), (6, 9))
    icon.poly(ramp, dark, (18, 7), (20, 9), (21, 16), (19, 17), (17, 11), (17, 21), (13, 21), (13, 6))
    icon.line("k", 0, (6, 11), (5, 17)).line("k", 0, (17, 11), (18, 17)).line("k", 0, (12, 9), (12, 22))
    return icon


def padded_coat(icon):
    jacket(icon, "gold", (3, 2, 1))
    for y in (9, 12, 18, 21):
        icon.line("gold", 0, (7, y), (16, y))
    for x, y in ((2, 11), (2, 14), (19, 11), (19, 14)):
        icon.line("gold", 0, (x, y), (x + 2, y))
    icon.poly("fur", 3, (6, 4), (9, 2), (14, 2), (17, 4), (14, 7), (9, 7)).poly("k", 0, (10, 3), (13, 3), (12, 6), (11, 6))
    icon.rect("timber", 1, 6, 15, 17, 16).rect("scale", 3, 11, 15, 12, 16)
    for x in (8, 13):
        icon.rect("iron", 3, x, 9, x + 2, 13).line("iron", 4, (x, 9), (x + 2, 9)).line("iron", 1, (x + 2, 10), (x + 2, 13))
    return icon


def conductors_coat(icon):
    jacket(icon, "teal", (4, 3, 1))
    icon.poly("teal", 4, (8, 4), (11, 4), (12, 10), (9, 8)).poly("teal", 2, (15, 4), (13, 4), (12, 10), (15, 8))
    icon.rect("k", 0, 11, 3, 12, 5)
    for x in (9, 15):
        for y in (12, 16, 20):
            if (x, y) != (15, 16):
                icon.dots("gold", 4, (x, y)).dots("gold", 2, (x, y + 1))
    icon.line("gold", 3, (3, 8), (6, 6)).line("gold", 2, (17, 6), (20, 8))
    return icon.line("gold", 2, (2, 15), (4, 15)).line("gold", 1, (19, 15), (21, 15))


def boot(icon, x, y, ramp="scale", tones=(2, 1, 0)):
    light, middle, dark = tones
    icon.rect(ramp, middle, x, y, x + 6, y + 11).rect(ramp, light, x, y, x + 2, y + 9).rect(ramp, dark, x + 5, y + 1, x + 6, y + 9)
    icon.poly(ramp, middle, (x, y + 8), (x + 6, y + 7), (x + 11, y + 10), (x + 11, y + 12), (x, y + 12))
    icon.line(ramp, light, (x + 7, y + 8), (x + 10, y + 10)).dots("shine", 0, (x + 9, y + 10), (x + 8, y + 9))
    icon.line("dark", 1, (x, y + 13), (x + 11, y + 13)).line("fur", 3, (x, y), (x + 6, y)).line("fur", 1, (x, y + 1), (x + 6, y + 1))
    return icon.dots("fur", 4, (x + 5, y + 3), (x + 6, y + 5), (x + 5, y + 5), (x + 6, y + 7), (x + 7, y + 7))


def boots(icon):
    return boot(boot(icon, 10, 4), 2, 8)


def tin(icon):
    icon.ball("iron", (3, 2, 1, 1), 12, 15, 10, 6.5)
    icon.ball("iron", (0, 0), 12, 13, 8.6, 4.8)
    icon.ball("ember", (3, 2, 1, 0), 12, 13.4, 7.2, 3.8)
    icon.dots("ember", 4, (9, 12), (12, 13), (10, 14), (14, 12)).dots("scale", 0, (15, 14), (7, 13), (12, 11), (11, 15))
    icon.poly("gold", 2, (5, 7), (8, 2), (18, 2), (21, 7), (18, 9), (8, 9)).line("gold", 4, (6, 6), (8, 3)).line("gold", 4, (8, 3), (15, 3))
    icon.poly("gold", 1, (8, 8), (20, 7), (18, 9)).rect("gold", 3, 11, 5, 14, 6)
    return icon.dots("ember", 3, (3, 8), (21, 11)).line("iron", 4, (3, 15), (5, 18))


def flare(icon):
    for step, tone in enumerate((1, 1, 0, 0)):
        icon.line("red", tone, (3 + step, 17 + step), (12 + step, 8 + step)).line("red", tone, (3 + step, 18 + step), (13 + step, 8 + step))
    icon.line("ember", 1, (3, 17), (11, 9)).line("wrap", 3, (6, 14), (9, 17), wide=2)
    icon.poly("ember", 1, (12, 9), (10, 4), (14, 5), (16, 1), (18, 5), (22, 4), (20, 8), (22, 12), (17, 12), (15, 11))
    icon.poly("ember", 2, (13, 9), (13, 6), (15, 6), (16, 3), (18, 6), (20, 6), (19, 8), (20, 11), (16, 11))
    return icon.ball("ember", (4, 4, 3), 16, 8, 2.6).dots("ember", 3, (8, 3), (21, 15), (12, 2))


def pry_bar(icon, paint=(1, 1, 0), steel=(3, 2, 1)):
    for step, tone in enumerate(paint):
        icon.line("red", tone, (5 + step, 17 + step), (15 + step, 7 + step)).line("red", tone, (6 + step, 17 + step), (16 + step, 7 + step))
    icon.poly("blade", steel[1], (14, 7), (17, 3), (20, 3), (22, 6), (21, 10), (19, 10), (19, 7), (17, 9))
    icon.line("blade", steel[0], (14, 6), (17, 3)).line("blade", steel[0], (17, 3), (20, 3)).line("blade", steel[2], (19, 7), (19, 10))
    icon.poly("blade", steel[1], (5, 16), (2, 19), (2, 21), (5, 21), (8, 19)).line("blade", steel[0], (4, 16), (2, 19)).line("blade", steel[2], (5, 21), (7, 20))
    return icon.dots("blade", steel[1], (9, 14), (12, 11), (11, 11))


def sharp_bar(icon):
    pry_bar(icon)
    icon.poly("frost", 3, (17, 2), (21, 3), (22, 8), (22, 12), (20, 8), (19, 5))
    return icon.line("frost", 3, (9, 3), (9, 7)).line("frost", 3, (7, 5), (11, 5)).dots("frost", 2, (9, 2), (9, 8), (6, 5), (12, 5)).dots("frost", 3, (14, 18), (17, 15)).dots("frost", 1, (15, 17), (16, 16))


# ---- machines ---------------------------------------------------------------------------------------

def stove(icon):
    icon.tube("iron", (3, 2, 1), 13, 1, 13, 8)
    icon.box("iron", (3, 2, 1), 11, 21, 8, 9, 11)
    icon.line("iron", 4, (3, 6), (11, 10)).line("iron", 4, (11, 10), (20, 6))
    icon.poly("k", 0, (4, 9), (9, 12), (9, 17), (4, 14)).poly("ember", 1, (5, 11), (8, 13), (8, 16), (5, 14))
    icon.poly("ember", 2, (5, 12), (8, 14), (8, 16), (5, 14)).dots("ember", 4, (6, 14), (7, 14)).dots("ember", 3, (5, 13), (8, 15), (7, 15))
    icon.dots("gold", 3, (10, 15)).rect("scale", 1, 14, 13, 15, 14).dots("scale", 2, (18, 10))
    return icon.line("dark", 0, (4, 18), (4, 20)).line("dark", 0, (19, 18), (19, 19))


def better_stove(icon):
    icon.tube("gold", (4, 3, 1), 15, 1, 15, 6).tube("iron", (3, 2, 1), 9, 2, 9, 7)
    icon.box("iron", (3, 2, 1), 11, 22, 9, 10, 13)
    icon.line("gold", 3, (2, 5), (11, 9)).line("gold", 4, (2, 5), (6, 7)).line("gold", 2, (11, 9), (21, 4))
    icon.line("gold", 2, (2, 16), (11, 21)).line("gold", 1, (11, 21), (21, 16))
    icon.poly("k", 0, (3, 8), (9, 11), (9, 17), (3, 14)).poly("ember", 2, (4, 10), (8, 12), (8, 16), (4, 14)).poly("ember", 3, (4, 12), (8, 14), (8, 16), (4, 14))
    icon.dots("ember", 4, (5, 13), (6, 14), (7, 14), (6, 13)).line("iron", 0, (6, 11), (6, 15))
    icon.poly("k", 0, (13, 12), (19, 9), (19, 13), (13, 16)).poly("ember", 1, (14, 13), (18, 11), (18, 12), (14, 14)).dots("ember", 3, (15, 13), (17, 12))
    return icon


def workbench(icon):
    for x, y in ((2, 18), (12, 22), (20, 18)):
        icon.rect("timber", 1, x, y - 7, x + 1, y).line("timber", 0, (x + 1, y - 7), (x + 1, y))
    icon.poly("timber", 0, (4, 15), (12, 19), (20, 15), (20, 16), (12, 20), (4, 16))
    icon.box("timber", (3, 1, 0), 12, 16, 10, 9, 3)
    icon.line("timber", 2, (5, 8), (14, 12)).line("timber", 2, (9, 6), (18, 10))
    icon.rect("iron", 2, 13, 4, 18, 9).rect("iron", 3, 13, 4, 14, 9).line("iron", 4, (13, 4), (18, 4)).rect("k", 0, 15, 5, 16, 6).line("blade", 3, (11, 7), (12, 7)).line("iron", 1, (18, 5), (18, 9))
    icon.line("timber", 3, (5, 9), (9, 6)).line("timber", 1, (5, 10), (9, 7)).rect("blade", 2, 8, 3, 10, 6).line("blade", 3, (8, 3), (8, 5))
    return icon


def press(icon):
    icon.box("iron", (3, 2, 1), 11, 22, 9, 10, 4)
    icon.tube("iron", (4, 3, 2, 1), 3, 4, 3, 16)
    icon.rect("red", 1, 3, 3, 17, 7).line("ember", 1, (3, 3), (17, 3)).line("red", 0, (4, 7), (17, 7))
    icon.tube("blade", (3, 2, 1), 13, 8, 13, 12).rect("blade", 1, 11, 12, 17, 13).line("blade", 3, (11, 12), (16, 12))
    icon.line("iron", 4, (17, 5), (21, 2)).ball("red", (1, 0), 21, 2.4, 1.8)
    icon.rect("gold", 3, 13, 14, 15, 17).line("gold", 4, (13, 14), (13, 17)).line("gold", 1, (15, 14), (15, 17))
    return icon.rect("gold", 2, 8, 15, 9, 17).dots("gold", 4, (8, 15)).dots("gold", 4, (8, 5)).dots("gold", 2, (6, 5))


def gun_vice(icon):
    icon.line("timber", 1, (4, 13), (4, 21), wide=2).line("timber", 0, (19, 13), (19, 21), wide=2)
    icon.rect("timber", 3, 2, 12, 21, 13).rect("timber", 1, 2, 14, 21, 16)
    icon.rect("iron", 2, 8, 6, 15, 15).rect("iron", 3, 8, 6, 10, 15).line("iron", 4, (8, 6), (15, 6)).rect("k", 0, 11, 7, 12, 9)
    icon.tube("blade", (3, 2, 1), 2, 7, 21, 7).rect("iron", 2, 9, 6, 10, 10).rect("iron", 1, 13, 6, 14, 10).line("iron", 4, (9, 6), (9, 10))
    icon.poly("timber", 2, (1, 6), (6, 7), (6, 10), (3, 12), (1, 12)).line("timber", 3, (1, 6), (5, 7))
    icon.line("blade", 2, (11, 17), (11, 20)).line("blade", 3, (8, 18), (15, 18))
    return icon.ball("gold", (4, 2), 8, 18, 1).ball("gold", (4, 2), 15, 18, 1).rect("gold", 2, 11, 2, 12, 5).dots("gold", 4, (11, 2))


def watchdog(icon):
    icon.line("iron", 3, (11, 13), (4, 21), wide=2).line("iron", 1, (13, 13), (20, 21), wide=2).line("iron", 2, (12, 13), (12, 22), wide=2)
    icon.box("gold", (4, 2, 1), 10, 14, 7, 6, 6)
    icon.tube("iron", (4, 2, 1), 11, 8, 21, 8).tube("iron", (3, 1, 0), 12, 11, 21, 11)
    icon.rect("k", 0, 21, 8, 21, 9).rect("k", 0, 21, 11, 21, 12)
    icon.rect("iron", 2, 7, 1, 12, 4).line("iron", 4, (7, 1), (11, 1))
    return icon.rect("frost", 3, 10, 2, 12, 3).dots("frost", 1, (9, 2), (9, 3)).rect("scale", 1, 4, 9, 5, 10)


def stool(icon):
    for x0, y0, x1, y1, tone in ((7, 11, 4, 20, 2), (16, 11, 19, 20, 0), (12, 13, 12, 22, 1)):
        icon.line("timber", tone, (x0, y0), (x1, y1), wide=2)
    icon.line("timber", 1, (6, 16), (17, 16))
    icon.ball("timber", (1, 1, 0), 12, 10, 9, 4.4).ball("timber", (3, 3, 2), 12, 8, 9, 4.2)
    return icon.line("timber", 1, (6, 9), (14, 11)).line("timber", 1, (8, 6), (17, 8))


def table(icon):
    for x, y in ((2, 18), (12, 22), (20, 18)):
        icon.rect("timber", 1, x, y - 8, x + 1, y).line("timber", 0, (x + 1, y - 8), (x + 1, y))
    icon.box("timber", (3, 1, 0), 12, 15, 10, 9, 2)
    icon.line("timber", 2, (5, 8), (14, 12)).line("timber", 2, (9, 6), (18, 10))
    icon.poly("wrap", 4, (9, 8), (12, 6), (16, 8), (13, 10)).line("wrap", 1, (11, 8), (13, 9))
    icon.rect("teal", 4, 6, 4, 9, 8).line("frost", 2, (6, 4), (6, 8)).line("teal", 1, (9, 5), (9, 8)).line("k", 0, (7, 4), (8, 4))
    return icon


def sickbed(icon):
    icon.poly("frost", 2, (14, 1), (22, 5), (22, 14), (14, 10)).line("frost", 3, (14, 1), (22, 5)).line("frost", 1, (22, 6), (22, 14))
    icon.line("iron", 2, (2, 16), (2, 21)).line("iron", 3, (8, 19), (8, 22)).line("iron", 1, (21, 14), (21, 18))
    icon.box("frost", (3, 2, 1), 8, 20, 6, 14, 4)
    icon.poly("navy", 4, (2, 13), (8, 16), (16, 12), (10, 9)).poly("navy", 3, (2, 13), (8, 16), (8, 19), (2, 16)).poly("navy", 2, (8, 16), (16, 12), (16, 15), (8, 19))
    icon.rect("red", 1, 18, 4, 19, 10).poly("red", 1, (16, 5), (21, 7), (21, 9), (16, 7)).line("ember", 1, (18, 4), (18, 9))
    return icon.line("frost", 3, (10, 9), (16, 12))


def forge(icon):
    icon.poly("iron", 2, (5, 1), (13, 1), (13, 5), (20, 9), (20, 11), (3, 11), (3, 9), (5, 6)).poly("iron", 3, (5, 1), (8, 1), (8, 6), (5, 10), (3, 10), (5, 6)).line("gold", 3, (3, 11), (20, 11))
    icon.rect("iron", 1, 4, 12, 5, 15).rect("iron", 0, 18, 12, 19, 15)
    icon.rect("red", 0, 3, 16, 20, 22).line("red", 1, (3, 16), (20, 16)).line("k", 0, (3, 19), (20, 19)).dots("k", 0, (7, 17), (7, 18), (14, 17), (14, 18), (10, 20), (10, 21), (17, 20), (17, 21), (4, 20), (4, 21))
    icon.poly("ember", 0, (6, 15), (8, 12), (12, 13), (15, 12), (17, 15)).poly("ember", 2, (8, 15), (10, 13), (12, 14), (14, 13), (15, 15))
    return icon.line("ember", 4, (10, 15), (13, 15)).dots("ember", 4, (11, 14)).dots("ember", 3, (9, 11), (14, 10))


# ---- what lies out there ----------------------------------------------------------------------------

def frame(icon):
    icon.rect("gold", 2, 2, 4, 21, 20).line("gold", 4, (2, 4), (21, 4)).line("gold", 3, (2, 4), (2, 20)).line("gold", 0, (21, 5), (21, 20)).line("gold", 0, (3, 20), (21, 20))
    icon.line("steel", 1, (6, 3), (12, 1)).line("steel", 1, (12, 1), (17, 3))
    return icon.rect("k", 0, 4, 6, 19, 18)


def picture(icon):
    frame(icon).rect("frost", 2, 5, 7, 18, 11).rect("frost", 3, 5, 7, 9, 8)
    icon.poly("leaf", 1, (5, 11), (8, 8), (11, 11)).poly("leaf", 2, (10, 11), (15, 7), (18, 10), (18, 11))
    icon.rect("rim", 3, 5, 12, 18, 17).line("frost", 1, (6, 14), (10, 14)).line("frost", 1, (13, 16), (17, 16)).line("rim", 2, (5, 17), (11, 17))
    return icon.line("timber", 2, (11, 14), (15, 14)).line("timber", 0, (12, 15), (14, 15)).dots("wrap", 4, (13, 13), (13, 12))


def portrait(icon):
    frame(icon).rect("wrap", 0, 5, 7, 18, 17).rect("wrap", 1, 5, 7, 11, 12)
    for x, y, ramp in ((7, 9, "dark"), (12, 8, "wine"), (16, 10, "navy")):
        icon.rect(ramp, 2, x - 2, y + 3, x + 2, 17).rect(ramp, 0, x + 1, y + 3, x + 2, 17)
        icon.rect("skin", 3, x - 1, y, x + 1, y + 2).dots("skin", 1, (x + 1, y + 2), (x + 1, y + 1)).line("dark", 0, (x - 1, y - 1), (x + 1, y - 1))
        icon.dots("k", 0, (x - 1, y + 1), (x + 1, y + 1))
    icon.rect("skin", 3, 11, 13, 13, 14).line("dark", 1, (11, 12), (13, 12)).rect("fur", 3, 10, 15, 14, 17).dots("k", 0, (11, 13), (13, 13))
    return icon


def radio(icon):
    icon.line("blade", 2, (17, 8), (20, 1)).dots("blade", 3, (20, 1))
    icon.rect("timber", 1, 2, 8, 21, 20).rect("timber", 2, 2, 8, 20, 19).line("timber", 3, (2, 8), (21, 8)).line("timber", 3, (2, 8), (2, 19)).line("timber", 0, (3, 20), (21, 20))
    icon.ball("dark", (1, 0), 8, 14, 4.2)
    for y in (11, 13, 15, 17):
        icon.line("wrap", 2, (6, y), (10, y))
    icon.rect("k", 0, 13, 10, 19, 12).rect("ember", 3, 14, 11, 18, 11).dots("red", 1, (16, 11))
    icon.ball("gold", (4, 2), 15, 16, 1.4).ball("gold", (4, 2), 19, 16, 1.4)
    return icon.line("dark", 0, (4, 21), (6, 21)).line("dark", 0, (17, 21), (19, 21))


def cactus(icon):
    icon.tube("leaf", (3, 2, 2, 1, 0), 9, 3, 9, 14).line("leaf", 2, (10, 2), (12, 2))
    icon.tube("leaf", (3, 2, 1), 3, 6, 3, 10).tube("leaf", (3, 2), 4, 10, 8, 10).tube("leaf", (3, 2, 1), 18, 4, 18, 8).tube("leaf", (2, 1), 14, 9, 19, 9)
    icon.dots("wrap", 4, (10, 5), (12, 8), (10, 11), (4, 7), (19, 5), (12, 4)).dots("ember", 1, (11, 1), (10, 1)).dots("ember", 3, (11, 2))
    icon.poly("scale", 2, (5, 15), (18, 15), (16, 22), (7, 22)).rect("scale", 3, 4, 14, 19, 15).poly("scale", 1, (14, 16), (17, 16), (16, 22), (13, 22))
    return icon.line("scale", 0, (5, 16), (18, 16)).line("scale", 3, (7, 17), (8, 21))


def lemon_tree(icon):
    icon.box("timber", (3, 2, 1), 12, 23, 5, 5, 6).line("iron", 3, (7, 19), (12, 21)).line("iron", 1, (12, 21), (17, 19))
    icon.tube("timber", (3, 1), 11, 11, 11, 15)
    icon.ball("leaf", (3, 2, 1, 0), 7, 9, 5).ball("leaf", (3, 2, 1, 0), 17, 9, 5).ball("leaf", (3, 3, 2, 1, 0), 12, 6, 5.6)
    for x, y in ((5, 9), (12, 5), (18, 8), (10, 11), (15, 12)):
        icon.rect("gold", 3, x, y, x + 1, y + 1).dots("gold", 4, (x, y)).dots("gold", 1, (x + 1, y + 1))
    return icon


def searchlight(icon):
    icon.line("iron", 2, (12, 17), (5, 22), wide=2).line("iron", 3, (12, 17), (18, 22), wide=2).line("iron", 1, (12, 17), (12, 22), wide=2)
    icon.line("iron", 3, (6, 12), (8, 17)).line("iron", 3, (8, 17), (16, 17)).line("iron", 1, (16, 17), (18, 12))
    icon.poly("iron", 2, (3, 6), (10, 2), (15, 4), (17, 15), (11, 17), (4, 13)).poly("iron", 1, (4, 13), (11, 17), (17, 15), (16, 11), (10, 14))
    icon.ball("iron", (4, 3, 2), 15, 9, 6.6).ball("frost", (3, 3, 2, 1), 15.5, 9, 5)
    return icon.line("wrap", 4, (13, 6), (15, 5)).dots("wrap", 4, (12, 8), (12, 9))


def pit_lamp(icon):
    icon.line("gold", 2, (8, 4), (11, 1)).line("gold", 3, (11, 1), (14, 1)).line("gold", 2, (14, 1), (16, 4))
    icon.poly("gold", 2, (8, 5), (15, 5), (17, 8), (6, 8)).line("gold", 4, (8, 5), (12, 5)).rect("gold", 1, 7, 8, 16, 9)
    icon.rect("ember", 2, 8, 10, 15, 16).ball("ember", (4, 4, 3), 11.5, 13, 2.6, 3.4)
    icon.line("gold", 3, (7, 10), (7, 16)).line("gold", 1, (16, 10), (16, 16))
    icon.rect("gold", 2, 6, 17, 17, 21).line("gold", 4, (6, 17), (13, 17)).line("gold", 0, (6, 21), (17, 21)).rect("gold", 1, 14, 18, 17, 20)
    return icon


def clock(icon):
    icon.ball("gold", (4, 3, 2, 1, 0), 12, 12, 10.4)
    icon.ball("wrap", (4, 4, 4, 3), 12, 12, 8)
    for step in range(12):
        way = 2 * pi * step / 12
        icon.dots("dark", 0 if step % 3 == 0 else 3, (round(12 + 6.6 * cos(way)), round(12 + 6.6 * sin(way))))
    icon.line("k", 0, (12, 12), (12, 7)).line("k", 0, (12, 12), (15, 14)).line("red", 1, (12, 12), (9, 15))
    return icon.dots("gold", 3, (12, 12)).dots("dead", 5, (8, 7), (7, 8), (9, 6))


def lantern(icon):
    icon.line("iron", 3, (8, 5), (9, 2)).line("iron", 3, (9, 2), (14, 2)).line("iron", 2, (14, 2), (16, 5))
    icon.poly("iron", 2, (8, 5), (15, 5), (18, 8), (5, 8)).line("iron", 4, (8, 5), (12, 5))
    icon.rect("ember", 2, 7, 9, 16, 17).rect("ember", 3, 8, 10, 14, 16).ball("ember", (4, 4), 11.5, 13, 2.4, 3.2)
    icon.line("iron", 3, (6, 9), (6, 17)).line("iron", 1, (17, 9), (17, 17)).line("iron", 2, (6, 13), (8, 13)).line("iron", 2, (15, 13), (17, 13))
    icon.rect("iron", 2, 5, 18, 18, 21).line("iron", 4, (5, 18), (12, 18)).line("iron", 1, (6, 21), (18, 21)).rect("gold", 3, 10, 19, 13, 20)
    return icon.dots("dead", 5, (8, 10), (8, 11), (9, 10))


def chair(icon):
    icon.tube("timber", (3, 1), 5, 2, 5, 21).tube("timber", (2, 0), 14, 5, 14, 13)
    for y in (4, 8):
        icon.poly("timber", 2, (7, y), (13, y + 3), (13, y + 5), (7, y + 2)).line("timber", 3, (7, y), (13, y + 3))
    icon.poly("timber", 3, (5, 14), (12, 11), (20, 14), (13, 18)).line("timber", 1, (6, 15), (13, 19)).line("timber", 0, (13, 19), (20, 15))
    icon.line("timber", 2, (9, 13), (16, 16))
    return icon.tube("timber", (2, 0), 12, 19, 12, 22).tube("timber", (1, 0), 19, 16, 19, 19).line("wrap", 4, (18, 20), (21, 20))


def pears(icon):
    for x, y in ((4, 9), (13, 9), (8, 12)):
        icon.rect("blade", 2, x, y - 7, x + 7, y + 8).line("blade", 3, (x, y - 7), (x, y + 8)).line("blade", 1, (x + 7, y - 7), (x + 7, y + 8))
        icon.line("blade", 3, (x, y - 7), (x + 7, y - 7)).line("blade", 0, (x, y - 5), (x + 7, y - 5))
        icon.rect("wrap", 4, x, y - 3, x + 7, y + 5).rect("wrap", 2, x + 6, y - 3, x + 7, y + 5)
        icon.ball("leaf", (3, 3, 2), x + 3, y + 2.4, 2.4).rect("leaf", 3, x + 3, y - 1, x + 4, y).dots("timber", 0, (x + 4, y - 2))
    return icon


def core(icon):
    """A case of lead with a window that shines."""
    icon.box("iron", (4, 2, 1), 11, 21, 8, 8, 11)
    icon.line("gold", 3, (4, 7), (11, 10)).line("gold", 2, (11, 10), (18, 7))
    icon.rect("blade", 3, 13, 13, 16, 16).rect("blade", 2, 6, 13, 9, 16)
    return icon.line("line", 1, (8, 5), (8, 2)).line("line", 1, (14, 5), (14, 2)).line("iron", 4, (8, 2), (14, 2))


def counter(icon):
    """A yellow box with a dial, and the tube that listens."""
    icon.box("gold", (4, 3, 1), 9, 21, 7, 7, 9)
    icon.ball("blade", (3, 3, 2, 2), 8, 14, 3.0).line("line", 1, (8, 14), (10, 12))
    icon.line("iron", 3, (5, 7), (5, 4)).line("iron", 3, (13, 8), (13, 5)).line("iron", 4, (5, 4), (13, 5))
    return icon.tube("iron", (4, 2), 20, 21, 20, 9)


def toy(icon):
    icon.box("red", (1, 1, 0), 9, 18, 6, 12, 5).box("timber", (3, 2, 1), 7, 13, 5, 4, 5)
    icon.tube("gold", (4, 3, 1), 15, 5, 15, 9).line("gold", 3, (14, 4), (18, 4)).line("ember", 1, (9, 13), (20, 8))
    icon.poly("ember", 3, (4, 8), (6, 9), (6, 11), (4, 10))
    for x, y in ((5, 17), (11, 19), (17, 16)):
        icon.ball("gold", (4, 3, 1), x, y, 2.4).dots("k", 0, (x, y))
    return icon.line("wrap", 4, (3, 19), (1, 21)).ball("wrap", (4, 3), 20, 3, 1.6).dots("wrap", 3, (19, 1))


# ---- skills -----------------------------------------------------------------------------------------

def fist(icon, x, y, ramp="scale", tones=(3, 2, 1, 0)):
    """A gloved hand that is closed, from the front."""
    a, b, c, d = tones
    icon.rect(ramp, b, x, y, x + 11, y + 8)
    for finger in range(4):
        at = x + finger * 3
        icon.rect(ramp, a, at, y, at + 1, y + 4).line(ramp, d, (at + 2, y), (at + 2, y + 5))
    icon.rect(ramp, b, x - 1, y + 4, x + 7, y + 7).line(ramp, a, (x - 1, y + 4), (x + 6, y + 4)).line(ramp, d, (x, y + 8), (x + 8, y + 8))
    return icon.rect(ramp, c, x + 9, y + 5, x + 11, y + 10).rect(ramp, c, x + 1, y + 9, x + 9, y + 11)


def thick_skin(icon):
    icon.poly("iron", 3, (3, 4), (12, 1), (20, 4), (20, 12), (17, 18), (12, 22), (6, 18), (3, 12))
    icon.poly("iron", 1, (12, 2), (20, 5), (19, 12), (16, 18), (12, 21)).line("iron", 4, (3, 5), (12, 2)).line("iron", 4, (3, 5), (3, 11))
    icon.poly("ember", 0, (12, 18), (7, 13), (7, 9), (9, 7), (12, 9), (14, 7), (17, 9), (17, 13)).poly("ember", 1, (12, 16), (8, 12), (9, 9), (12, 11), (15, 9), (15, 12))
    return icon.dots("ember", 3, (10, 11), (11, 12), (12, 13), (11, 13)).dots("ember", 4, (11, 11)).dots("iron", 4, (5, 6), (18, 6), (7, 17)).dots("scale", 2, (17, 15), (6, 14))


def long_legs(icon):
    boot(icon, 9, 5)
    for y, x0, x1 in ((7, 2, 6), (11, 1, 7), (15, 3, 7), (18, 1, 6)):
        icon.line("frost", 2, (x0, y), (x1, y)).dots("frost", 3, (x1, y))
    return icon


def fur_lining(icon):
    icon.poly("jacket", 4, (4, 14), (19, 14), (22, 22), (1, 22)).poly("jacket", 2, (13, 14), (19, 14), (22, 22), (13, 22)).line("jacket", 1, (3, 19), (20, 19)).line("jacket", 5, (3, 17), (5, 15))
    icon.ball("fur", (4, 3, 3, 2, 1), 11.5, 10, 10, 9)
    icon.ball("dark", (1, 0), 11.5, 8.6, 5.4, 5.4).ball("k", (0, 0), 11.5, 9.6, 3.8, 4.2)
    icon.poly("fur", 3, (6, 13), (9, 14), (11, 21), (8, 19)).poly("fur", 1, (17, 13), (14, 14), (12, 21), (15, 19))
    icon.dots("_", 0, (2, 6), (21, 7), (1, 11), (22, 12), (6, 1), (17, 1), (11, 1), (3, 16), (20, 16))
    return icon.dots("fur", 1, (3, 11), (5, 15), (4, 7), (7, 17)).dots("fur", 4, (8, 3), (14, 3), (5, 9), (3, 9), (8, 15))


def deep_pockets(icon):
    icon.line("bag", 1, (6, 9), (8, 3)).line("bag", 2, (8, 3), (15, 3)).line("bag", 1, (15, 3), (17, 9))
    icon.rect("canvas", 3, 3, 9, 20, 21).rect("canvas", 4, 3, 9, 10, 18).rect("canvas", 1, 17, 10, 20, 21).line("canvas", 1, (3, 21), (20, 21))
    icon.poly("bag", 2, (2, 8), (21, 8), (19, 14), (4, 14)).line("fur", 3, (2, 8), (20, 8)).line("k", 0, (4, 15), (19, 15)).poly("bag", 0, (16, 9), (20, 9), (19, 14), (16, 14))
    icon.rect("gold", 3, 10, 12, 13, 17).rect("k", 0, 11, 14, 12, 15).dots("gold", 4, (10, 12), (11, 12))
    icon.line("canvas", 1, (5, 18), (8, 18)).tube("blade", (3, 1), 5, 7, 5, 4).rect("timber", 3, 16, 5, 18, 7).line("timber", 1, (18, 5), (18, 7))
    return icon


def stoker(icon):
    icon.tube("timber", (3, 1), 13, 11, 19, 3).line("timber", 3, (17, 2), (22, 4), wide=2).line("timber", 1, (18, 4), (21, 5))
    icon.poly("blade", 2, (2, 14), (9, 8), (16, 14), (13, 19), (6, 22), (2, 20)).line("blade", 3, (2, 14), (9, 8)).line("blade", 3, (2, 14), (2, 19)).poly("blade", 0, (16, 14), (13, 19), (6, 22), (8, 19), (13, 15))
    lump(icon, 6, 13, 4)
    lump(icon, 11, 14, 4)
    lump(icon, 8, 10, 4)
    return icon.dots("ember", 3, (8, 13), (4, 15), (10, 17), (13, 15)).dots("ember", 2, (9, 13), (5, 15), (9, 17), (12, 11)).dots("ember", 1, (3, 6), (7, 3)).dots("ember", 3, (5, 4), (11, 4))


def heavy_hands(icon):
    icon.tube("red", (1, 1, 0), 9, 1, 9, 22).line("ember", 1, (9, 1), (9, 21)).rect("blade", 2, 9, 19, 11, 22).line("blade", 3, (9, 19), (9, 22))
    fist(icon, 6, 6)
    return icon.line("frost", 3, (2, 4), (4, 6)).line("frost", 3, (2, 10), (4, 10)).line("frost", 3, (20, 3), (18, 4)).line("frost", 2, (21, 9), (20, 9))


def butcher(icon):
    icon.poly("blade", 2, (3, 3), (17, 3), (17, 12), (4, 12), (2, 9)).line("blade", 3, (3, 3), (17, 3)).line("blade", 3, (3, 11), (16, 11)).rect("blade", 1, 12, 5, 17, 9)
    icon.rect("k", 0, 14, 5, 15, 6).tube("timber", (3, 2, 1), 17, 10, 21, 20).line("timber", 0, (17, 12), (20, 21))
    icon.poly("gore", 3, (2, 9), (5, 8), (9, 10), (13, 9), (12, 12), (3, 12)).line("gore", 2, (4, 12), (4, 17)).line("gore", 3, (8, 12), (8, 15)).dots("gore", 4, (4, 9), (3, 10))
    return icon.ball("gore", (4, 3, 2), 4, 19, 2).ball("gore", (4, 3), 9, 19, 1.4).dots("gore", 3, (13, 14))


def warm_blood(icon):
    icon.poly("gore", 3, (12, 1), (18, 11), (18, 17), (15, 21), (9, 21), (6, 17), (6, 11)).poly("gore", 1, (13, 4), (18, 12), (17, 18), (14, 21), (12, 21), (15, 16))
    icon.line("gore", 4, (11, 4), (7, 12)).line("gore", 4, (7, 12), (7, 16))
    icon.poly("ember", 1, (12, 10), (15, 15), (14, 19), (10, 19), (9, 15)).poly("ember", 2, (12, 13), (14, 16), (13, 18), (11, 18), (10, 16))
    return icon.dots("ember", 4, (12, 16), (12, 17), (11, 17)).dots("ember", 3, (12, 15), (13, 17), (3, 8), (20, 7)).dots("ember", 1, (3, 13), (21, 13))


def quick_fingers(icon):
    cartridge(icon, 13, 7, 8)
    icon.poly("scale", 2, (3, 11), (7, 9), (13, 13), (20, 13), (21, 16), (14, 21), (7, 22), (3, 20)).poly("scale", 1, (13, 16), (21, 16), (14, 21), (7, 22), (9, 19))
    icon.line("scale", 3, (3, 11), (7, 9)).line("scale", 3, (8, 10), (13, 13)).line("scale", 3, (14, 13), (19, 13)).line("scale", 0, (10, 16), (19, 16)).line("scale", 0, (9, 18), (17, 18))
    icon.rect("fur", 3, 2, 12, 4, 21).line("fur", 1, (4, 13), (4, 21))
    for x in (4, 8):
        icon.line("frost", 3, (x, 3), (x + 2, 5)).line("frost", 3, (x + 2, 5), (x, 7))
    return icon


def slip_through(icon):
    for x, tones in ((3, ("rim", 1)), (7, ("rim", 2))):
        icon.ball(tones[0], (tones[1],), x + 4, 5, 2.8).poly(*tones, (x + 1, 9), (x + 6, 8), (x + 7, 14), (x + 4, 17), (x + 1, 22), (x - 1, 21), (x + 1, 15))
    icon.ball("dead", (5, 4, 3), 17, 5, 3).poly("dead", 4, (13, 9), (18, 8), (20, 13), (17, 16), (21, 20), (19, 22), (14, 17), (12, 21), (10, 20), (12, 15))
    icon.poly("dead", 2, (17, 9), (20, 13), (17, 16), (16, 13)).line("dead", 5, (13, 9), (17, 8)).line("dead", 3, (18, 10), (22, 9))
    return icon.line("frost", 2, (1, 12), (4, 12)).line("frost", 1, (1, 18), (5, 18))


def greed(icon):
    icon.poly("red", 1, (3, 14), (3, 7), (7, 2), (16, 2), (20, 7), (20, 14), (15, 14), (15, 8), (13, 6), (10, 6), (8, 8), (8, 14)).poly("red", 0, (16, 3), (20, 7), (20, 14), (17, 14), (17, 7))
    icon.line("ember", 1, (3, 13), (3, 7)).line("ember", 1, (3, 7), (7, 2)).line("ember", 1, (7, 2), (13, 2))
    icon.rect("blade", 2, 3, 14, 8, 17).line("blade", 3, (3, 14), (3, 17)).rect("blade", 2, 15, 14, 20, 17).line("blade", 0, (20, 14), (20, 17)).line("blade", 3, (15, 14), (15, 17))
    icon.dots("gold", 4, (5, 20), (11, 17), (17, 20)).dots("gold", 2, (6, 21), (12, 18), (18, 21)).dots("frost", 3, (11, 13), (11, 11), (12, 12))
    return icon.rect("scale", 2, 10, 20, 13, 21).line("scale", 3, (10, 20), (12, 20))


def heart(icon, ramp, tones, x=0, y=0):
    dark, middle, light = tones
    icon.poly(ramp, middle, (x + 12, y + 20), (x + 3, y + 11), (x + 3, y + 6), (x + 6, y + 3), (x + 9, y + 3), (x + 12, y + 6), (x + 15, y + 3), (x + 18, y + 3), (x + 20, y + 6), (x + 20, y + 11))
    icon.poly(ramp, dark, (x + 12, y + 20), (x + 20, y + 11), (x + 20, y + 6), (x + 17, y + 11), (x + 12, y + 16))
    return icon.line(ramp, light, (x + 4, y + 9), (x + 4, y + 6)).line(ramp, light, (x + 4, y + 6), (x + 7, y + 4))


def cold_nerves(icon):
    icon.poly("dead", 4, (1, 12), (6, 7), (12, 5), (18, 7), (22, 12), (18, 17), (12, 19), (6, 17)).poly("dead", 2, (12, 19), (18, 17), (22, 12), (18, 14), (12, 17), (6, 16))
    icon.ball("frost", (2, 1, 0), 12, 12, 5.4).ball("k", (0, 0), 12, 12, 2.6).dots("frost", 3, (10, 9), (9, 10), (10, 10))
    icon.line("k", 0, (2, 11), (6, 6)).line("k", 0, (6, 6), (12, 4)).line("k", 0, (12, 4), (18, 6)).line("k", 0, (18, 6), (22, 11))
    for a, b in (((12, 1), (12, 3)), ((12, 20), (12, 22))):
        icon.line("ember", 1, a, b)
    return icon.dots("ember", 3, (12, 12)).line("gore", 3, (3, 12), (5, 13)).line("gore", 3, (19, 12), (20, 13))


def scavenger(icon):
    icon.poly("canvas", 3, (7, 8), (15, 8), (20, 14), (20, 20), (16, 22), (6, 22), (2, 19), (3, 13)).poly("canvas", 1, (15, 9), (20, 14), (20, 20), (16, 22), (12, 22), (16, 16))
    icon.line("canvas", 4, (7, 9), (4, 13)).line("canvas", 4, (4, 13), (3, 18)).rect("scale", 1, 7, 7, 15, 8).line("scale", 3, (7, 7), (12, 7))
    icon.tube("timber", (3, 1), 5, 1, 9, 6).tube("blade", (3, 1), 13, 1, 13, 6).ball("scale", (3, 2, 1), 17, 5, 2.6).dots("k", 0, (17, 5))
    icon.rect("wrap", 3, 7, 13, 11, 17).dots("k", 0, (7, 13), (11, 17), (9, 15))
    return icon.line("canvas", 1, (13, 12), (12, 19))


THINGS = {
    draw.__name__: draw
    for draw in (
        coal, wood, scrap, rounds, drum, barrel, hot, spike, padded_coat, boots, tin,
        flare, sharp_bar, stove, better_stove, workbench, stool, table, press, gun_vice, sickbed, forge, watchdog, picture, portrait,
        radio, cactus, clock, lantern, conductors_coat, chair, pears, toy, core, counter, thick_skin, long_legs, fur_lining, deep_pockets,
        stoker, heavy_hands, butcher, warm_blood, quick_fingers, slip_through, greed, cold_nerves, scavenger, lemon_tree, searchlight, pit_lamp,
    )
}  # fmt: skip
