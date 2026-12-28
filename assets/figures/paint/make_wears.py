# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "pillow"]
# ///
"""Paints what people have earned over each of them, with the painter of the people themselves.

`uv run assets/figures/paint/make_wears.py [person or wear ...]` paints all of it, or only what is named, and
writes assets/figures/wears: a sheet for each wear and person, and wears.json. The cells are as large as
those of the people and are put on the same spot. What lies over a body comes in the rows of all five
directions, cut where something of the body is in front. What hangs behind it, before the legs are drawn,
comes in three more, for the directions in which one sees the front or the side.
"""
import json
import os
import sys
from concurrent.futures import ProcessPoolExecutor
from functools import lru_cache, partial
from itertools import product
from pathlib import Path

# Each worker counts for one.
os.environ.setdefault("OPENBLAS_NUM_THREADS", "1")
import numpy as np  # noqa: E402

import figures
import small
import wears
from colours import save
from figures import STANCES, STEPS, SWINGS_ALONG
from kit import CELL as PAINTED
from kit import DIRECTIONS, Figure
from people import PEOPLE
from wears import CAPES, HATS, STANDS, Move

HERE = Path(__file__).parent
OUT = HERE.parent / "wears"
CELL = PAINTED // 2
# With what is empty no more than sixteen, so that a pixel takes half a byte.
MOST_COLOURS = 15
# Seen from these one looks at the front of a cape through the legs.
BEFORE = 3
# How somebody holds a gun while the legs walk or dash under him.
HOLDS = ["pistol", "long_gun"]


def walks(step):
    """The hem stays behind, and swings to the side of the foot that is behind."""
    turn = 2 * np.pi * step / STEPS
    return Move(trail=5.0 + 1.2 * np.cos(2 * turn), lift=1.6, sway=3.4 * np.sin(turn), phase=turn)


DASHES = Move(trail=19.0, lift=15.0, phase=1.0)
# Each frame: its name, how the upper body is held in it, and how the cloth moves.
FRAMES = [
    *((stance, stance, STANDS) for stance in STANCES),
    *((stance, stance, walks(step)) for step, stance in enumerate(SWINGS_ALONG)),
    # Every second step is enough for the hem while the arms stay as they are.
    *((f"{stance}_walk_{step + 1}", stance, walks(step)) for stance in HOLDS for step in range(0, STEPS, 2)),
    *((f"{stance}_dash", stance, DASHES) for stance in ("idle", *HOLDS)),
]
# Nothing on the head hangs, so it only follows the head.
FOR_THE_HEAD = [frame for frame in FRAMES if frame[0] == frame[1]]
DEAD = "dead"


def frames_of(key):
    return FRAMES if key in CAPES else FOR_THE_HEAD


@lru_cache(maxsize=4)
def without(person, d, stance):
    return figures.upper(person, d, stance)[0]


def over(person, d, stance, wear):
    """What is different on him once he wears it."""
    bare, worn = without(person, d, stance), figures.upper(person, d, stance, wear=wear)[0]
    return np.where(worn != bare, worn, -1)


def behind(person, d, stance, wear):
    """All of it by itself, for the layer under the legs and the body."""
    figure = Figure()
    wear(figures.held_up(figure, d, person, "idle" if stance == "breathing" else stance)[0])
    cells = small.outline(figures.brought_down(figure)[0], figures.SKY)
    return figures.breathes_in(cells) if stance == "breathing" else cells


def cells_of(person, d, keys):
    """The cells of one direction by wear, layer and frame. Each body is only painted once."""
    found = {}
    for name, stance, move in FRAMES:
        for key in keys:
            if (name, stance, move) not in frames_of(key):
                continue
            wear, is_cape = partial(CAPES.get(key) or HATS[key], person=person, move=move), key in CAPES
            cells = over(person, d, stance, wear)
            if is_cape and d < BEFORE:
                # Beside the body and under it the legs are in front, and right behind it nobody sees anything.
                body = without(person, d, stance) >= 0
                cells = np.where(body, cells, -1)
                found[key, "behind", name] = np.where(body, -1, behind(person, d, stance, wear))
            found[key, "over", name] = cells
    for key in keys if d == 0 else ():
        found[key, "behind" if key in CAPES else "over", DEAD] = fallen(person, CAPES.get(key) or HATS[key], key in CAPES)
    return found


