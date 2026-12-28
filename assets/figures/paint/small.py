"""Brings what has been painted down to the pixels of the world, where one stands for four.

Everything is painted twice as fine as it is shown, in layers that still know which piece of the body
and which stuff each pixel is. Here every four of them become one: the piece that fills most of it, the
stuff most of that is, and one of the few tones the stuff has at this size. Only then come the lines
between the pieces, the one around everything and the light of the sky, so none of them is ever cut in
half. What makes a person who he is, the face above all, is then set by hand from the files in
`by_hand`, and goes along with the head or the chest in every pose.
"""
from functools import lru_cache
from pathlib import Path

import numpy as np

from colours import BLACK, INK, PALETTE, RAMP, nearest
from kit import SIDES, shifted

HERE = Path(__file__).parent
ALL_AROUND = [(dx, dy) for dx in (-1, 0, 1) for dy in (-1, 0, 1) if (dx, dy) != (0, 0)]
# The tones of each stuff that are told apart at this size. All others become the nearest of them.
TONES = {
    "dark": (0, 2, 4), "jacket": (1, 3, 5), "fur": (0, 2, 4), "scarf": (1, 3), "band": (1, 3), "bag": (0, 2),
    "olive": (1, 3, 5), "plaid": (1, 3, 5), "grey": (1, 3, 5), "apron": (1, 3), "navy": (1, 3, 4), "wine": (1, 3, 4),
    "helmet": (1, 2, 4), "shirt": (1, 3, 4), "teal": (1, 3, 4), "canvas": (1, 3, 4), "rags": (1, 3, 4), "rust": (1, 3),
    "wrap": (1, 3, 4), "rim": (0, 2, 3), "piping": (0, 1), "bald": (1, 3, 4),
    "dead": (0, 1, 3, 5), "gore": (1, 2, 4), "frost": (0, 1, 3), "iron": (1, 2, 4), "scale": (0, 1, 2), "burnt": (0, 1, 2, 3),
    "oilskin": (1, 2, 4), "diving": (1, 2, 4), "brazen": (0, 2, 3, 4), "slate": (1, 2, 4), "linen": (1, 3, 4), "burgundy": (1, 2, 4),
    "cinder": (0, 2, 4), "amber": (1, 2, 3, 4), "midnight": (0, 2, 3), "kelp": (0, 2, 3, 4), "night": (0, 2, 3), "hazard": (1, 2, 3),
}  # fmt: skip
NAMES = list(RAMP)
STUFF = np.full(len(PALETTE), -1)
LEVEL = np.zeros(len(PALETTE))
FEW = np.arange(len(PALETTE))
for _number, (_name, _ramp) in enumerate(RAMP.items()):
    for _level, _colour in enumerate(_ramp):
        if STUFF[_colour] < 0:
            STUFF[_colour], LEVEL[_colour] = _number, _level
        FEW[_colour] = _ramp[min(TONES.get(_name, range(len(_ramp))), key=lambda kept: (abs(kept - _level), kept))]
FEW[RAMP["rim"][-1]] = RAMP["rim"][3]


def fewer_tones(cells):
    return np.where(cells >= 0, FEW[np.maximum(cells, 0)], -1)


def _around(array, empty):
    """For each block of four pixels the sixteen in and around it."""
    wide = np.pad(array, 1, constant_values=empty)
    high, long = array.shape
    return np.stack([wide[y : y + high : 2, x : x + long : 2] for y in range(4) for x in range(4)], -1)


def fewer_colours(cells, most):
    """Gives up the rarest colours for those that look most like them, until few enough are left."""
    found, times = np.unique(cells[cells >= 0], return_counts=True)
    while len(found) > most:
        rarest = found[times.argmin()]
        others = found[found != rarest]
        cells = np.where(cells == rarest, nearest(PALETTE[rarest], others), cells)
        found, times = np.unique(cells[cells >= 0], return_counts=True)
    return cells


INNER = np.isin(np.arange(16), (5, 6, 9, 10))


def _heaviest(names, weight, others):
    """For each row the name whose weights add up to the most. If two are alike, `others` decides, and then
    the smaller name."""
    best, most, tie = np.full(len(names), -1), np.full(len(names), -np.inf), np.full(len(names), -np.inf)
    for one in np.unique(names[weight > 0]):
        mine = names == one
        total, near = (weight * mine).sum(1), np.where(mine, others, -np.inf).max(1)
        # Added up one by one, as the sheets have always been: the last digit can decide.
        for row in np.nonzero(np.abs(total - most) < 1e-9)[0]:
            total[row], most[row] = (weight[row][names[row] == name].sum() for name in (one, best[row]))
        wins = (mine & (weight > 0)).any(1) & ((total > most) | (total == most) & (near > tie))
        best, most, tie = np.where(wins, one, best), np.where(wins, total, most), np.where(wins, near, tie)
    return best


