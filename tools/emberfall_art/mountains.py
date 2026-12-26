"""The mountains and the camp of the bandits, put together from the renders of `crags.py`."""

import numpy as np

from cave import enlarged, shade_foot
from core import paste, shift
from kit import Kit, Thing, Yard
from palettes import LAND, TOWN
from plans_mountains import MOUNTAINS as PLAN
from village import cells, grounds, meadow

GROUND = {
    ".": "open", "*": "open", ",": "open", "i": "tall",
    "-": "path", "S": "path", "=": "path", "J": "path",
}
# Things on one cell, or on several of the same letter: the render, and its size in cells.
PLACES = {
    "B": ("boulder", 1, 1), "b": ("boulder_snowy", 1, 1), "g": ("grave", 1, 1), "s": ("sign", 1, 1),
    "C": ("crate", 1, 1), "l": ("barrel", 1, 1), "q": ("strongbox", 1, 1), "k": ("table", 2, 1),
    "f": ("firepit", 2, 2), "o": ("log", 3, 1), "T": ("tent", 3, 2), "L": ("lookout", 3, 2),
    "h": ("hut", 4, 2), "M": ("pavilion", 6, 3),
}
IN_LAND = ("boulder", "fir", "fir_snowy", "peak", "tuft", "scarp", "flight", "fall")
# Snow has no colours of the earth, or its shades would be brown.
SNOWY = "g0 g1 g2 g3 t0 t1 w1 w2 w3 fw"
CLIFF = "%SWJ"
FOLDED = ("pavilion", "hut", "lookout")


def tiers(letters):
    """For each cell of a cliff which of its two rows it is, or -1."""
    rock = np.isin(PLAN, list(letters))
    out = np.full(PLAN.shape, -1)
    for y, x in np.argwhere(rock):
        out[y, x] = (out[y - 1, x] + 1) % 2 if rock[y - 1, x] else 0
    return out


def lay_cliffs(kit, picture):
    """Cliffs two cells high, with the steps and the waterfalls in them."""
    scarp, flight, fall = kit.piece("scarp"), kit.piece("flight"), kit.piece("fall")
    part = tiers(CLIFF)
    for y, x in np.argwhere(part >= 0):
        source, side = scarp, x % 2
        if PLAN[y, x] in "SW":
            source, side = {"S": flight, "W": fall}[PLAN[y, x]], int(PLAN[y, x - 1] == PLAN[y, x])
        top = part[y, x] * 16
        picture[y * 16 : y * 16 + 16, x * 16 : x * 16 + 16] = source[top : top + 16, side * 16 : side * 16 + 16]
    for x, y in cells(PLAN, "W"):
        if part[y, x] == 1:
            side = int(PLAN[y, x - 1] == "W") * 16
            paste(picture, fall[32:, side : side + 16], x * 16, y * 16 + 16)


def paint_ground(kit):
    """The land of all levels, the cliffs between them, and the bridge."""
    picture = meadow(kit, "mountains", PLAN)
    for x, y in cells(PLAN, "."):
        if (x * 7 + y * 11) % 16 < 4:
            paste(picture, kit.piece("tuft"), x * 16, y * 16)
    lay_cliffs(kit, picture)
    cliff = enlarged(np.isin(PLAN, list("%J")))
    shade_foot(kit, picture, ~cliff & ~enlarged(np.isin(PLAN, list("SW#^"))))
    lay_bridge(kit, picture)
    return picture


def lay_bridge(kit, picture):
    """Planks over the gorge, two cells wide, and their shadow on what is below."""
    planks = kit.piece("span", TOWN)[16:32, 4:36]
    deck = np.isin(PLAN, ["J", "="])
    kit.dots.darken(picture, shift(enlarged(deck), 5, 0) & ~enlarged(deck) & ~enlarged(np.isin(PLAN, list("-#"))))
    for y, x in np.argwhere(deck):
        if not deck[y, x - 1]:
            paste(picture, planks, x * 16, y * 16)


