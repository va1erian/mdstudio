"""The inside of the king's castle, put together from the renders of `keep.py`."""

import numpy as np

from core import ids, paste, shift, tiled
from kit import Kit, Thing, Yard
from palettes import HALL, ROOM
from plans_castle import CASTLE as PLAN
from village import cells, grounds

GROUND = {"_": "open", "t": "open", "d": "open", "D": "door"}
STONES = "ink s1 s2 s3 s4"
CLOTH = STONES + " gold tan claret red"
# What the colours of this place are in a shadow.
SHADES = {"s4": "s3", "s3": "s2", "s2": "s1", "red": "claret", "gold": "tan", "tan": "brown"}
# The things of wood, which do not have the colours of the hall.
WOODEN = ("bookcase", "long_table", "globe", "cold_hearth", "armour", "weapons", "bed", "barrel", "crate", "bread",
          "jar", "book", "potion", "window")
# The parts of the picture of a wall: its crown, the courses that repeat, and its foot.
CROWN, COURSES, FOOT = slice(0, 24), slice(24, 40), slice(40, 48)

# What hangs on the walls: its name, the column of its middle in pixels, the row where
# the wall ends, and how far up it hangs.
ON_WALLS = [
    ("hanging", 232, 5, 2),
    *[("tall_window", 232 + side * x, 5, 4) for x in (56, 104) for side in (-1, 1)],
    *[("banner", 232 + side * x, 5, 7) for x in (80, 126) for side in (-1, 1)],
    *[("portrait", 232 + side * 72, 16, 0) for side in (-1, 1)],
    ("sconce", 200, 16, 0), ("sconce", 264, 16, 0), ("sconce", 120, 16, 0),
    ("window", 64, 24, 2), ("weapons", 392, 24, -2), ("sconce", 344, 16, 0), ("sconce", 440, 16, 0),
]
# What stands before a wall, with its foot where the floor begins.
ALONG_WALLS = [("bookcase", 40, 16), ("bookcase", 88, 16), ("cold_hearth", 392, 16)]
# What lies on tables: the column and the row of its cell.
ON_TABLES = [("book", 3, 18), ("book", 5, 18), ("jar", 4, 18), ("bread", 23, 18), ("jar", 24, 18), ("bread", 26, 18)]
TABLE_HIGH = 15
# Where the light of the windows falls: the column of the left edge, and the row.
LIGHT_ROWS, LIGHT_WIDE = (90, 122), 20


def enlarged(mask, size=16):
    """Cells as pixels."""
    return np.repeat(np.repeat(mask, size, 0), size, 1)


def lay_floor(kit, picture):
    """Slabs everywhere, lighter where the light of a window falls."""
    height, width = picture.shape
    picture[:] = tiled(kit.piece("flags", STONES, dither=0.02)[32:64, 32:64], width, height)
    lit = tiled(kit.piece("flags_lit", STONES, dither=0.02)[32:64, 32:64], width, height)
    first, last = LIGHT_ROWS
    for name, middle, _, _ in ON_WALLS:
        if name != "tall_window":
            continue
        for y in range(first, last):
            # The light goes to the south-east, as all shadows do.
            left = middle - LIGHT_WIDE // 2 + (y - first) // 2 + 4
            picture[y, left : left + LIGHT_WIDE] = lit[y, left : left + LIGHT_WIDE]


def lay_walls(kit, picture):
    """Walls of three or four cells with a crown of lighter stones. Their courses go on
    as often as it needs."""
    wall = kit.piece("ashlar", STONES, dither=0.02)
    for y, x in np.argwhere(PLAN == "%"):
        if PLAN[y - 1, x] == "%":
            continue
        high = next(n for n in range(1, 9) if PLAN[y + n, x] != "%")
        face = np.vstack([wall[CROWN], *[wall[COURSES]] * (high - 2), wall[FOOT]])
        side = x % 2 * 16
        paste(picture, face[:, side : side + 16], x * 16, y * 16)


def lay_tops(kit, picture, ink):
    """The walls that go north are seen from above: a row of stones on both sides of
    the dark."""
    stones = kit.piece("coping", STONES)[8:16, 8:16]
    void = np.pad(np.repeat(np.repeat(PLAN == "@", 2, 0), 2, 1), 1, constant_values=True)
    for y, x in np.argwhere(void[1:-1, 1:-1]):
        inside = void[y : y + 3, x : x + 3].all()
        picture[y * 8 : y * 8 + 8, x * 8 : x * 8 + 8] = ink if inside else stones


