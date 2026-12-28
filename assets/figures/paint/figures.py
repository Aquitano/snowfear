"""Puts a person together: the legs, the upper body in every pose, what he holds, and him fallen.

The `bare` pictures are painted at twice the size, without lines. The others are made of them with
small.py, in the pixels of the world."""
from dataclasses import dataclass, replace
from functools import lru_cache

import numpy as np
from PIL import Image, ImageDraw

import body
import small
import weapons
from colours import BLACK, INK
from kit import CELL, DIRECTIONS, FEET, SIDES, Figure, Lying, drop_specks, on_screen, shifted
from original import STEP, read
from people import Build, Wearer

STEPS = 8
GAITS = ["stand", *(f"walk_{i + 1}" for i in range(STEPS)), "dash"]
STANCES = ["idle", "breathing", "pistol", "long_gun", "strike_1", "strike_2", "strike_3", "hands_forward", "carrying", "hurt"]
# The upper body of somebody who walks with empty hands or with the bar, one for each step of the legs.
SWINGS_ALONG = [f"carry_walk_{i + 1}" for i in range(STEPS)]
SKY = 39
CORNER_VIEW = 1  # the direction the reference is drawn from


# ---- legs -----------------------------------------------------------------------------------------

STRIDE = 30.0
# One foot through the frames: how far ahead it is, how high, and how far its toes point down. It comes
# down on the heel in the first one, carries him through the next three, and swings in the others.
WALK = [
    (STRIDE / 2, 1.0, -0.38), (STRIDE / 4, 0, 0), (0, 0, 0), (-STRIDE / 4, 0.4, 0.14),
    (-STRIDE / 2, 3.0, 0.72), (-STRIDE / 3, 8.0, 0.85), (0, 8.4, 0.35), (STRIDE / 3, 5.0, -0.2),
]
# How the hips move through one step: to the side of the foot that carries, and up. They sink into it
# and rise over it.
HIPS = [(0.2, -1.8), (1.0, -3.0), (1.6, -0.4), (1.0, 0.9)]


# Seen from the side he turns a little towards the one who looks, as everybody in the reference does,
# and stands with one foot ahead, so that chest, face and both legs can be made out.
OPEN = {2: 0.38, 3: 0.12}
APART = {2: 4.0, 3: 1.5}


