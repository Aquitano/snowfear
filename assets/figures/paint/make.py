# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "pillow"]
# ///
"""Reads the people off assets/survivors/reference.png and paints them from every side.

`uv run assets/figures/paint/make.py [name ...]` paints the people of people.py, all or those that are
named, and writes assets/figures: the sheet of each, the weapons cut to fit his hands, figures.json, and
the pictures to look at them. It stops when a figure breaks a rule of the sheets.
"""
import base64
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image

import figures
from colours import picture
from figures import GAITS, STANCES, SWINGS_ALONG, moved
from kit import CELL, DIRECTIONS, FEET
from original import REFERENCE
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
    *(("pry_bar", [stance]) for stance in SWINGS_ALONG),
]
# The columns of the upper body: the poses, then the arms that swing, behind the one who lies dead.
ALL_STANCES = STANCES + SWINGS_ALONG
DUSK, SNOW, CAR = (0x34, 0x3C, 0x4E, 255), (0xA9, 0xB8, 0xC1, 255), (0x17, 0x22, 0x2A, 255)


def heights(person):
    """How tall he stands in each direction, which has to fit doors and other people."""
    found = {}
    for d, direction in enumerate(DIRECTIONS):
        rows = np.nonzero(((figures.legs(person, d, "stand") >= 0) | (figures.upper(person, d, "idle")[0] >= 0)).any(1))[0]
        found[direction] = int(rows.max() - rows.min() + 1)
    assert all(90 <= height <= 100 for height in found.values()), f"{person.name} standing: {found}"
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
        columns = len(GAITS) + len(STANCES) + 1 + len(SWINGS_ALONG)
        cells = np.full((CELL * len(DIRECTIONS), CELL * columns), -1)
        for d in range(len(DIRECTIONS)):
            dead = self.fallen if d == 0 else np.full((CELL, CELL), -1)
            row = [self.legs[d, g] for g in GAITS] + [self.upper[d, s][0] for s in STANCES]
            row += [dead] + [self.upper[d, s][0] for s in SWINGS_ALONG]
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
        """The rules that every sheet has to keep. How tall he is has been looked at before."""
        name = self.person.name
        cells = [*self.legs.items(), *((k, v[0]) for k, v in self.upper.items()), *((k, v[0]) for k, v in self.held.items()), ("fallen", self.fallen)]
        for key, cell in cells:
            edge = np.concatenate([cell[0], cell[-1], cell[:, 0], cell[:, -1]])
            assert (edge < 0).all(), f"{name} {key} reaches out of its cell"
        colours = len(np.unique(np.concatenate([self.sheet().ravel(), self.weapons().ravel()]))) - 1
        assert colours <= 48, f"{name} has {colours} colours"
        return f"{name}: {colours} colours"


def whole(at):
    return [int(np.floor(v + 0.5)) for v in at[:2]]


