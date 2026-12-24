# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "pillow"]
# ///
"""Reads the people off assets/survivors/reference.png and paints them from every side.

`uv run assets/figures/paint/make.py` writes assets/figures: a sheet for each person of people.py, the
weapons, figures.json, and the pictures to look at them. It stops when a figure breaks a rule of the
sheets.
"""
import base64
import json
import os
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

# The work is shared out by cell, so the libraries need no threads of their own.
os.environ.setdefault("OMP_NUM_THREADS", "1")
os.environ.setdefault("OPENBLAS_NUM_THREADS", "1")

import numpy as np
from PIL import Image

import figures
from colours import picture
from figures import GAITS, STANCES, moved
from kit import CELL, DIRECTIONS, FEET
from original import REFERENCE, STEP
from people import PEOPLE

HERE = Path(__file__).parent
OUT = HERE.parent
MARGIN = 24
WIDE = CELL + 2 * MARGIN
# Each picture of a weapon and the poses whose hands it fits.
HELD = [
    ("pry_bar", ["idle", "breathing"]),
    ("pry_bar", ["strike_1"]),
    ("pry_bar", ["strike_2"]),
    ("pry_bar", ["strike_3"]),
    ("nail_gun", ["pistol"]),
    ("sawn_off", ["long_gun"]),
    ("rifle", ["long_gun"]),
]
DUSK, SNOW, CAR = (0x34, 0x3C, 0x4E, 255), (0xA9, 0xB8, 0xC1, 255), (0x17, 0x22, 0x2A, 255)


def paint(job):
    kind, person, direction, what = job
    if kind == "legs":
        return figures.legs(person, direction, what)
    if kind == "upper":
        return figures.upper(person, direction, what)
    if kind == "held":
        weapon, stances = HELD[what]
        return figures.upper(person, direction, stances[0], weapon)
    return figures.fallen(person)


class Set:
    """All cells of one person."""

    def __init__(self, person, pool):
        rows = range(len(DIRECTIONS))
        jobs = [("legs", person, d, gait) for d in rows for gait in GAITS]
        jobs += [("upper", person, d, stance) for d in rows for stance in STANCES]
        jobs += [("held", person, d, index) for d in rows for index in range(len(HELD))]
        jobs += [("fallen", person, 0, None)]
        done = dict(zip([(kind, d, what) for kind, _, d, what in jobs], pool.map(paint, jobs)))
        self.person = person
        self.legs = {(d, g): done["legs", d, g] for d in rows for g in GAITS}
        self.upper = {(d, s): done["upper", d, s] for d in rows for s in STANCES}
        self.fallen = done["fallen", 0, None]
        # A weapon is what is different once he holds it: cut by the hands and the body in front.
        self.held = {}
        for d in rows:
            for index, (_, stances) in enumerate(HELD):
                armed, grip, tip = done["held", d, index]
                bare = self.upper[d, stances[0]][0]
                self.held[d, index] = np.where(armed != bare, armed, -1), grip, tip

    def together(self, direction, gait="stand", stance="idle", held=None, aim=None):
        """Him as the game puts him together, in the larger cell of the weapons."""
        aim = direction if aim is None else aim
        cells = np.full((WIDE, WIDE), -1)
        inner = np.s_[MARGIN : MARGIN + CELL, MARGIN : MARGIN + CELL]
        cells[inner] = self.legs[direction, gait]
        for layer in [self.upper[aim, stance][0]] + ([self.held[aim, held][0]] if held is not None else []):
            wide = np.full((WIDE, WIDE), -1)
            wide[inner] = layer
            wide = moved(wide, *figures.upper_move(direction, gait), -1)
            cells = np.where(wide >= 0, wide, cells)
        return cells

    def sheet(self):
        columns = len(GAITS) + len(STANCES) + 1
        cells = np.full((CELL * len(DIRECTIONS), CELL * columns), -1)
        for d in range(len(DIRECTIONS)):
            row = [self.legs[d, g] for g in GAITS] + [self.upper[d, s][0] for s in STANCES] + ([self.fallen] if d == 0 else [])
            for column, cell in enumerate(row):
                cells[d * CELL : (d + 1) * CELL, column * CELL : (column + 1) * CELL] = cell
        return cells

    def weapons(self):
        cells = np.full((WIDE * len(DIRECTIONS), WIDE * len(HELD)), -1)
        for (d, index), (cell, _, _) in self.held.items():
            y, x = d * WIDE + MARGIN, index * WIDE + MARGIN
            cells[y : y + CELL, x : x + CELL] = cell
        return cells

    def check(self):
        """The rules that every sheet has to keep."""
        name = self.person.name
        heights = {}
        for d, direction in enumerate(DIRECTIONS):
            rows = np.nonzero((self.together(d) >= 0).any(1))[0]
            heights[direction] = int(rows.max() - rows.min() + 1)
        assert all(90 <= height <= 100 for height in heights.values()), f"{name} standing: {heights}"
        cells = [*self.legs.items(), *((k, v[0]) for k, v in self.upper.items()), *((k, v[0]) for k, v in self.held.items()), ("fallen", self.fallen)]
        for key, cell in cells:
            edge = np.concatenate([cell[0], cell[-1], cell[:, 0], cell[:, -1]])
            assert (edge < 0).all(), f"{name} {key} reaches out of its cell"
        colours = len(np.unique(np.concatenate([self.sheet().ravel(), self.weapons().ravel()]))) - 1
        assert colours <= 48, f"{name} has {colours} colours"
        return f"{name}: {colours} colours, heights {heights}"


