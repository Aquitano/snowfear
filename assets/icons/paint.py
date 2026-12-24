# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "pillow"]
# ///
"""Paints every picture that the pages, the cards, the corner and the quick slots show.

`uv run assets/icons/paint.py` writes icons.png and icons.json. Things are 24 by 24 pixels, one row
after the other, and below them stand the weapons, 48 by 24. They are shown at whole multiples only.
"""
import json
from pathlib import Path

import numpy as np
from drawing import HIGH, Icon
from things import THINGS
from guns import WEAPONS

from colours import save

HERE = Path(__file__).parent
IN_A_ROW = 12


def main():
    drawn = [(name, draw(Icon()).done()) for name, draw in THINGS.items()]
    rows = -(-len(drawn) // IN_A_ROW)
    of_weapons = IN_A_ROW // 2
    high = rows + -(-len(WEAPONS) // of_weapons)
    sheet = np.full((high * HIGH, IN_A_ROW * HIGH), -1)
    places = {}
    for index, (name, cells) in enumerate(drawn):
        x, y = index % IN_A_ROW * HIGH, index // IN_A_ROW * HIGH
        sheet[y : y + HIGH, x : x + HIGH] = cells
        places[name] = [x, y, HIGH, HIGH]
    for index, (name, draw) in enumerate(WEAPONS.items()):
        x, y = index % of_weapons * 2 * HIGH, (rows + index // of_weapons) * HIGH
        sheet[y : y + HIGH, x : x + 2 * HIGH] = draw(Icon(2 * HIGH)).done()
        places[name] = [x, y, 2 * HIGH, HIGH]
    save(sheet, HERE / "icons.png")
    lines = ",\n".join(f"    {json.dumps(name)}: {json.dumps(place)}" for name, place in places.items())
    (HERE / "icons.json").write_text('{\n  "image": "icons.png",\n  "icons": {\n' + lines + "\n  }\n}\n")
    print(f"{len(places)} icons, {len(np.unique(sheet)) - 1} colours")


if __name__ == "__main__":
    main()
