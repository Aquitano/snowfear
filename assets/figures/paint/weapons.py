"""The weapons. Guns are drawn from the side, pixel by pixel, and given the thickness of each row, so
that the same drawing can be seen from every direction. The pry bar is a bent rod."""
import numpy as np

import small
from colours import BLACK, INK, RAMP
from body import WEAPON, drawing, tube, unit
from kit import CELL, Seen, grid, noise, on_screen, see, tones

STEEL, WOOD, RED, BRASS, EMBER = RAMP["steel"], RAMP["wood"], RAMP["red"], RAMP["brass"], RAMP["ember"]
LETTERS = {
    ".": -1, "k": INK, "K": BLACK, "d": STEEL[0], "m": STEEL[1], "s": STEEL[2], "g": RAMP["dark"][2],
    "b": RAMP["jacket"][1], "w": WOOD[0], "W": WOOD[1], "y": BRASS[0], "Y": BRASS[1],
    "e": EMBER[1], "E": EMBER[2], "F": EMBER[3], "G": EMBER[4],
}  # fmt: skip

# The drawing, the column and row the hand closes around, and half the thickness of each row.
GUNS = {
    "nail_gun": ("""
        .....ddddddddd........
        ....dmmsmmmsmmdd......
        ...ddmmmmmmmmmmdd.....
        ...dYYYYYYYYYYYdmmmk..
        ...dYyyyyyyyyyydsssmdd
        ...dyyyyyyyyyyydmmmddd
        ....ddddddddddddddddk.
        ....kddkkkdd..kdmmdd..
        .....kwwk.....dmmdd...
        .....bWwb....dmmdd....
        .....bWwb...dmmdd.....
        ....kbWwb..dmmdd......
        ....bWWwb.kdmdk.......
        ....bWwbkkdmmdd.......
        ....dddddddddk........
        ....kddddddkk.........""", (6, 10), [1.6, 2.6, 3.2, 3.4, 3.4, 3.2, 2.4, 1.8, 1.6, 1.8, 1.8, 1.8, 1.8, 1.8, 2.0, 1.8]),
    "sawn_off": ("""
        ............k.....................k
        ..........dmmmmmmmmmmmmmmmmmmmmmmmm
        .........dmmmmmmmmmsmmmmmmmsmmmmmmm
        ........ddmdddddddddddddddddddddddm
        ....WWWwddmmdkddddddddddddddddddddd
        ..WWWwwwwddddWWWWWWWWWWWb..........
        .WWwwwwwwbkkdwwWwwwwWwwwb..........
        WWwwwwwbb.k.kbwwwwwwwwbb...........
        Wwwwwbb...kkkkbbbbbbbb.............
        wwwbb..............................
        bbb................................""", (8, 6), [0.6, 3.6, 4.0, 4.0, 3.4, 2.8, 2.4, 2.0, 1.6, 1.4, 1.2]),
    "rifle": ("""
        .................k................................k..
        ...............dmmsmdd...........................kk..
        ..............ddmmmmmdWWWWWWWWWWWWWWdmmmmsmmmmmsmmmmk
        ....WWWWw....wdmmmmmmdwWWwwwWWWwwwWwddmmmmmmmmmmmmmdd
        ...WWwwwWWWWwwwddddddwwwwwwwwwwwwwwwbkkkkkkkkkkkkkkk.
        ..WWwwwwwwwwwwwwbbwwwwwwwwwwbbbbbbbb.................
        ..Wwwwwwwwwwwwwbkkkdbbbbbbbb.........................
        ..Wwwwwwwwbbbbbkk.kk.................................
        ..wwwwwbbb.....kkkk..................................
        ..bwwbb..............................................
        ..bbb................................................""", (14, 6), [0.6, 1.6, 2.2, 2.4, 2.4, 2.2, 2.0, 1.8, 1.7, 1.6, 1.4]),
    # Each barrel is three light rows and a dark one, so that at half the size it is one of each.
    "organ_gun": ("""
        ....dEFEFEFd....ssssskksssssssssssskksssssss
        ..dmmmmmmmmmmd..mmmmmkkmmmmmmmmmmmmkkmmmmmmm
        .dmmssssssssmmd.mmmmmkkmmmmmmmmmmmmkkmmmmmmm
        .dmkkkkkkkkkkmd.kkkkkkkkkkkkkkkkkkkkkkkkkkkk
        .dmkeEEFFEEekmd.ssssskksssssssssssskksssssss
        .dmkEFFGGFFEkmd.mmmmmkkmmmmmmmmmmmmkkmmmmmmm
        .dmkEFFGGFFEkmd.mmmmmkkmmmmmmmmmmmmkkmmmmmmm
        .dmkeEEFFEEekmd.kkkkkkkkkkkkkkkkkkkkkkkkkkkk
        .dmkkkkkkkkkkmd.ssssskksssssssssssskksssssss
        .ddmmmmmmmmmmdd.mmmmmkkmmmmmmmmmmmmkkmmmmmmm
        ..dddddddddddd..mmmmmkkmmmmmmmmmmmmkkmmmmmmm
        ..kkkkkkkkkkkk..kkkkkkkkkkkkkkkkkkkkkkkkkkkk
        ....WWWkk..kYYYYYYYk........................
        ....WWwkkkkkYyyyyyyk........................
        ...WWwwk...kYyyyyyyk........................
        ...WWwk....kyyyyyyyk........................
        ..WWwwk....kkkkkkkkk........................
        ..WWwk......................................
        ..kkkk......................................""", (6, 14), [3.4, 4.4, 4.8, 4.8, 4.8, 4.8, 4.8, 4.8, 4.8, 4.8, 4.4, 3.8, 2.0, 2.0, 2.0, 2.0, 2.0, 1.8, 1.6]),
}  # fmt: skip