def whole(at):
    return [int(np.floor(v + 0.5)) for v in at[:2]]


def description(sets):
    first = sets[0]
    d_of = list(enumerate(DIRECTIONS))
    in_wide = lambda at: [v + MARGIN for v in whole(at)]
    return {
        "about": "A person is drawn in three steps: the cell of the legs, on it the cell of the upper body moved by upper_moves of the legs, on that the picture of the weapon with its grip on the hand. Pictures of weapons are cut where the body is in front of them, so they always go on top. Pixels are counted in the sheets, of which `scale` make one pixel of the world.",
        "scale": 2,
        "cell": [CELL, CELL],
        "feet": list(FEET),
        "directions": DIRECTIONS,
        "legs": GAITS,
        "upper": STANCES,
        "dead": {"column": len(GAITS) + len(STANCES), "row": 0},
        "walk": {"frames": 6, "world_pixels": figures.STEP, "tiles": figures.STEP / 16},
        "people": {s.person.name: f"{s.person.name}.png" for s in sets},
        "upper_moves": {name: [figures.upper_move(d, g) for g in GAITS] for d, name in d_of},
        "hands": {s: {name: {"at": whole(first.upper[d, s][1]), "behind": False} for d, name in d_of} for s in STANCES},
        "weapons": {
            "image": "weapons.png",
            "cell": [WIDE, WIDE],
            "pictures": [
                {
                    "column": index, "weapon": weapon, "fits": stances,
                    "grip": {name: in_wide(first.held[d, index][1]) for d, name in d_of},
                    "tip": {name: in_wide(first.held[d, index][2]) for d, name in d_of},
                }
                for index, (weapon, stances) in enumerate(HELD)
            ],
        },
    }  # fmt: skip


def as_text(value, depth=0):
    """JSON with a line for each entry of the two outer levels, so that a change can be read."""
    if depth > 1 or not isinstance(value, dict):
        return json.dumps(value)
    pad = "  " * (depth + 1)
    lines = []
    for key, inner in value.items():
        if key == "pictures":
            text = "[\n" + ",\n".join(f"{pad}  {json.dumps(entry)}" for entry in inner) + f"\n{pad}]"
        else:
            text = as_text(inner, depth + 1) if key in ("hands", "weapons", "upper_moves") else json.dumps(inner)
        lines.append(f"{pad}{json.dumps(key)}: {text}")
    return "{\n" + ",\n".join(lines) + "\n" + "  " * depth + "}"


def on(ground, size):
    return Image.new("RGBA", size, ground)


def enlarged(image, times):
    return image.resize((image.width * times, image.height * times), Image.NEAREST)


