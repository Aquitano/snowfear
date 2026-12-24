# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "pillow"]
# ///
"""Paints everything that comes at the player.

`uv run assets/figures/paint/make_strangers.py [name ...]` paints the creatures of creatures.py, all or
those that are named, and writes assets/figures/strangers: a sheet for each with one row for each
direction, strangers.json, and strangers.png and strangers.html to look at them.
"""
import base64
import json
import re
import sys
from pathlib import Path

import numpy as np
from PIL import Image

import kit

# A blow over the head needs more room than people do. Everything that asks the kit does so later.
kit.CELL, kit.FEET = 224, (112, 176)

from colours import PALETTE, nearest, picture  # noqa: E402
from creatures import CREATURES, GUISES  # noqa: E402

HERE = Path(__file__).parent
PEOPLE = HERE.parent
OUT = PEOPLE / "strangers"
DUSK = (0x34, 0x3C, 0x4E, 255)
MOST_COLOURS = 48


def painted(creature):
    """All its cells by name and row, those of somebody who lies there the same in every row."""
    cells = {}
    for name, frames in creature.frames().items():
        for index, pose in enumerate(frames.poses):
            for row in range(len(creature.directions)):
                once = getattr(pose, "lies", False) and row > 0
                cells[name, index, row] = cells[name, index, 0] if once else creature.cells(creature.directions[row], pose)
    return cells


def room(cells):
    """The smallest cell that holds every frame, with the feet in the middle of its width."""
    solid = np.any([cell >= 0 for cell in cells.values()], axis=0)
    rows, columns = np.nonzero(solid.any(1))[0], np.nonzero(solid.any(0))[0]
    assert rows[0] > 0 and rows[-1] < kit.CELL - 1 and columns[0] > 0 and columns[-1] < kit.CELL - 1, "reaches out of the cell"
    x, y = kit.FEET
    half = int(max(x - columns[0], columns[-1] - x)) + 2
    top, bottom = int(rows[0]) - 1, int(rows[-1]) + 2
    return (x - half, top, x + half, bottom), [half, y - top]


def fewer(sheet):
    """Gives up the rarest colours for those that look most like them, until few enough are left."""
    found, times = np.unique(sheet[sheet >= 0], return_counts=True)
    while len(found) > MOST_COLOURS:
        rarest = found[times.argmin()]
        others = found[found != rarest]
        sheet = np.where(sheet == rarest, nearest(PALETTE[rarest], others), sheet)
        found, times = np.unique(sheet[sheet >= 0], return_counts=True)
    return sheet


def save(pixels, path):
    """With a table of its colours, which makes the file a third as large."""
    colours, which = np.unique(pixels.reshape(-1, 4), axis=0, return_inverse=True)
    image = Image.fromarray(which.reshape(pixels.shape[:2]).astype(np.uint8), "P")
    image.putpalette(colours[:, :3].astype(np.uint8).tobytes())
    image.save(path, optimize=True, transparency=colours[:, 3].astype(np.uint8).tobytes())


def paint(creature):
    cells = painted(creature)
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
                sheet[row * high : (row + 1) * high, column * wide : (column + 1) * wide] = cells[name, index, row][top:bottom, left:right]
            column += 1
    sheet = fewer(sheet)
    colours = len(np.unique(sheet)) - 1
    save(picture(sheet), OUT / f"{creature.name}.png")
    entry = {"about": creature.about, "sheet": f"{creature.name}.png", "cell": [wide, high], "feet": feet,
             "directions": [kit.DIRECTIONS[d] for d in creature.directions], "tiles_per_walk": creature.tiles, "frames": notes}
    if hasattr(creature, "muzzles"):
        entry["muzzle"] = {kit.DIRECTIONS[d]: [int(x - left), int(y - top)] for d, (x, y) in creature.muzzles().items()}
    print(f"{creature.name}: {colours} colours, cell {wide} x {high}, {column} frames", flush=True)
    return entry


def disguise(guise):
    """The sheets of all people, each turned into what only looks like them."""
    notes = json.loads((PEOPLE / "figures.json").read_text())
    (OUT / guise.name).mkdir(exist_ok=True)
    sheets = {}
    for person, file in notes["people"].items():
        sheet = np.array(Image.open(PEOPLE / file).convert("RGBA"))
        save(guise.turn(sheet, notes["cell"][0]), OUT / guise.name / file)
        sheets[person] = f"{guise.name}/{file}"
    print(f"{guise.name}: {len(sheets)} people", flush=True)
    return {"about": guise.about, "layout": "as the people in figures.json, whose weapons fit", "sheets": sheets}