# The bores in the front end: how far aside, in which rows, how wide. Two barrels have a groove between.
BORES = {
    "nail_gun": ([0], [4], 1.1), "sawn_off": ([-2.0, 2.0], [2.6], 1.35), "rifle": ([0], [3], 1.0),
    "organ_gun": ([-2.4, 2.4], [1, 5, 9], 1.5),
}  # fmt: skip
# The row in which a shot leaves.
MUZZLES = {"nail_gun": 2, "sawn_off": 2, "rifle": 2, "organ_gun": 5}


def on_the_grid(direction, name, grip):
    """Where the hand is on the screen. A gun with pixels set by hand lies on the pixels of the world, so
    that they fit it in every hand."""
    at = on_screen(direction, np.asarray(grip, float))[:2]
    return np.round(at / 2) * 2 if name in small.LETTERS else at


def gun(figure, direction, name, grip, way):
    """Lays the gun into the hand at `grip`, pointing along `way`. Returns its muzzle."""
    text, (column, row), thick = GUNS[name]
    drawn = drawing(text, LETTERS)
    way = unit(way)
    side = unit(np.cross([0, 0, 1.0], way))
    up = np.cross(way, side)
    fine = 4
    rows, columns = np.nonzero(drawn >= 0)
    colour = drawn[rows, columns]
    out = Seen(np.zeros((CELL, CELL), bool), *(np.zeros((CELL, CELL)) for _ in range(2)), np.zeros((CELL, CELL, 3)), np.full((CELL, CELL), -1e9))
    picked = np.full((CELL, CELL), -1)
    steps = (np.arange(fine) + 0.5) / fine
    half = np.array(thick)[rows]
    lighter = {int(STEEL[0]): int(STEEL[1]), int(WOOD[0]): int(WOOD[1]), int(BRASS[0]): int(BRASS[1])}
    lighter[int(RAMP["jacket"][1])] = int(WOOD[0])
    top = (rows == 0) | (drawn[np.maximum(rows - 1, 0), columns] < 0)
    clouds = []
    asides, bores, wide = BORES[name]
    for sa in steps:
        for sb in steps:
            # The two flat sides, then the upper edge of whatever has nothing above it.
            for sign in (-1, 1):
                clouds.append((columns + sa, rows + sb, sign * half, colour))
            shine = np.array([lighter.get(int(c), int(c)) for c in colour])
            for across in np.linspace(-1, 1, 14):
                tone = shine[top]
                if len(asides) > 1:
                    barrel = (rows[top] <= 2) & (columns[top] > column + 4)
                    tone = np.where(barrel & (abs(across) < 0.16), INK, np.where(barrel, np.where((abs(across) > 0.4) & (abs(across) < 0.62), STEEL[1], STEEL[0]), tone))
                clouds.append((columns[top] + sa, rows[top] + 0.0, across * half[top], tone))
            # The front end.
            last = columns == np.array([columns[rows == r].max() for r in rows])
            for sc in np.linspace(-1, 1, 9):
                aside, height = sc * half[last], rows[last] + sb
                hole = np.any([np.hypot(aside - a, height - bore - 0.5) < wide for a in asides for bore in bores], axis=0)
                front = np.where(np.isin(colour[last], STEEL), STEEL[1], colour[last])
                clouds.append((columns[last] + 1.0, height, aside, np.where(hole & (columns[last] > column + 8), BLACK, front)))
    along, down, across, colour = (np.concatenate(part) for part in zip(*clouds))
    offset = (along - column - 0.5)[:, None] * way + across[:, None] * side + (row + 0.5 - down)[:, None] * up
    screen = on_screen(direction, np.asarray(grip, float), offset)
    aside = on_the_grid(direction, name, grip) - on_screen(direction, np.asarray(grip, float))[:2]
    screen[:, :2] += aside
    x, y, depth = np.floor(screen[:, 0]).astype(int), np.floor(screen[:, 1]).astype(int), screen[:, 2]
    keep = (x >= 0) & (x < CELL) & (y >= 0) & (y < CELL)
    order = np.argsort(depth[keep], kind="stable")
    at = (y[keep][order], x[keep][order])
    out.mask[at], out.depth[at], picked[at] = True, depth[keep][order], colour[keep][order]
    figure.add(out, picked, WEAPON)
    muzzle = on_screen(direction, np.asarray(grip, float), (drawn.shape[1] - column) * way + (row - MUZZLES[name]) * up)
    muzzle[:2] += aside
    return muzzle