def holds(person_set, image):
    """Where the hands of one person are, and the weapons that are cut to fit them."""
    d_of = list(enumerate(DIRECTIONS))
    in_wide = lambda at: [v + MARGIN for v in whole(at)]
    return {
        "hands": {s: {name: {"at": whole(person_set.upper[d, s][1]), "behind": False} for d, name in d_of} for s in ALL_STANCES},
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
        "about": "A person is drawn in three steps: the cell of the legs, on it the cell of the upper body moved by upper_moves of the legs, on that the picture of the weapon with its grip on the hand. Pictures of weapons are cut where the body is in front of them, so they always go on top. Pixels are counted in the sheets, of which `scale` make one pixel of the world. Walking with empty hands or the pry bar, the arms swing with the legs: walk_n goes with carry_walk_n. Hands and weapons are those of by_person where he has an entry there.",
        "scale": 2,
        "cell": [CELL, CELL],
        "feet": list(FEET),
        "directions": DIRECTIONS,
        "legs": GAITS,
        "upper": STANCES,
        "dead": {"column": len(GAITS) + len(STANCES), "row": 0},
        "carry_walk": {"first_column": len(GAITS) + len(STANCES) + 1, "frames": len(SWINGS_ALONG)},
        "walk": {"frames": 6, "world_pixels": figures.STRIDE, "tiles": figures.STRIDE / 16},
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
    original = original.resize([round(v / person.step * zoom) for v in original.size], Image.NEAREST)
    step, tall = 76, 116
    out = on(DUSK, (step * 6 * zoom, tall * 3 * zoom))
    for band, ground in enumerate((DUSK, SNOW, CAR)):
        out.paste(ground, (0, band * tall * zoom, out.width, (band + 1) * tall * zoom))
        out.alpha_composite(original, ((step * zoom - original.width) // 2, band * tall * zoom + 10 * zoom))
        for d in range(len(DIRECTIONS)):
            cell = Image.fromarray(picture(person_set.together(d)))
            x = MARGIN + FEET[0] - step // 2
            y = MARGIN + figures.corner_of(person)[1] - 10
            cell = enlarged(cell.crop((x, y, x + step, y + tall)), zoom)
            out.alpha_composite(cell, ((d + 1) * step * zoom, band * tall * zoom))
    return out


def overview(person_set):
    """Every direction in a row: standing, walking, each weapon, the blow, and the other poses."""
    poses = [("stand", "idle", None)] + [(f"walk_{i}", f"carry_walk_{i}", None) for i in range(1, 7)]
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


def everybody(names):
    """All of them standing side by side, a row for each direction."""
    step, tall, foot = 82, 112, 96
    out = on(DUSK, (step * len(names), tall * len(DIRECTIONS)))
    for column, name in enumerate(names):
        sheet = Image.open(OUT / f"{name}.png")
        for d in range(len(DIRECTIONS)):
            for cell in (0, len(GAITS)):
                x, y = cell * CELL + FEET[0] - step // 2, d * CELL + FEET[1] - foot
                out.alpha_composite(sheet.crop((x, y, x + step, y + tall)), (column * step, d * tall))
    return enlarged(out, 3)


def page(names, text):
    inside = lambda name: "data:image/png;base64," + base64.b64encode((OUT / name).read_bytes()).decode()
    weapons = {name: inside(weapons_of(name)) for name in names}
    sheets = {"people": {name: inside(f"{name}.png") for name in names}, "weapons": weapons}
    return (HERE / "preview.html").read_text().replace("/*FIGURES*/null", text).replace("/*SHEETS*/null", json.dumps(sheets))


def weapons_of(name):
    return "weapons.png" if name == PEOPLE[0].name else f"weapons/{name}.png"


def main():
    wanted = sys.argv[1:] or [person.name for person in PEOPLE]
    file = OUT / "figures.json"
    known = json.loads(file.read_text()) if file.exists() else {}
    first, others = {key: known.get(key) for key in ("hands", "weapons")}, known.get("by_person", {})
    for folder in ("weapons", "compare"):
        (OUT / folder).mkdir(exist_ok=True)
    for person in PEOPLE:
        name = person.name
        if name not in wanted:
            continue
        tall = heights(person)
        person_set = Set(person)
        print(person_set.check(), tall, flush=True)
        Image.fromarray(picture(person_set.sheet())).save(OUT / f"{name}.png", optimize=True)
        Image.fromarray(picture(person_set.weapons())).save(OUT / weapons_of(name), optimize=True)
        entry = holds(person_set, weapons_of(name))
        if person is PEOPLE[0]:
            first = entry
            comparison(person_set).save(OUT / "compare.png", optimize=True)
            overview(person_set).save(OUT / f"{name}-preview.png", optimize=True)
        else:
            others[name] = entry
            comparison(person_set).save(OUT / "compare" / f"{name}.png", optimize=True)
    names = [person.name for person in PEOPLE if (OUT / f"{person.name}.png").exists()]
    text = as_text(description(names, first, {name: others[name] for name in names if name in others}))
    json.loads(text)
    file.write_text(text + "\n")
    (OUT / "preview.html").write_text(page(names, text))
    if len(names) > 1:
        everybody(names).save(OUT / "everybody.png", optimize=True)


if __name__ == "__main__":
    main()