def comparison(person_set):
    """The reference as it was drawn, and him from every side, at the same height, on dusk, snow and in a car."""
    person = person_set.person
    (left, top), (width, height) = person.corner, person.size
    original = Image.open(REFERENCE).convert("RGBA").crop((left, top, left + width, top + height))
    solid = original.getchannel("A").point(lambda a: 255 if a >= 200 else 0)
    box, zoom = solid.getbbox(), 4
    original.putalpha(solid)
    original = original.crop(box)
    original = original.resize([round(v / STEP * zoom) for v in original.size], Image.NEAREST)
    step, tall = 76, 116
    out = on(DUSK, (step * 6 * zoom, tall * 3 * zoom))
    for band, ground in enumerate((DUSK, SNOW, CAR)):
        out.paste(ground, (0, band * tall * zoom, out.width, (band + 1) * tall * zoom))
        out.alpha_composite(original, ((step * zoom - original.width) // 2, band * tall * zoom + 10 * zoom))
        for d in range(len(DIRECTIONS)):
            cell = Image.fromarray(picture(person_set.together(d)))
            x = MARGIN + FEET[0] - step // 2
            y = MARGIN + FEET[1] - person.feet[1] - 10
            cell = enlarged(cell.crop((x, y, x + step, y + tall)), zoom)
            out.alpha_composite(cell, ((d + 1) * step * zoom, band * tall * zoom))
    return out


def overview(person_set):
    """Every direction in a row: standing, walking, each weapon, the blow, and the other poses."""
    poses = [("stand", "idle", None)] + [(f"walk_{i}", "idle", None) for i in range(1, 7)]
    poses += [("stand", "idle", 0), ("stand", "pistol", 4), ("stand", "long_gun", 5), ("stand", "long_gun", 6)]
    poses += [("stand", "strike_1", 1), ("walk_1", "strike_2", 2), ("walk_2", "strike_3", 3)]
    poses += [("stand", s, None) for s in ("hands_forward", "carrying", "hurt")] + [("dash", "idle", None)]
    x0, y0, x1, y1 = 38, 22, 160, 172
    out = on(DUSK, ((x1 - x0) * (len(poses) + 1), (y1 - y0) * len(DIRECTIONS)))
    for column, (gait, stance, held) in enumerate(poses):
        for d in range(len(DIRECTIONS)):
            cell = Image.fromarray(picture(person_set.together(d, gait, stance, held)))
            out.alpha_composite(cell.crop((x0, y0, x1, y1)), (column * (x1 - x0), d * (y1 - y0)))
    dead = Image.fromarray(picture(person_set.fallen))
    out.alpha_composite(dead.crop((x0 - MARGIN, y0 - MARGIN, x1 - MARGIN, y1 - MARGIN)), (len(poses) * (x1 - x0), 0))
    return enlarged(out, 2)


def page(first, text):
    inside = lambda name: "data:image/png;base64," + base64.b64encode((OUT / name).read_bytes()).decode()
    template = (HERE / "preview.html").read_text()
    return template.replace("/*FIGURES*/null", text).replace("/*PEOPLE*/", inside(f"{first}.png")).replace("/*WEAPONS*/", inside("weapons.png"))


def main():
    with ProcessPoolExecutor(4) as pool:
        sets = [Set(person, pool) for person in PEOPLE]
    for person_set in sets:
        print(person_set.check())
        name = person_set.person.name
        Image.fromarray(picture(person_set.sheet())).save(OUT / f"{name}.png", optimize=True)
        overview(person_set).save(OUT / f"{name}-preview.png", optimize=True)
    # Everybody holds things in the same places, so the weapons are cut once, for the first.
    Image.fromarray(picture(sets[0].weapons())).save(OUT / "weapons.png", optimize=True)
    comparison(sets[0]).save(OUT / "compare.png", optimize=True)
    text = as_text(description(sets))
    json.loads(text)
    (OUT / "figures.json").write_text(text + "\n")
    (OUT / "preview.html").write_text(page(PEOPLE[0].name, text))


if __name__ == "__main__":
    main()
