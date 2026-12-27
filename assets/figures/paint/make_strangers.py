# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "pillow"]
# ///
"""Paints everything that comes at the player.

`uv run assets/figures/paint/make_strangers.py [name ...]` paints the creatures of creatures.py, all or
those that are named, and writes assets/figures/strangers: a sheet for each with one row for each
direction, and strangers.json. One pixel of a sheet is one of the world.
"""
import json
import re
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
from PIL import Image

import kit

# A blow over the head needs more room than people do. Everything that asks the kit does so later.
kit.CELL, kit.FEET = 224, (112, 176)

import small  # noqa: E402
from colours import save, write  # noqa: E402
from creatures import CREATURES, GUISES  # noqa: E402

HERE = Path(__file__).parent
PEOPLE = HERE.parent
OUT = PEOPLE / "strangers"
MOST_COLOURS = 28


def painted(creature, row):
    """The cells of one row by name, those of somebody who lies there only in the first."""
    kit.CELL, kit.FEET = creature.canvas
    cells = {}
    for name, frames in creature.frames().items():
        for index, pose in enumerate(frames.poses):
            if getattr(pose, "lies", False) and row > 0:
                continue
            cell = creature.cells(creature.directions[row], pose)
            for frame in ("every", f"{name}_{index}"):
                cell = small.set_by_hand(cell, creature.name, frame, "still")
            cells[name, index, row] = cell
    return cells


def room(cells):
    """The smallest cell that holds every frame, with the feet in the middle of its width."""
    CELL, FEET = kit.CELL // 2, [v // 2 for v in kit.FEET]
    solid = np.any([cell >= 0 for cell in cells.values()], axis=0)
    rows, columns = np.nonzero(solid.any(1))[0], np.nonzero(solid.any(0))[0]
    assert rows[0] > 0 and rows[-1] < CELL - 1 and columns[0] > 0 and columns[-1] < CELL - 1, "reaches out of the cell"
    x, y = FEET
    half = int(max(x - columns[0], columns[-1] - x)) + 2
    top, bottom = int(rows[0]) - 1, int(rows[-1]) + 2
    return (x - half, top, x + half, bottom), [half, y - top]


def paint(creature, cells):
    kit.CELL, kit.FEET = creature.canvas
    (left, top, right, bottom), feet = room(cells)
    wide, high = right - left, bottom - top
    count = sum(len(frames.poses) for frames in creature.frames().values())
    sheet = np.full((high * len(creature.directions), wide * count), -1)
    notes, column = {}, 0
    for name, frames in creature.frames().items():
        notes[name] = {"first": column, "count": len(frames.poses)}
        if frames.seconds:
            notes[name]["seconds"] = frames.seconds
        if frames.loops:
            notes[name]["loops"] = True
        for index in range(len(frames.poses)):
            for row in range(len(creature.directions)):
                sheet[row * high : (row + 1) * high, column * wide : (column + 1) * wide] = cells.get((name, index, row), cells[name, index, 0])[top:bottom, left:right]
            column += 1
    sheet = small.fewer_colours(sheet, MOST_COLOURS)
    colours = len(np.unique(sheet)) - 1
    save(sheet, OUT / f"{creature.name}.png")
    entry = {"about": creature.about, "sheet": f"{creature.name}.png", "cell": [wide, high], "feet": feet,
             "directions": [kit.DIRECTIONS[d] for d in creature.directions], "tiles_per_walk": creature.tiles, "frames": notes}
    if hasattr(creature, "muzzles"):
        entry["muzzle"] = {kit.DIRECTIONS[d]: [int(x / 2 - left), int(y / 2 - top)] for d, (x, y) in creature.muzzles().items()}
    print(f"{creature.name}: {colours} colours, cell {wide} x {high}, {column} frames", flush=True)
    return entry


def disguise(guise):
    """The sheets of all people, each turned into what only looks like them."""
    notes = json.loads((PEOPLE / "figures.json").read_text())
    (OUT / guise.name).mkdir(exist_ok=True)
    sheets = {}
    for person, file in notes["people"].items():
        sheet = np.array(Image.open(PEOPLE / file).convert("RGBA"))
        write(guise.turn(sheet, notes["cell"][0], len(notes["legs"]), notes["dead"]["column"]), OUT / guise.name / file)
        sheets[person] = f"{guise.name}/{file}"
    print(f"{guise.name}: {len(sheets)} people", flush=True)
    return {"about": guise.about, "layout": "as the people in figures.json, whose weapons fit", "sheets": sheets}


def main():
    everything = [*CREATURES, *GUISES]
    wanted = sys.argv[1:] or [it.name for it in everything]
    OUT.mkdir(exist_ok=True)
    file = OUT / "strangers.json"
    known = json.loads(file.read_text()) if file.exists() else {}
    creatures, guises = known.get("creatures", {}), known.get("guises", {})
    painting = [creature for creature in CREATURES if creature.name in wanted]
    rows = [(creature, row) for creature in painting for row in range(len(creature.directions))]
    with ProcessPoolExecutor(max_workers=5) as pool:
        done = list(pool.map(painted, *zip(*rows))) if rows else []
    for creature in painting:
        cells = [cells for (one, _), cells in zip(rows, done) if one is creature]
        creatures[creature.name] = paint(creature, {at: cell for row in cells for at, cell in row.items()})
    for guise in GUISES:
        if guise.name in wanted:
            guises[guise.name] = disguise(guise)
    ordered = lambda found, order: {it.name: found[it.name] for it in order if it.name in found} | found
    notes = {
        "about": "Whatever comes at the player, one picture a frame. A row for each direction; down_left, left and up_left are the mirrored pictures of "
                 "down_right, right and up_right. Numbers are pixels of the sheets, y down. 'first' is the column of the first frame, 'seconds' how long each stays.",
        # In the order of the file, with those that are not painted here.
        "creatures": creatures,
        "guises": ordered(guises, GUISES),
    }
    # Lists of numbers and names on one line each.
    text = re.sub(r"\[\s+([^\[\]{}]*?)\s+\]", lambda found: "[" + re.sub(r"\s*\n\s*", " ", found[1]) + "]", json.dumps(notes, indent=1))
    file.write_text(re.sub(r'\{\s+("(?:first|sheet)[^{}\[\]]*?)\s+\}', lambda found: "{" + re.sub(r"\s*\n\s*", " ", found[1]) + "}", text) + "\n")


if __name__ == "__main__":
    main()
