"""The weapons. Guns are drawn from the side, pixel by pixel, and given the thickness of each row, so
that the same drawing can be seen from every direction. The pry bar is a bent rod."""
import numpy as np

from colours import BLACK, INK, RAMP
from body import WEAPON, drawing, tube, unit
from kit import CELL, Seen, grid, noise, on_screen, see, shifted, tones

STEEL, WOOD, RED, BRASS = RAMP["steel"], RAMP["wood"], RAMP["red"], RAMP["brass"]
LETTERS = {
    ".": -1, "k": INK, "K": BLACK, "d": STEEL[0], "m": STEEL[1], "s": STEEL[2], "g": RAMP["dark"][2],
    "b": RAMP["jacket"][1], "w": WOOD[0], "W": WOOD[1], "y": BRASS[0], "Y": BRASS[1],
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
        ............k................kk
        ..........dmmsmmmmsmmmmmsmmmmmk
        .........dmmmmmmmmmmmmmmmmmmmdd
        ........ddmdddkkkkkkkkkkkkkkkdd
        ....WWWwddmmddWWWWWWWWWdddddddk
        ..WWWwwwwddddwWwwWwwwWwb.......
        .WWwwwwwwbkkdbwwwwwwwwb........
        WWwwwwwbb.k.kkbbbbbbbb.........
        Wwwwwbb...kkkk.................
        wwwbb..........................
        bbb............................""", (8, 6), [0.6, 2.8, 3.0, 2.8, 2.6, 2.2, 2.0, 1.8, 1.6, 1.4, 1.2]),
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
}  # fmt: skip


BORES = {"nail_gun": [0], "sawn_off": [-1.5, 1.5], "rifle": [0]}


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
    for sa in steps:
        for sb in steps:
            # The two flat sides, then the upper edge of whatever has nothing above it.
            for sign in (-1, 1):
                clouds.append((columns + sa, rows + sb, sign * half, colour))
            shine = np.array([lighter.get(int(c), int(c)) for c in colour])
            for across in np.linspace(-1, 1, 14):
                clouds.append((columns[top] + sa, rows[top] + 0.0, across * half[top], shine[top]))
            # The front end.
            last = columns == np.array([columns[rows == r].max() for r in rows])
            clouds.append((columns[last] + 1.0, rows[last] + sb, (sa * 2 - 1) * half[last], np.where(np.isin(colour[last], STEEL), STEEL[0], colour[last])))
    along, down, across, colour = (np.concatenate(part) for part in zip(*clouds))
    offset = (along - column - 0.5)[:, None] * way + across[:, None] * side + (row + 0.5 - down)[:, None] * up
    screen = on_screen(direction, np.asarray(grip, float), offset)
    x, y, depth = np.floor(screen[:, 0]).astype(int), np.floor(screen[:, 1]).astype(int), screen[:, 2]
    keep = (x >= 0) & (x < CELL) & (y >= 0) & (y < CELL)
    order = np.argsort(depth[keep], kind="stable")
    at = (y[keep][order], x[keep][order])
    out.mask[at], out.depth[at], picked[at] = True, depth[keep][order], colour[keep][order]
    figure.add(out, picked, WEAPON)
    # The bore, two of them side by side in the shotgun.
    if direction == 0:
        for aside in BORES[name]:
            x, y, _ = on_screen(direction, np.asarray(grip, float), (drawn.shape[1] - column) * way + (row - 1.5) * up + aside * side)
            figure.cells[int(y), int(x)] = BLACK
    muzzle = on_screen(direction, np.asarray(grip, float), (drawn.shape[1] - column) * way + (row - 2) * up)
    return muzzle


def pry_bar(figure, direction, grip, way):
    """The bar of the drifter in the reference: red paint worn down to the steel, a bent claw."""
    way = unit(way)
    aside = unit(np.cross(way, [0, 0, 1.0]) if abs(way[2]) < 0.95 else np.array([0, 1.0, 0]))
    claw = np.cross(aside, way)
    grip = np.asarray(grip, float)
    end = grip + way * 25
    shaft = [grip - way * 8, end]
    hook = [end, end + way * 3.0 + claw * 0.8, end + way * 4.6 + claw * 3.4, end + way * 3.4 + claw * 7.2]
    foot = [grip - way * 7.4, grip - way * 10.5 - claw * 0.6, grip - way * 12.6 - claw * 2.8]
    for points, ramp, thick in ((shaft, RED[[0, 1, 1]], 1.75), (hook, STEEL, 1.7), (foot, STEEL, 1.6)):
        surface, length = tube(points, lambda u, thick=thick: np.full_like(np.asarray(u, float), thick))
        middle = np.asarray(points[0])

        def placed(u, v):
            center, around = surface(u, v)
            return grip, center - grip + around

        seen = see(direction, placed, *grid(-1, length + 1, -np.pi, np.pi, 260, 60), both_sides=True)
        value = 0.55 + 0.9 * (seen.light - 0.62) + 0.12 * noise(seen.u / 3, seen.u * 0, 61)
        colours = tones(ramp, np.clip(value, 0.02, 0.99))
        if ramp is not STEEL:
            # The fingers close in front of the shaft.
            seen.depth[np.abs(seen.u - 8) < 5] -= 9
            worn = seen.mask & (noise(seen.u / 2.2, seen.u * 0, 63) > 0.72)
            colours[worn] = STEEL[0]
            colours[seen.mask & (value > 0.80) & ~worn] = RAMP["skin"][0]
        figure.add(seen, colours, WEAPON)
    return on_screen(direction, grip, way * 28)