def halve(cells, depth, part):
    """The three layers of a figure at half the size, without the pixels that stick out alone."""
    colours, pieces, depths = _around(cells, -1), _around(part, -1), _around(depth, -1e9)
    shape = colours.shape[:2]
    out, near, which = np.full(shape, -1), np.full(shape, -1e9), np.full(shape, -1)
    at = np.nonzero((colours[..., INNER] >= 0).sum(-1) >= 2)
    colour, piece, far = colours[at], pieces[at], depths[at]
    solid = colour >= 0
    # A fire is seen from farther away than what it burns in.
    fire = np.isin(colour, RAMP["ember"])
    weight = solid * np.where(INNER, 1.0, 0.12) * np.where(fire, 2.6, 1.0)
    # Only what lies in the middle can win, but then all of it counts.
    middle = np.where((piece[:, :, None] == np.where(solid & INNER, piece, -9)[:, None, :]).any(2), piece, -9)
    best = _heaviest(middle, np.where(middle == -9, 0, weight), far)
    own = solid & (piece == best[:, None])
    line = own & np.isin(colour, (BLACK, INK))
    which[at], near[at] = best, np.where(own & INNER, far, 0).sum(1) / (own & INNER).sum(1)
    is_line = ((line & INNER).sum(1) >= 2) & ((own & fire & INNER).sum(1) < 2) | ~(own & ~line).any(1)
    lines = np.where((line & (colour == INK)).sum(1) * 2 >= line.sum(1), INK, BLACK)
    own &= ~line
    stuff = np.where(own, STUFF[colour], -1)
    most = _heaviest(stuff, weight * own, np.zeros_like(weight))
    share = own * (stuff == most[:, None]) * np.where(INNER, 1.0, 0.35)
    level = np.floor((LEVEL[colour] * share).sum(1) / np.maximum(share.sum(1), 1e-9) + 0.5).astype(int)
    out[at] = [line if is_it else RAMP[NAMES[one]][min(max(tone, 0), len(RAMP[NAMES[one]]) - 1)]
               for is_it, line, one, tone in zip(is_line, lines, most, level)]
    lonely = sum(shifted(out >= 0, dx, dy, False).astype(int) for dx, dy in SIDES) < 2
    return np.where(lonely, -1, out), np.where(lonely, -1e9, near), np.where(lonely, -1, which)


def calm(cells, times=2):
    """Gives lone pixels the tone that most of the same stuff beside them has."""
    for _ in range(times):
        near = np.stack([shifted(cells, dx, dy, -1) for dx, dy in ALL_AROUND])
        beside = np.stack([shifted(cells, dx, dy, -1) for dx, dy in SIDES])
        same = (near == cells).sum(0)
        lone = (cells >= 0) & (beside >= 0).all(0) & ((same == 0) | (same == 1) & ~(beside == cells).any(0))
        out = cells.copy()
        for at in zip(*np.nonzero(lone)):
            others = list(beside[(slice(None), *at)])
            alike = [one for one in others if STUFF[one] == STUFF[cells[at]]] or others
            bright = int(PALETTE[cells[at]].sum())
            out[at] = max(sorted(set(alike)), key=lambda one: (alike.count(one), -abs(int(PALETTE[one].sum()) - bright)))
        cells = out
    return cells


def edged(cells):
    """The outermost pixels are the line, but for the light of the sky."""
    inside = np.all([shifted(cells >= 0, dx, dy, False) for dx, dy in SIDES], axis=0)
    return np.where((cells >= 0) & ~inside & ~np.isin(cells, RAMP["rim"]), BLACK, cells)


def part_lines(cells, depth, part, done=False, over=(), step=3.0):
    """A dark line on the farther piece wherever another one lies in front of it. What is `done` by hand
    has its own lines, and gets others only from the pieces in `over`."""
    line = np.zeros_like(cells, bool)
    for dx, dy in SIDES:
        other, near = shifted(part, dx, dy, -1), shifted(depth, dx, dy, -1e9)
        line |= (part >= 0) & (other >= 0) & (other != part) & (near > depth + step) & (~np.asarray(done) | np.isin(other, over))
    return np.where(line & ~np.isin(cells, RAMP["ember"]), BLACK, cells)