def run_of(kit, name, wide):
    """A thing of four cells made as long as it has to be: its middle is the same cell."""
    whole = kit.thing(name)
    left = whole.at[0] - 32

    def longer(picture):
        middle = picture[:, left + 16 : left + 32]
        return np.hstack([picture[:, : left + 16], *[middle] * (wide - 2), picture[:, left + 48 :]])

    return Thing(longer(whole.dots), longer(whole.shadow), (left, whole.at[1]))


def add_palisade(yard):
    """The stakes, and a post on each side of the gate in them."""
    y = cells(PLAN, "P")[0][1]
    row = PLAN[y] == "P"
    starts = [x for x in range(1, len(row)) if row[x] and not row[x - 1]]
    for x in starts:
        wide = next(n for n in range(1, len(row)) if not row[x + n])
        yard.add(run_of(yard.kit, "stakes", wide), x * 16, y * 16 + 13)
    gate = [x for x in range(starts[0], starts[-1]) if not row[x]]
    for x in (gate[0] * 16 - 4, gate[-1] * 16 + 20):
        yard.add("gatepost", x, y * 16 + 14)


def add_peaks(yard):
    """A peak on every second cell. Peaks of more than one kind would take many more tiles,
    as they lie over each other."""
    for x, y in cells(PLAN, "^"):
        if (x + y) % 2 == 0:
            yard.add(yard.kit.thing("peak", shadow=False), x * 16 + 8, y * 16 + 16)


def add_firs(yard):
    """Firs on every second cell of a wood, and on each that stands alone. Their shadows would
    make many more tiles."""
    for letter, name in (("A", "fir"), ("a", "fir_snowy")):
        woods = np.pad(PLAN == letter, 1)
        for x, y in cells(PLAN, letter):
            alone = not (woods[y + 1, x] or woods[y + 1, x + 2])
            if alone or (x + y) % 2 == 0:
                yard.add(yard.kit.thing(name, shadow=False), x * 16 + 8, y * 16 + 14)


def folded(kit, name):
    """A thing whose right half is its left one again, which takes half the tiles."""
    whole = kit.thing(name, shadow=False)
    dots, middle = whole.dots.copy(), whole.at[0]
    dots[:, middle : 2 * middle] = dots[:, :middle][:, ::-1]
    dots[:, 2 * middle :] = 0
    return Thing(dots, None, whole.at)


def add_places(yard):
    """Everything that has a letter of its own."""
    for letter, (name, wide, deep) in PLACES.items():
        for x, y in cells(PLAN, letter):
            if PLAN[y, x - 1] != letter and PLAN[y - 1, x] != letter:
                thing = folded(yard.kit, name) if name in FOLDED else name
                yard.add(thing, x * 16 + wide * 8, (y + deep) * 16 - 2)


def close_hidden(ground, things):
    """Closes the open cells whose people would be for the most part behind something."""
    hidden = np.zeros((PLAN.shape[0] * 16, PLAN.shape[1] * 16), np.int32)
    for foot, _, x, _, thing in things:
        paste(hidden, thing.dots, x - thing.at[0], foot - thing.at[1])
    for y, x in np.ndindex(PLAN.shape):
        if ground[y][x] in ("open", "tall") and (hidden[y * 16 : y * 16 + 16, x * 16 : x * 16 + 16] > 0).mean() > 0.72:
            ground[y][x] = "closed"


def paint():
    """The stage of the mountains, and what each cell is."""
    kit = Kit(TOWN)
    for name in IN_LAND:
        kit.piece(name, SNOWY if name == "fir_snowy" else LAND)
    kit.piece("boulder_snowy", LAND)
    yard = Yard(kit, paint_ground(kit))
    add_peaks(yard)
    add_firs(yard)
    add_places(yard)
    add_palisade(yard)
    for x, y in cells(PLAN, "J"):
        if PLAN[y, x - 1] != "J" and PLAN[y - 1, x] == "-":
            yard.add("mooring", x * 16 + 16, y * 16 + 4)
        if PLAN[y, x - 1] != "J" and PLAN[y + 1, x] == "-":
            yard.add("mooring", x * 16 + 16, y * 16 + 18)
    ground = grounds(PLAN, GROUND)
    close_hidden(ground, yard.things)
    return yard.show(), ground
