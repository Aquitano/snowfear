"""Who is painted: what each person wears, and where he is in the reference. One entry a person."""
from dataclasses import dataclass


@dataclass(frozen=True)
class Person:
    name: str
    # The part of the reference that holds him: corner and size in pixels of the picture.
    corner: tuple
    size: tuple
    # The spot between the feet, in pixels of the figure once it is read off the reference.
    feet: tuple
    # Cuts, as polygons in pixels of the figure: the arms, the head, the fur with the scarf, and
    # everything that belongs to the upper body.
    near_arm: tuple
    far_arm: tuple
    head: tuple
    collar: tuple
    upper: tuple
    bag_there: tuple
    # The colours of what he wears, by their names in colours.py. None is left off.
    coat: str = "jacket"
    band: str | None = "band"
    fur: str | None = "fur"
    wool: str | None = "scarf"
    leather: str | None = "bag"


LINEMAN = Person(
    name="lineman",
    corner=(75, 0),
    size=(270, 425),
    feet=(30, 84),
    near_arm=((0, 18), (8, 18), (9, 28), (13, 30), (20, 34), (22, 38), (22, 48), (20, 53), (18, 54), (18, 72), (0, 72)),
    far_arm=((49, 24), (58, 24), (58, 60), (46, 60), (46, 56), (48, 52), (48, 40), (49, 33)),
    head=((20, 8), (24, 0), (40, 0), (47, 8), (48, 18), (46, 20), (45, 30), (41, 33), (36, 33), (31, 30), (26, 25), (22, 21), (20, 19)),
    collar=((8, 26), (8, 18), (14, 8), (20, 8), (22, 21), (26, 25), (31, 30), (36, 33), (41, 33), (45, 30), (46, 16), (51, 16), (51, 28), (48, 35), (45, 36), (42, 41), (36, 43), (34, 43), (33, 40), (28, 39), (20, 36), (14, 31), (11, 29)),
    upper=((0, 0), (58, 0), (58, 59), (46, 59), (45, 60), (42, 62), (38, 65), (34, 66), (33, 71), (18, 71), (18, 68), (16, 71), (0, 71)),
    bag_there=((18, 53), (34, 53), (34, 71), (18, 71)),
)
PEOPLE = [LINEMAN]