def fallen(person, paint, is_cape):
    """A cape lies under him, and what is on the head stays there."""
    view = figures.FALLEN
    if is_cape:
        figure = Figure()
        paint(figures.held_up(figure, view, person, "idle", figures.LIMP, False)[0], person, Move(lies=True))
        return small.outline(figures.brought_down(figure)[0])
    bare = figures.fallen(person)
    worn = figures.fallen(person, lambda w: paint(w, person, STANDS))
    return np.where(worn != bare, worn, -1)


def rows_of(task):
    """One direction of one person in everything that is asked for."""
    person, d, keys = task
    found = cells_of(person, d, keys)
    for (key, _, frame), cell in found.items():
        edge = np.concatenate([cell[0], cell[-1], cell[:, 0], cell[:, -1]])
        assert (edge < 0).all(), f"{key} on {person.name}, {DIRECTIONS[d]} {frame}, reaches out of its cell"
    return person.name, d, found


def sheet(key, by_direction):
    names = [name for name, *_ in frames_of(key)] + [DEAD]
    rows = len(DIRECTIONS) + (BEFORE if key in CAPES else 0)
    cells = np.full((CELL * rows, CELL * len(names)), -1)
    for d, found in by_direction.items():
        for (layer, name), cell in found.items():
            row, column = d + (len(DIRECTIONS) if layer == "behind" else 0), names.index(name)
            cells[row * CELL : (row + 1) * CELL, column * CELL : (column + 1) * CELL] = cell
    return small.fewer_colours(cells, MOST_COLOURS)


def spread_out(key):
    """The cloth of a cape in the pixels of the world, its outside and beside that its inside, and how it hangs."""
    sides = []
    for inside in (False, True):
        table = wears.Table(inside)
        CAPES[key](table, PEOPLE[0], STANDS)
        cells = small.halve(table.cells, np.zeros((PAINTED, PAINTED)), np.where(table.cells >= 0, 0, -1))[0]
        sides.append(small.calm(cells)[: round((66 - table.shape.hem) / 2), : table.WIDE // 2])
    save(small.fewer_colours(np.concatenate(sides, 1), MOST_COLOURS), OUT / key / "cloth.png")
    return {"picture": f"{key}/cloth.png", "round": table.shape.open[0], "flares": table.shape.flare / 2}


def description(cloths):
    return {
        "about": "What people wear over their clothes, one sheet for each wear and person, laid over the cells of figures.json and moved with the upper "
                 "body. The rows are its directions, and for capes from the row 'behind' on three more for what hangs behind the legs. A frame is called like the pose, and "
                 "like the pose and what the legs do where the cloth swings along.",
        "behind": len(DIRECTIONS),
        "frames": {"capes": [name for name, *_ in FRAMES] + [DEAD], "hats": [name for name, *_ in FOR_THE_HEAD] + [DEAD]},
        "cloths": cloths,
        "sheets": {key: {person.name: f"{key}/{person.name}.png" for person in PEOPLE} for key in (*CAPES, *HATS)},
    }


def main():
    asked = set(sys.argv[1:])
    people = [person for person in PEOPLE if person.name in asked] or PEOPLE
    keys = [key for key in (*CAPES, *HATS) if key in asked] or [*CAPES, *HATS]
    tasks = [(person, d, keys) for person, d in product(people, range(len(DIRECTIONS)))]
    for key in (*CAPES, *HATS):
        (OUT / key).mkdir(parents=True, exist_ok=True)
    with ProcessPoolExecutor() as pool:
        done = {}
        for name, d, found in pool.map(rows_of, tasks):
            for (key, layer, frame), cell in found.items():
                done.setdefault(key, {}).setdefault(d, {})[layer, frame] = cell
            if d == len(DIRECTIONS) - 1:
                for key, by_direction in done.items():
                    save(sheet(key, by_direction), OUT / key / f"{name}.png")
                print(name, len(done), flush=True)
                done = {}
    cloths = {key: spread_out(key) for key in CAPES}
    (OUT / "wears.json").write_text(json.dumps(description(cloths), indent=1) + "\n")


if __name__ == "__main__":
    main()
