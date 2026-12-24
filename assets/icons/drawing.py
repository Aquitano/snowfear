"""What the icons are drawn with. They have the colours, the outline and the light of the people, so
this takes all three from their painter. The light comes from the upper left."""
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

sys.path.insert(0, str(Path(__file__).parents[1] / "figures" / "paint"))

import small  # noqa: E402
from colours import BLACK, INK, RAMP  # noqa: E402

HIGH = 24
# The two lines, and nothing at all.
LINE = {"k": int(BLACK), "K": int(INK), "_": -1}


class Icon:
    """A drawing of whole pixels. Colours are a ramp and one of its tones, from dark to light."""

    def __init__(self, wide=24):
        self.cells = np.full((HIGH, wide), -1)

    def _mask(self, draw):
        picture = Image.new("1", (self.cells.shape[1], HIGH))
        draw(ImageDraw.Draw(picture))
        return np.array(picture)

    def fill(self, mask, ramp, tone):
        self.cells[mask] = LINE[ramp] if ramp in LINE else int(RAMP[ramp][tone])
        return self

    def poly(self, ramp, tone, *points):
        return self.fill(self._mask(lambda d: d.polygon(points, fill=1, outline=1)), ramp, tone)

    def rect(self, ramp, tone, x0, y0, x1, y1):
        return self.fill(self._mask(lambda d: d.rectangle((x0, y0, x1, y1), fill=1)), ramp, tone)

    def line(self, ramp, tone, *points, wide=1):
        return self.fill(self._mask(lambda d: d.line(points, fill=1, width=wide)), ramp, tone)

    def dots(self, ramp, tone, *points):
        for x, y in points:
            self.cells[y, x] = LINE[ramp] if ramp in LINE else int(RAMP[ramp][tone])
        return self

    def ball(self, ramp, tones, x, y, rx, ry=None):
        """Round, with one tone for each step away from the light."""
        ry = ry or rx
        rows, columns = np.mgrid[0:HIGH, 0 : self.cells.shape[1]]
        across, down = (columns - x) / rx, (rows - y) / ry
        inside = across**2 + down**2 <= 1.0
        away = np.hypot(across + 0.45, down + 0.45) / 1.45
        steps = np.clip((away * len(tones)).astype(int), 0, len(tones) - 1)
        for step, tone in enumerate(tones):
            self.fill(inside & (steps == step), ramp, tone)
        return self

    def tube(self, ramp, tones, x0, y0, x1, y1):
        """A round bar between two points, one line of pixels for each tone, the first on the lit side."""
        steep = abs(y1 - y0) > abs(x1 - x0)
        for step, tone in enumerate(tones):
            dx, dy = (step, 0) if steep else (0, step)
            self.line(ramp, tone, (x0 + dx, y0 + dy), (x1 + dx, y1 + dy))
        return self

    def box(self, ramp, tones, x, y, left, right, high):
        """A box seen from a corner, as everything in the world is: `x`, `y` is its lowest corner, and it
        goes so far to the left and to the right. Tones are those of the top, the left and the right."""
        top, near, far = tones
        a, b = (x - left, y - left // 2), (x + right, y - right // 2)
        back = (x + right - left, y - left // 2 - right // 2)
        up = lambda point: (point[0], point[1] - high)
        self.poly(ramp, far, (x, y), b, up(b), up((x, y)))
        self.poly(ramp, near, (x, y), a, up(a), up((x, y)))
        self.poly(ramp, top, up((x, y)), up(a), up(back), up(b))
        return self

    def text(self, x, y, letters, drawing):
        """Pixels set one by one. `letters` gives each its ramp and tone; a dot leaves what is there."""
        for row, line in enumerate(drawing.split()):
            for column, letter in enumerate(line):
                if letter != "." and x + column >= self.cells.shape[1]:
                    raise ValueError(f"line {row + 1} is too long")
                if letter != ".":
                    self.cells[y + row, x + column] = LINE[letter] if letter in LINE else int(RAMP[letters[letter][0]][letters[letter][1]])
        return self

    def done(self):
        inner = np.zeros_like(self.cells, bool)
        inner[1:-1, 1:-1] = True
        # The outermost pixels belong to the outline.
        return small.outline(np.where(inner, self.cells, -1), HIGH)