def pry_bar(figure, direction, grip, way):
    """The bar of the drifter in the reference: red paint worn down to the steel, a bent claw."""
    way = unit(way)
    aside = unit(np.cross(way, [0, 0, 1.0]) if abs(way[2]) < 0.95 else np.array([0, 1.0, 0]))
    claw = np.cross(aside, way)
    grip = np.asarray(grip, float)
    end = grip + way * 25
    shaft = [grip - way * 6, end]
    hook = [end, end + way * 3.0 + claw * 0.8, end + way * 4.6 + claw * 3.4, end + way * 3.4 + claw * 7.2]
    foot = [grip - way * 5.6, grip - way * 7.6 - claw * 0.5, grip - way * 9.0 - claw * 2.0]
    for points, ramp, thick in ((shaft, RED[[0, 1, 1]], 1.75), (hook, STEEL, 1.7), (foot, STEEL, 1.6)):
        surface, length = tube(points, lambda u, thick=thick: np.full_like(np.asarray(u, float), thick))

        def placed(u, v):
            center, around = surface(u, v)
            return grip, center - grip + around

        seen = see(direction, placed, *grid(-1, length + 1, -np.pi, np.pi, 260, 60), both_sides=True)
        value = 0.55 + 0.9 * (seen.light - 0.62) + 0.12 * noise(seen.u / 3, seen.u * 0, 61)
        colours = tones(ramp, np.clip(value, 0.02, 0.99))
        if ramp is not STEEL:
            # The fingers close in front of the shaft.
            seen.depth[np.abs(seen.u - 6) < 5] -= 9
            worn = seen.mask & (noise(seen.u / 2.2, seen.u * 0, 63) > 0.72)
            colours[worn] = STEEL[0]
            colours[seen.mask & (value > 0.80) & ~worn] = RAMP["skin"][0]
        figure.add(seen, colours, WEAPON)
    return on_screen(direction, grip, way * 28)
