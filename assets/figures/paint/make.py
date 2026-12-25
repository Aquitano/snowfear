# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "pillow"]
# ///
"""Reads the people off assets/survivors/reference.png and paints them from every side.

`uv run assets/figures/paint/make.py [name ...]` paints the people of people.py, all or those that are
named, and writes assets/figures: the sheet of each, the weapons cut to fit his hands and figures.json.
One pixel of a sheet is one of the world. It stops when a figure breaks a rule of the sheets.
"""
import json
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np

import figures
import small
from colours import save
from figures import GAITS, STANCES, SWINGS_ALONG
from kit import DIRECTIONS
from kit import CELL as PAINTED
from kit import FEET as PAINTED_FEET
from people import PEOPLE

HERE = Path(__file__).parent
OUT = HERE.parent
CELL = PAINTED // 2
FEET = [v // 2 for v in PAINTED_FEET]
MARGIN = 12
MOST_COLOURS = 24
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
    ("organ_gun", ["long_gun"]),
    *(("pry_bar", [stance]) for stance in SWINGS_ALONG),
]
# The columns of the upper body: the poses, then the arms that swing, behind the one who lies dead.
ALL_STANCES = STANCES + SWINGS_ALONG


def heights(person):
    """How tall he stands in each direction, which has to fit doors and other people."""
    found = {}
    for d, direction in enumerate(DIRECTIONS):
        rows = np.nonzero(((figures.legs(person, d, "stand") >= 0) | (figures.upper(person, d, "idle")[0] >= 0)).any(1))[0]
        found[direction] = int(rows.max() - rows.min() + 1)
    assert all(45 <= height <= 50 for height in found.values()), f"{person.name} standing: {found}"
    return found


class Set:
    """All cells of one person."""

    def __init__(self, person):
        rows = range(len(DIRECTIONS))
        self.person = person
        self.legs = {(d, g): figures.legs(person, d, g) for d in rows for g in GAITS}
        self.fallen = figures.fallen(person)
        # A weapon is what is different once he holds it: cut by the hands and the body in front.
        self.upper, self.held = {}, {}
        for d in rows:
            for stance in ALL_STANCES:
                self.upper[d, stance] = figures.upper(person, d, stance)
                for index, (weapon, stances) in enumerate(HELD):
                    if stances[0] == stance:
                        armed, grip, tip = figures.upper(person, d, stance, weapon)
                        self.held[d, index] = np.where(armed != self.upper[d, stance][0], armed, -1), grip, tip

    def sheet(self):
        columns = len(GAITS) + len(STANCES) + 1 + len(SWINGS_ALONG)
        cells = np.full((CELL * len(DIRECTIONS), CELL * columns), -1)
        for d in range(len(DIRECTIONS)):
            dead = self.fallen if d == 0 else np.full((CELL, CELL), -1)
            row = [self.legs[d, g] for g in GAITS] + [self.upper[d, s][0] for s in STANCES]
            row += [dead] + [self.upper[d, s][0] for s in SWINGS_ALONG]
            for column, cell in enumerate(row):
                cells[d * CELL : (d + 1) * CELL, column * CELL : (column + 1) * CELL] = cell
        return small.fewer_colours(cells, MOST_COLOURS)

    def weapons(self):
        cells = np.full((WIDE * len(DIRECTIONS), WIDE * len(HELD)), -1)
        for (d, index), (cell, _, _) in self.held.items():
            y, x = d * WIDE + MARGIN, index * WIDE + MARGIN
            cells[y : y + CELL, x : x + CELL] = cell
        return cells

    def check(self):
        """The rules that every sheet has to keep. How tall he is has been looked at before."""
        name = self.person.name
        cells = [*self.legs.items(), *((k, v[0]) for k, v in self.upper.items()), *((k, v[0]) for k, v in self.held.items()), ("fallen", self.fallen)]
        for key, cell in cells:
            edge = np.concatenate([cell[0], cell[-1], cell[:, 0], cell[:, -1]])
            assert (edge < 0).all(), f"{name} {key} reaches out of its cell"
        return f"{name} fits"