def overview(notes):
    """Each of them beside the lineman: standing, walking, about to strike, striking, dead. Last the guises and the face at the window."""
    shown = [("idle", 0), ("walk", 1), ("wind", -1), ("attack", 0), ("dead", 0)]
    tall, high = 190, 210
    man = Image.open(PEOPLE / "lineman.png").convert("RGBA")
    people = json.loads((PEOPLE / "figures.json").read_text())
    size, (x, y) = people["cell"][0], people["feet"]
    names = [name for name in notes["creatures"] if "walk" in notes["creatures"][name]["frames"]]
    rows = len(names) + (1 if notes["guises"] else 0)
    out = Image.new("RGBA", (tall * (len(shown) + 2), high * rows), DUSK)

    def stand(row, column, sheet, cell, feet, frame, direction):
        part = sheet.crop((frame * cell[0], direction * cell[1], (frame + 1) * cell[0], (direction + 1) * cell[1]))
        out.alpha_composite(part, (max(0, int((column + 0.5) * tall - feet[0])), max(0, (row + 1) * high - 26 - feet[1])))

    for row, name in enumerate(names):
        entry = notes["creatures"][name]
        sheet = Image.open(OUT / entry["sheet"]).convert("RGBA")
        for half in (0, 8):
            stand(row, 0, man, (size, size), (x, y), half, 1)
        for column, (pose, index) in enumerate([*shown[:1], *shown]):
            frames = entry["frames"][pose]
            direction = 0 if column == 0 else 1
            stand(row, column + 1, sheet, entry["cell"], entry["feet"], frames["first"] + index % frames["count"], direction)
    for number, (guise, entry) in enumerate(notes["guises"].items()):
        for column, person in enumerate(("lineman", "hunter", "student")):
            sheet = Image.open(OUT / entry["sheets"][person]).convert("RGBA")
            for half in (0, 8):
                stand(rows - 1, column + 3 * number, sheet, (size, size), (x, y), half, 1)
    if "face" in notes["creatures"]:
        entry = notes["creatures"]["face"]
        stand(rows - 1, 6, Image.open(OUT / entry["sheet"]).convert("RGBA"), entry["cell"], entry["feet"], entry["frames"]["knock"]["first"], 0)
    return out.resize((out.width * 2, out.height * 2), Image.NEAREST)


def page(notes):
    inside = lambda path: "data:image/png;base64," + base64.b64encode(path.read_bytes()).decode()
    sheets = {name: inside(OUT / entry["sheet"]) for name, entry in notes["creatures"].items()}
    for guise, entry in notes["guises"].items():
        sheets |= {f"{guise} {person}": inside(OUT / file) for person, file in entry["sheets"].items()}
    sheets["lineman"] = inside(PEOPLE / "lineman.png")
    people = json.loads((PEOPLE / "figures.json").read_text())
    text = (HERE / "strangers.html").read_text().replace("/*NOTES*/null", json.dumps(notes))
    return text.replace("/*PEOPLE*/null", json.dumps(people)).replace("/*SHEETS*/null", json.dumps(sheets))


def main():
    everything = [*CREATURES, *GUISES]
    wanted = sys.argv[1:] or [it.name for it in everything]
    OUT.mkdir(exist_ok=True)
    file = OUT / "strangers.json"
    known = json.loads(file.read_text()) if file.exists() else {}
    creatures, guises = known.get("creatures", {}), known.get("guises", {})
    for creature in CREATURES:
        if creature.name in wanted:
            creatures[creature.name] = paint(creature)
    for guise in GUISES:
        if guise.name in wanted:
            guises[guise.name] = disguise(guise)
    ordered = lambda found, order: {it.name: found[it.name] for it in order if it.name in found}
    notes = {
        "about": "Whatever comes at the player, one picture a frame. A row for each direction; down_left, left and up_left are the mirrored pictures of "
                 "down_right, right and up_right. Numbers are pixels of the sheets, y down. 'first' is the column of the first frame, 'seconds' how long each stays.",
        "scale": 2,
        "creatures": ordered(creatures, CREATURES),
        "guises": ordered(guises, GUISES),
    }
    # Lists of numbers and names on one line each.
    text = re.sub(r"\[\s+([^\[\]{}]*?)\s+\]", lambda found: "[" + re.sub(r"\s*\n\s*", " ", found[1]) + "]", json.dumps(notes, indent=1))
    file.write_text(re.sub(r'\{\s+("(?:first|sheet)[^{}\[\]]*?)\s+\}', lambda found: "{" + re.sub(r"\s*\n\s*", " ", found[1]) + "}", text) + "\n")
    overview(notes).save(OUT / "strangers.png", optimize=True)
    (OUT / "strangers.html").write_text(page(notes))


if __name__ == "__main__":
    main()