def outline(cells, sky=None):
    """One dark pixel around everything. Above the row `sky` the cold light lies on what faces the upper left."""
    solid = cells >= 0
    ring = np.zeros_like(solid)
    for dx, dy in SIDES:
        ring |= shifted(solid, dx, dy, False) & ~solid
    out = np.where(ring, BLACK, cells)
    if sky is None:
        return out
    clear = ~shifted(solid, -1, -1, False) & ~shifted(solid, -2, -2, False) & ~shifted(solid, -1, 0, False) & ~shifted(solid, 0, -1, False)
    cold = ring & clear & (np.arange(cells.shape[0])[:, None] < sky)
    cold &= shifted(solid, 1, 1, False) | shifted(solid, 0, 1, False) & shifted(solid, 1, 0, False)
    # A step of the edge that is long and flat gets its light at the upper left end only.
    out[cold] = RAMP["rim"][0]
    lit = solid & shifted(cold, -1, 0, False) & shifted(cold, 0, -1, False) | solid & shifted(cold, -1, -1, False) & ~np.isin(cells, (BLACK, INK))
    plain = np.isin(cells, np.r_[RAMP["dark"], RAMP["navy"], RAMP["grey"], RAMP["rags"], RAMP["teal"], RAMP["shirt"]])
    out[lit & plain] = RAMP["rim"][2]
    return out


# ---- what is set by hand ------------------------------------------------------------------------------

# The letters of the files: these for everybody, and in the order of what he wears the ones below.
COMMON = {"line": "kK", "dark": "01234", "band": "5678", "shine": "9", "rim": "rstuv"}
CLOTH, SECOND, THIRD, FACE, BROWN, METAL, GLASS = "ABCDEF", "LMNOPQ", "abcdef", "STUVW", "ghij", "xyz", "mnpqo"
LETTERS = {
    "lineman": {"jacket": CLOTH, "fur": SECOND, "scarf": THIRD, "skin": FACE, "bag": BROWN},
    "officer": {"piping": THIRD, "bald": "QRSTU", "gilt": METAL},
    "trapper": {"plaid": CLOTH, "olive": SECOND, "skin": FACE},
    "welder": {"grey": CLOTH, "apron": SECOND, "skin": FACE},
    "student": {"navy": CLOTH, "wine": SECOND, "pale": FACE, "gilt": METAL},
    "hunter": {"olive": CLOTH, "fur": SECOND, "pink": FACE, "apron": BROWN},
    "miner": {"shirt": CLOTH, "helmet": SECOND, "skin": FACE, "lens": GLASS},
    "hiker": {"teal": CLOTH, "canvas": SECOND, "bald": "QRSTU"},
    "drifter": {"rags": CLOTH, "rust": SECOND, "wrap": THIRD, "skin": FACE, "steel": GLASS, "red": "XY"},
    "fisher": {"oilskin": CLOTH, "ginger": SECOND, "pink": FACE},
    "diver": {"diving": CLOTH, "brazen": SECOND},
    "nurse": {"slate": CLOTH, "linen": SECOND, "pale": FACE, "signal": BROWN},
    "conductor": {"burgundy": CLOTH, "linen": SECOND, "skin": FACE, "gilt": METAL},
    "face": {"dead": CLOTH, "gore": SECOND, "frost": GLASS},
    "passenger": {"skin": FACE, "wrap": THIRD},
    "organ_gun": {"steel": CLOTH, "ember": GLASS, "wood": BROWN},
}
BRASS = {"x": RAMP["brass"][0], "y": RAMP["brass"][1], "z": RAMP["helmet"][-1]}


def letters_of(name):
    found = dict(BRASS)
    for ramp, letters in {**COMMON, **LETTERS[name]}.items():
        found |= {letter: RAMP[ramp][min(place, len(RAMP[ramp]) - 1)] for place, letter in enumerate(letters)}
    return found


@lru_cache(maxsize=None)
def by_hand(name):
    """The pixels of one person that are set by hand, by direction and by what they go along with: the
    `still` picture, his `head` or his `chest`. Creatures have names of frames, or `every`, for the direction. A line gives row, column and colours; a
    dot leaves a pixel as it is and `_` makes it empty."""
    path, found, now = HERE / "by_hand" / f"{name}.txt", {}, None
    if not path.exists():
        return found
    letters = letters_of(name)
    for line in path.read_text().splitlines():
        if not line or line.startswith("#"):
            continue
        if line[0].isalpha():
            now = found.setdefault(tuple(line.split()), {})
            continue
        row, column, text = line.split(" ", 2)
        for place, letter in enumerate(text.replace(" ", "")):
            if letter != ".":
                now[int(row), int(column) + place] = -1 if letter == "_" else int(letters[letter])
    return found


def set_by_hand(cells, name, direction, along, move=(0, 0), where=None, done=None):
    """Sets them where they may be, moved as he moves, and notes in `done` which they were."""
    out = cells.copy()
    for (y, x), colour in by_hand(name).get((direction, along), {}).items():
        at = y + move[1], x + move[0]
        if where is None or where[at]:
            out[at] = colour
            if done is not None:
                done[at] = True
    return out