def lay_dais(kit, picture):
    """The dais with its steps on three sides, and the carpet that goes up to the throne."""
    left, top = np.array(cells(PLAN, "d")).min(0) * 16
    wide = (np.array(cells(PLAN, "d")).max(0)[0] + 1) * 16 - left
    plain, covered = kit.piece("dais", STONES), kit.piece("dais_carpet", CLOTH)
    middle = plain[:, 32:48]
    across = np.hstack([plain[:, :16], *[middle] * (wide // 16 - 2), plain[:, 64:]])
    across[:, wide // 2 - 24 : wide // 2 + 24] = covered[:, 16:64]
    paste(picture, across[16:], left, top)


def lay_carpet(kit, picture):
    """The carpet from the door to the dais."""
    columns = np.nonzero(PLAN[-1] == "D")[0]
    first = next(y for y in range(len(PLAN)) if PLAN[y, columns[0]] == "t" and PLAN[y, columns[0] - 1] != "d")
    strip = tiled(kit.piece("runner", HALL)[24:40], 48, (len(PLAN) - first) * 16)
    paste(picture, strip, columns[0] * 16, first * 16)


def shade_foot(kit, picture):
    """The floor below a wall and on the right of one lies in the shade."""
    floor = enlarged(~np.isin(PLAN, ["@", "%"]))
    beside = np.zeros(floor.shape, bool)
    for along, down in [(0, n) for n in range(1, 6)] + [(n, 0) for n in range(1, 4)]:
        beside |= shift(~floor, along, down)
    kit.dots.darken(picture, beside & floor)


def paint_ground(kit):
    """Everything that nobody can be behind."""
    ink = kit.dots.add(ids("ink").reshape(1, 1), np.zeros((1, 1, 3)))[0, 0]
    picture = np.zeros((PLAN.shape[0] * 16, PLAN.shape[1] * 16), np.int32)
    lay_floor(kit, picture)
    lay_carpet(kit, picture)
    lay_dais(kit, picture)
    lay_walls(kit, picture)
    lay_tops(kit, picture, ink)
    shade_foot(kit, picture)
    return picture


def furnish(yard):
    """Everything on the walls and in the rooms."""
    for name, x, row, up in ON_WALLS:
        yard.add(yard.kit.thing(name, shadow=False), x, row * 16, up)
    for name, x, row in ALONG_WALLS:
        yard.add(name, x, row * 16)
    for letter, name, foot in (("I", "pillar", 14), ("L", "candelabra", 13), ("G", "globe", 13), ("M", "armour", 13),
                               ("l", "barrel", 13)):
        for x, y in cells(PLAN, letter):
            yard.add(name, x * 16 + 8, y * 16 + foot)
    x, y = cells(PLAN, "H")[-2]
    yard.add("throne", x * 16 + 8, y * 16 + 12)
    for x, y in cells(PLAN, "b"):
        if PLAN[y - 1, x] != "b" and PLAN[y, x - 1] != "b":
            yard.add("bed", x * 16 + 16, y * 16 + 31)
    for x, y in cells(PLAN, "c"):
        if PLAN[y, x - 1] != "c":
            wide = next(n for n in range(1, 9) if PLAN[y, x + n] != "c")
            yard.add(table(yard.kit, wide), x * 16, y * 16 + 15)
    for name, x, y in ON_TABLES:
        yard.add(name, x * 16 + 8, y * 16 + 15, TABLE_HIGH)


def table(kit, cells_wide):
    """A table whose cells between its ends are the same."""
    whole = kit.thing("long_table")

    def longer(picture):
        return np.hstack([picture[:, 4:20], *[picture[:, 20:36]] * (cells_wide - 2), picture[:, 36:]])

    return Thing(longer(whole.dots), longer(whole.shadow), (0, whole.at[1]))


def add_arch(yard):
    """The arch between the hall and the throne room, under which one walks."""
    way = [(x, y) for x, y in cells(PLAN, "t") if PLAN[y, x - 1] == "%"]
    x, y = way[-1]
    # Its left half twice: a mirrored tile costs a console nothing.
    yard.kit.replace("arch", lambda whole: np.hstack([whole[:, :32], whole[:, 31::-1]]))
    yard.add(yard.kit.thing("arch", shadow=False), x * 16 + 24, y * 16 + 16)


def paint():
    """The stage of the castle, and what each cell is."""
    kit = Kit(HALL, shades=SHADES)
    for name in WOODEN:
        kit.piece(name, ROOM)
    yard = Yard(kit, paint_ground(kit))
    furnish(yard)
    add_arch(yard)
    return yard.show(), grounds(PLAN, GROUND)