def holds(person_set, image):
    """Where the hands of one person are, and the weapons that are cut to fit them."""
    d_of = list(enumerate(DIRECTIONS))
    in_wide = lambda at: [v + MARGIN for v in at]
    return {
        "hands": {s: {name: {"at": person_set.upper[d, s][1], "behind": False} for d, name in d_of} for s in ALL_STANCES},
        "weapons": {
            "image": image,
            "cell": [WIDE, WIDE],
            "pictures": [
                {
                    "column": index, "weapon": weapon, "fits": stances,
                    "grip": {name: in_wide(person_set.held[d, index][1]) for d, name in d_of},
                    "tip": {name: in_wide(person_set.held[d, index][2]) for d, name in d_of},
                }
                for index, (weapon, stances) in enumerate(HELD)
            ],
        },
    }  # fmt: skip


def description(people, first, others):
    """What the game has to know. `first` holds for everybody who has no entry of his own in `others`."""
    return {
        "about": "A person is drawn in three steps: the cell of the legs, on it the cell of the upper body moved by upper_moves of the legs, on that the picture of the weapon with its grip on the hand. Pictures of weapons are cut where the body is in front of them, so they always go on top. Pixels are counted in the sheets, and each is one pixel of the world. Walking with empty hands or the pry bar, the arms swing with the legs: walk_n goes with carry_walk_n. Hands and weapons are those of by_person where he has an entry there.",
        "cell": [CELL, CELL],
        "feet": FEET,
        "directions": DIRECTIONS,
        "legs": GAITS,
        "upper": STANCES,
        "dead": {"column": len(GAITS) + len(STANCES), "row": 0},
        "carry_walk": {"first_column": len(GAITS) + len(STANCES) + 1, "frames": len(SWINGS_ALONG)},
        "walk": {"frames": figures.STEPS, "world_pixels": figures.STRIDE, "tiles": figures.STRIDE / 16},
        "people": {name: f"{name}.png" for name in people},
        "upper_moves": {name: [figures.upper_move(d, g) for g in GAITS] for d, name in enumerate(DIRECTIONS)},
        **first,
        "by_person": others,
    }


def as_text(value, depth=0):
    """JSON with a line for each entry of the two outer levels, so that a change can be read."""
    if not isinstance(value, dict):
        return json.dumps(value)
    pad = "  " * (depth + 1)
    lines = []
    for key, inner in value.items():
        if key == "pictures":
            text = "[\n" + ",\n".join(f"{pad}  {json.dumps(entry)}" for entry in inner) + f"\n{pad}]"
        else:
            nested = isinstance(inner, dict) and any(isinstance(v, (dict, list)) for v in inner.values())
            # The points of one pose are one line.
            text = as_text(inner, depth + 1) if nested and key not in ALL_STANCES else json.dumps(inner)
        lines.append(f"{pad}{json.dumps(key)}: {text}")
    return "{\n" + ",\n".join(lines) + "\n" + "  " * depth + "}"


def weapons_of(name):
    return "weapons.png" if name == PEOPLE[0].name else f"weapons/{name}.png"


def paint(person):
    """Writes the sheets of one person and returns what the game has to know about his hands."""
    tall, person_set = heights(person), Set(person)
    print(person_set.check(), tall, flush=True)
    save(person_set.sheet(), OUT / f"{person.name}.png")
    save(person_set.weapons(), OUT / weapons_of(person.name))
    return holds(person_set, weapons_of(person.name))


def main():
    wanted = [person for person in PEOPLE if person.name in sys.argv[1:] or not sys.argv[1:]]
    file = OUT / "figures.json"
    known = json.loads(file.read_text()) if file.exists() else {}
    others = {PEOPLE[0].name: {key: known.get(key) for key in ("hands", "weapons")}} | known.get("by_person", {})
    (OUT / "weapons").mkdir(exist_ok=True)
    with ProcessPoolExecutor(max_workers=4) as pool:
        others |= zip([person.name for person in wanted], pool.map(paint, wanted))
    names = [person.name for person in PEOPLE if (OUT / f"{person.name}.png").exists()]
    first = others.pop(PEOPLE[0].name)
    text = as_text(description(names, first, {name: others[name] for name in names if name in others}))
    json.loads(text)
    file.write_text(text + "\n")


if __name__ == "__main__":
    main()