def feet_of(gait, direction=None):
    if gait == "stand":
        apart = APART.get(direction, 0.0)
        return [(-apart, 0, 0), (apart, 0, 0)]
    if gait == "dash":
        return [(12.0, 1.0, -0.2), (-13.0, 5.5, 0.9)]
    step = int(gait[-1]) - 1
    return [WALK[step], WALK[(step + STEPS // 2) % STEPS]]


def hips_of(gait):
    """How the hips move: forward, to the right, up."""
    if gait == "stand":
        return np.zeros(3)
    if gait == "dash":
        return np.array([4.0, 0, -4.0])
    step = int(gait[-1]) - 1
    side = 1 if step < STEPS // 2 else -1
    aside, up = HIPS[step % len(HIPS)]
    return np.array([0, side * aside, up])


def in_world(at):
    """A place or a way in the painted cell in whole pixels of the world."""
    return [int(np.floor(v / 2 + 0.5)) for v in at[:2]]


def upper_move(direction, gait):
    """The upper body follows the hips one frame late, as something heavy does."""
    if gait.startswith("walk"):
        gait = f"walk_{(int(gait[-1]) - 2) % STEPS + 1}"
    return in_world(on_screen(direction, hips_of(gait)) - on_screen(direction, [0, 0, 0]))


def paint_legs(figure, view, person, hips, feet, bone=body.THIGH, turn=0.0):
    for side, foot, leg, boot in zip((1, -1), feet, (body.RIGHT_LEG, body.LEFT_LEG), (body.RIGHT_BOOT, body.LEFT_BOOT)):
        ahead, lift, tip = foot
        hip = hips + [0, side * 7.0, 29.0]
        ankle = np.array([ahead - 1.5, side * 10.5, 9.0 + lift])
        ankle = body.leg(figure, view, hip, ankle, [1, side * 0.2, 0], leg, person.trousers, bone, person.build.leg)
        body.boot(figure, view, ankle, side * 0.14 + turn, tip, boot)


def bare_legs(person, direction, gait):
    figure = Figure()
    paint_legs(figure, direction, person, hips_of(gait), feet_of(gait, direction), 10.4 if gait == "stand" else body.THIGH, OPEN.get(direction, 0) * 0.6)
    drop_specks(figure)
    return figure


def brought_down(figure):
    cells, depth, part = small.halve(figure.cells, figure.depth, figure.part)
    return small.calm(small.fewer_tones(cells)), depth, part


def legs(person, direction, gait):
    cells, depth, part = brought_down(bare_legs(person, direction, gait))
    painted = small.part_lines(cells, depth, part)
    if direction != CORNER_VIEW or gait != "stand" or not person.is_in_reference:
        return small.outline(painted)
    # The boots are those of the reference. What the jacket, the bag and the hand hide there is
    # painted, for the poses in which they are elsewhere.
    still = still_of(person)
    there = (still >= 0) & ~halved(cut(person, person.upper))
    rows, columns = np.nonzero(there)
    beside = columns[columns < still.shape[1] // 2].min() + 1
    trousers = np.where(np.isin(part, (body.RIGHT_LEG, body.LEFT_LEG)) & (still >= 0), painted, -1)
    trousers[:, :beside] = -1
    # The shadow that the hand and the hem throw on the trousers there goes with them.
    shadow = there & np.isin(still, [BLACK, INK]) & (trousers >= 0)
    shadow &= np.arange(len(still))[:, None] < rows[columns < still.shape[1] // 2].min() + 3
    return small.outline(np.where(there & ~shadow, still, trousers))


# ---- what the reference shows -----------------------------------------------------------------------

_read = {}


def corner_of(person):
    """Where the corner of the figure lies in a cell. The spots of people.py are counted at the usual step."""
    return tuple(foot - round(own * STEP / person.step) for foot, own in zip(FEET, person.feet))


def cell_of(person):
    """The person of the reference standing in a cell."""
    if person.name not in _read:
        drawn = read(person.corner, person.size, person.wears, person.step)
        cell = np.full((CELL, CELL), -1)
        x, y = corner_of(person)
        cell[y : y + drawn.shape[0], x : x + drawn.shape[1]] = drawn
        _read[person.name] = cell
    return _read[person.name]


def halved(mask):
    """Where at least half of what each pixel of the world stands for is in the mask."""
    return mask.reshape(len(mask) // 2, 2, -1, 2).sum((1, 3)) >= 2


@lru_cache(maxsize=None)
def still_of(person):
    """The person of the reference in a cell of the world, read off at once in its pixels and corrected by hand."""
    drawn = read(person.corner, person.size, person.wears, person.step * 2)
    cells = np.full((CELL // 2, CELL // 2), -1)
    x, y = (round((foot - own * STEP / person.step) / 2) for foot, own in zip(FEET, person.feet))
    cells[y : y + drawn.shape[0], x : x + drawn.shape[1]] = drawn
    cells = small.calm(small.edged(small.fewer_tones(cells)))
    return small.set_by_hand(cells, person.name, DIRECTIONS[CORNER_VIEW], "still")


def cut(person, polygon):
    """The pixels of a cell inside a polygon that is given in pixels of the figure."""
    picture = Image.new("1", (CELL, CELL))
    if not polygon:
        return np.array(picture)
    (x, y), larger = corner_of(person), STEP / person.step
    ImageDraw.Draw(picture).polygon([(x + a * larger, y + b * larger) for a, b in polygon], fill=1)
    return np.array(picture)


def original(person):
    """What belongs to the legs in the reference, and what to the upper body."""
    upper = cut(person, person.upper)
    solid = cell_of(person) >= 0
    return solid & ~upper, solid & upper


# ---- the upper body ---------------------------------------------------------------------------------

@dataclass(frozen=True)
class Bearing:
    """How the upper body is held. Hands are where the wrists are: forward, right, up."""

    right: tuple = (1.5, 19.8, 31.5)
    left: tuple = (1.5, -19.8, 31.5)
    shift: tuple = (0, 0, 0)
    turn: float = 0.0
    lean: float = 0.0
    tip: float = 0.0
    look: float = 0.0
    nod: float = 0.12
    breath: float = 0.0
    # Where the hands point, if not along the forearm, and how long the arms are in this view.
    right_way: tuple | None = None
    left_way: tuple | None = None
    reach: tuple = (1.0, 1.0)
    fists: tuple = (False, False)
    elbows: tuple = ((-0.4, 0.6, 0), (-0.4, -0.6, 0))


GUN = 47.0
BEARINGS = {
    "idle": Bearing(),
    "breathing": Bearing(breath=1.0),
    "pistol": Bearing(right=(26, 14, GUN - 3), left=(2, -19.8, 31.5), turn=0.3, right_way=(1, 0, 0), reach=(1.42, 1), fists=(True, False),
                      elbows=((0, 0.6, -0.8), (-0.4, -0.6, 0))),
    "long_gun": Bearing(right=(13.5, 14.5, GUN - 8), left=(25, 9, GUN - 7.5), turn=0.68, lean=0.08, shift=(0, -4, 0), right_way=(0.9, -0.2, 0.4),
                        left_way=(0.45, 0.85, 0.25), reach=(1.3, 1.42), fists=(True, True), elbows=((-0.5, 0.5, -0.9), (0, -0.6, -0.9))),
    "strike_1": Bearing(right=(-3, 18, 69), left=(14, -12, 42), turn=0.45, lean=-0.08, right_way=(0.0, -0.1, 1), reach=(1.2, 1.1),
                        fists=(True, False), elbows=((-0.4, 0.9, 0.1), (0, -0.7, -0.7))),
    "strike_2": Bearing(right=(24, 6, 41), left=(0, -20, 34), turn=-0.25, lean=0.26, shift=(1.5, 0, 0), right_way=(1, -0.1, -0.15),
                        reach=(1.25, 1), fists=(True, False), elbows=((0, 0.7, -0.6), (-0.5, -0.6, 0))),
    "strike_3": Bearing(right=(18, -7, 30), left=(-6, -19, 35), turn=-0.55, lean=0.32, shift=(2, 0, -1), right_way=(0.7, -0.7, -0.3),
                        reach=(1.25, 1), fists=(True, False), elbows=((0.2, 0.7, -0.4), (-0.6, -0.5, 0))),
    "hands_forward": Bearing(right=(21, 8.5, 37), left=(21, -8.5, 37), lean=0.24, shift=(1, 0, 0), reach=(1.2, 1.2), right_way=(1, -0.2, -0.1),
                             left_way=(1, 0.2, -0.1), elbows=((0, 0.7, -0.6), (0, -0.7, -0.6))),
    "carrying": Bearing(right=(17, 11, 34), left=(17, -11, 34), lean=-0.05, reach=(1.08, 1.08), right_way=(1, -0.4, 0.15), left_way=(1, 0.4, 0.15),
                        elbows=((-0.3, 0.7, -0.6), (-0.3, -0.7, -0.6))),
    "hurt": Bearing(right=(9, 19, 40), left=(13, -11, 47), lean=-0.18, turn=-0.25, tip=-0.10, shift=(-3, 0, -1), nod=0.4,
                    elbows=((-0.3, 0.8, -0.4), (0, -0.8, -0.5)), reach=(1.05, 1.05)),
}

for _step, (_ahead, _, _) in enumerate(WALK):
    # A hand goes forward while the foot of its side goes back.
    _right, _left = -_ahead / STRIDE * 2, -WALK[(_step + STEPS // 2) % STEPS][0] / STRIDE * 2
    _wrist = lambda s, side: (1.5 + 10.5 * s, side * (19.8 - 1.6 * max(s, 0)), 31.5 + 1.2 * abs(s) + 1.6 * max(s, 0))
    BEARINGS[SWINGS_ALONG[_step]] = Bearing(right=_wrist(_right, 1), left=_wrist(_left, -1), turn=0.13 * _left, lean=0.06, reach=(1.06, 1.06))


def hold(figure, view, weapon, grip, swing):
    if weapon == "pry_bar":
        return weapons.pry_bar(figure, view, grip, swing)
    return weapons.gun(figure, view, weapon, grip, [1, 0, 0])


SWINGS = {"strike_1": (-0.5, 0.2, 0.84), "strike_2": (0.9, -0.2, -0.38), "strike_3": (0.45, -0.72, -0.5)}
CARRIED = (0.86, 0.05, -0.45)


def shoulders(chest, bearing, build):
    lift = bearing.breath * 0.6
    return [chest.at([0, side * build.shoulder, 51 + lift]) for side in (1, -1)]


def hanging_as_he_is_wide(bearing, build):
    """Hands that hang at the sides hang farther out on a wide man. Hands that hold something stay."""
    def hand(place, fist):
        aside = 0 if fist or abs(place[1]) < 17 else np.sign(place[1]) * (build.shoulder - Build().shoulder)
        return place[0], place[1] + aside, place[2]

    return replace(bearing, right=hand(bearing.right, bearing.fists[0]), left=hand(bearing.left, bearing.fists[1]))


def opened(bearing, turn, arms_too):
    """Turned to his right by an angle. Hands that do nothing go along, the others stay on their work."""
    c, s = np.cos(turn), np.sin(turn)
    around = lambda hand: (hand[0] * c - hand[1] * s, hand[0] * s + hand[1] * c, hand[2])
    hands = {"right": around(bearing.right), "left": around(bearing.left)} if arms_too else {}
    return replace(bearing, turn=bearing.turn + turn, **hands)


def held_up(figure, view, person, stance, bearing=None, from_reference=True):
    """Somebody who holds himself like this, before anything is painted, and how that is."""
    bearing = hanging_as_he_is_wide(bearing or BEARINGS[stance], person.build)
    if not isinstance(view, Lying) and bearing.turn <= 0.2:
        bearing = opened(bearing, OPEN.get(view, 0.0), stance in ("idle", "breathing", *SWINGS_ALONG))
    chest = body.Frame(bearing.shift, bearing.turn, bearing.lean, bearing.tip)
    breath = bearing.breath
    head = body.Head(chest, bearing.look - bearing.turn, bearing.nod, breath)
    under = view == CORNER_VIEW and from_reference and person.is_in_reference
    return Wearer(figure, view, chest, head, breath, under, body.Frame(bearing.shift, 0.0, bearing.lean, bearing.tip) if under else None), bearing


def paint_upper(figure, view, person, stance, bearing=None, from_reference=True):
    """Paints the upper body. Returns where the right hand holds something, and where head and chest are."""
    w, bearing = held_up(figure, view, person, stance, bearing, from_reference)
    chest, head, breath = w.chest, w.head, w.breath
    if w.under:
        person.trunk(w)
        set_in_original(figure, person, chest, head)
    else:
        person.dress(w)
    spots = {"head": on_screen(view, *head.at([0, 0, 0])), "chest": on_screen(view, chest.at([8, 0, 40]))}

    grip = None
    for index, side in enumerate((1, -1)):
        shoulder = shoulders(chest, bearing, person.build)[index]
        target = np.array([bearing.right, bearing.left][index], float)
        lengths = body.UPPER_ARM * bearing.reach[index], body.FOREARM * bearing.reach[index]
        elbow, wrist = body.bend(shoulder, target, bearing.elbows[index], *lengths)
        arm, hand = (body.RIGHT_ARM, body.RIGHT_HAND) if side > 0 else (body.LEFT_ARM, body.LEFT_HAND)
        body.sleeve(figure, view, shoulder, elbow, wrist, arm, person.sleeves, side > 0)
        way = [bearing.right_way, bearing.left_way][index]
        way = body.unit(way if way is not None else wrist - elbow + np.array([1.0, 0, 0]))
        fist = bearing.fists[index]
        body.mitten(figure, view, wrist, way, hand, fist, None if fist else [1, -side * 0.3, 0], nearer=4.0 if fist else -1.0, ramp=person.gloves, size=person.build.hand)
        if side > 0:
            grip = wrist + way * 4.6
    person.over_arms(w)
    return grip, spots


def neck(top, collar):
    """What moves with the shoulders: the collar, and the lower half of the head, which fills the gap when
    the head moves farther than they do. Its upper half would stick out behind it."""
    rows = np.nonzero(top.any(1))[0]
    return collar | top & (np.arange(len(top))[:, None] > (rows[0] + rows[-1]) / 2)


def moved(array, dx, dy, empty):
    return shifted(array, -dx, -dy, empty)


def set_in_original(figure, person, chest, head):
    """Lays the head, the fur and the chest of the reference on the painted coat, moved as he moves."""
    cells = cell_of(person)
    solid = cells >= 0
    arms = cut(person, person.near_arm) | cut(person, person.far_arm)
    upper = cut(person, person.upper)
    # The dark line between the arm and the chest belongs to the arm.
    edge = arms.copy()
    for _ in range(2):
        for dx, dy in SIDES:
            edge |= shifted(edge, dx, dy, False) & np.isin(cells, [BLACK, INK])
    arms |= edge & ~cut(person, person.hip)
    # So does the line around the whole man: the painted figure gets one of its own.
    border = np.zeros_like(solid)
    for dx, dy in SIDES:
        border |= solid & ~shifted(solid, dx, dy, False)
    solid = solid & ~border
    top, collar = cut(person, person.head), cut(person, person.collar)
    still = body.Frame()
    spots = {"chest": [8, 0, 40], "collar": [4, 0, 56]}
    by = {name: on_screen(CORNER_VIEW, chest.at(spot)) - on_screen(CORNER_VIEW, still.at(spot)) for name, spot in spots.items()}
    by["head"] = on_screen(CORNER_VIEW, *head.at([0, 0, 0])) - on_screen(CORNER_VIEW, *body.Head(still, nod=0.12).at([0, 0, 0]))
    by["collar"] = by["head"] * 0.7 + by["collar"] * 0.3
    for name, mask, depth in (
        ("chest", solid & upper & ~arms & ~top & ~collar, 6.0),
        ("collar", solid & neck(top, collar), 38.0),
        # The head turns on its own, over what is painted under it.
        ("head", solid & top, 46.0),
    ):
        dx, dy = (int(np.floor(v + 0.5)) for v in by[name][:2])
        here = moved(mask, dx, dy, False)
        base = moved(cells, dx, dy, -1)
        figure.cells[here] = base[here]
        # One piece with the painted chest: its lines are drawn already.
        figure.part[here] = body.TORSO
        lowest = -1e9 if name == "chest" else depth
        painted = figure.depth[here]
        figure.depth[here] = np.maximum(np.where(painted < -1e8, depth, painted), lowest)


@lru_cache(maxsize=2)
def bare_upper(person, direction, stance):
    """The upper body, where the right hand is, and where head and chest are."""
    figure = Figure()
    return figure, *paint_upper(figure, direction, person, stance)


def armed(person, direction, stance, weapon):
    """The same with something in the hand, and where the end of that is."""
    bare, grip, _ = bare_upper(person, direction, stance)
    figure = Figure(bare.cells.copy(), bare.depth.copy(), bare.part.copy())
    return figure, hold(figure, direction, weapon, grip, SWINGS.get(stance, CARRIED))


ARMS = (body.RIGHT_ARM, body.LEFT_ARM, body.RIGHT_HAND, body.LEFT_HAND, body.WEAPON)
# What nothing of the still picture or the marks set by hand may cover.
OVER = (*ARMS, body.WORN)


def set_in_still(cells, person, free, moves):
    """Lays the head, the fur and the chest of the still picture where those of the reference were painted."""
    still = still_of(person)
    solid = still >= 0
    for dx, dy in SIDES:
        solid &= shifted(still >= 0, dx, dy, False)
    arms, upper = halved(cut(person, person.near_arm) | cut(person, person.far_arm)), halved(cut(person, person.upper))
    edge = arms.copy()
    for dx, dy in SIDES:
        edge |= shifted(arms, dx, dy, False) & np.isin(still, [BLACK, INK])
    arms |= edge & ~halved(cut(person, person.hip))
    top, collar = halved(cut(person, person.head)), halved(cut(person, person.collar))
    for along, mask in (("chest", upper & ~arms & ~top & ~collar), ("collar", neck(top, collar)), ("head", top)):
        here = moved(mask & solid, *moves[along], False) & free
        cells = np.where(here, moved(still, *moves[along], -1), cells)
    return cells


RISES = 41


def breathes_in(cells):
    """Everything above the waist goes up by one pixel."""
    return np.concatenate([cells[1:RISES], cells[RISES - 1 :]])


@lru_cache(maxsize=2)
def tidy_upper(person, direction, stance):
    bare = bare_upper(person, direction, stance)[0]
    figure = Figure(bare.cells.copy(), bare.depth.copy(), bare.part.copy())
    drop_specks(figure)
    return figure


def upper(person, direction, stance, weapon=None, wear=None):
    """The upper body in the pixels of the world, where its right hand is and where the weapon ends. `wear`
    paints something over it."""
    if stance == "breathing":
        cells, grip, tip = upper(person, direction, "idle", weapon, wear)
        return breathes_in(cells), grip, tip
    bare, grip, spots = bare_upper(person, direction, stance)
    tip = None
    if weapon:
        figure, tip = armed(person, direction, stance, weapon)
        drop_specks(figure)
    else:
        bare = tidy_upper(person, direction, stance)
        figure = Figure(bare.cells.copy(), bare.depth.copy(), bare.part.copy())
    if wear:
        wear(held_up(figure, direction, person, stance)[0])
    cells, depth, part = brought_down(figure)
    before = bare_upper_spots(person, direction)
    moves = {along: spots[along] - before[along] for along in ("head", "chest")}
    moves["collar"] = 0.7 * moves["head"] + 0.3 * moves["chest"]
    moves = {along: in_world(by) for along, by in moves.items()}
    free = ~np.isin(part, OVER)
    if direction == CORNER_VIEW and person.is_in_reference:
        cells = set_in_still(cells, person, free, moves)
    done = np.zeros_like(free)
    for along in ("chest", "head"):
        cells = small.set_by_hand(cells, person.name, DIRECTIONS[direction], along, moves[along], free, done)
    if weapon in small.LETTERS:
        at = in_world(weapons.on_the_grid(direction, weapon, grip))
        cells = small.set_by_hand(cells, weapon, DIRECTIONS[direction], "held", at, part == body.WEAPON)
    part = np.where((cells >= 0) & (part < 0), body.HEAD, part)
    cells = small.outline(small.part_lines(cells, depth, part, done & free, OVER), SKY)
    if direction == CORNER_VIEW and stance == "idle" and person.arms_as_painted and person.is_in_reference:
        # Standing at ease is the reference itself.
        there = np.where(halved(cut(person, person.upper)), still_of(person), -1)
        held = np.isin(part, (body.WEAPON, body.WORN))
        ring = np.zeros_like(held)
        for dx, dy in SIDES:
            beside = shifted(held, dx, dy, False) & ~held
            # What is worn has a line only where it lies in front.
            ring |= beside & ((shifted(part, dx, dy, -1) == body.WEAPON) | (shifted(depth, dx, dy, -1e9) > depth))
        cells = np.where(held, cells, np.where(ring, BLACK, there))
    return cells, in_world(on_screen(direction, grip)), None if tip is None else in_world(tip)


@lru_cache(maxsize=None)
def bare_upper_spots(person, direction):
    """Where head and chest are while he stands at ease, which is how the corrections are drawn."""
    return bare_upper(person, direction, "idle")[2]


# Lying on his back where he fell, the head to the upper left.
FALLEN = Lying(axes=((0, 0, 1), (0.05, 1, 0), (-1, 0.05, 0)), origin=(30, -2, 13))
LIMP = Bearing(right=(-4, 28, 40), left=(-3, -24, 58), reach=(1.1, 1.1), nod=0.0, elbows=((0, 0.3, -1), (0, -0.3, -1)))


def bare_fallen(person):
    figure = Figure()
    paint_legs(figure, FALLEN, person, np.zeros(3), [(-3.0, 0, 0.3), (-2.0, 3, 0.2)])
    paint_upper(figure, FALLEN, person, "idle", bearing=LIMP, from_reference=False)
    drop_specks(figure)
    return figure


def fallen(person, wear=None):
    figure = bare_fallen(person)
    if wear:
        wear(held_up(figure, FALLEN, person, "idle", LIMP, False)[0])
    cells, depth, part = brought_down(figure)
    cells = small.set_by_hand(cells, person.name, "lying", "still")
    return small.outline(small.part_lines(cells, depth, np.where((cells >= 0) & (part < 0), body.HEAD, part)))
