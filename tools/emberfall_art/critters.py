"""More monsters of the open land and the caves, for Blender's Python: see `beasts.py`."""

import math

from beasts import eyes, fangs
from rig import ball, group, limb, rod


def spider_leg(side, along, reach, high):
    """A leg with a knee above the body, and a thin point on the ground."""
    root = (side * 4.0, along * 0.35, 10.0)
    knee = (side * (9.0 + reach * 0.35), along * 0.75, high)
    foot = (side * (12.0 + reach), along * 1.25, 0.6)
    limb("web", root, knee, 1.4)
    ball("night", (1.9, 1.9, 1.9), knee)
    rod("web", knee, foot, 1.5, 0.5)


def spider():
    """A spider as large as a dog, with bright marks on its back."""
    # No green: with it the packer finds no palettes for all stages.
    ball("web", (13.0, 13.0, 12.0), (0, -11.0, 18.4))
    for up, front, wide in ((29.4, -8.4, 4.2), (25.8, -1.6, 5.6), (20.0, 1.2, 4.2)):
        ball("glare", (wide, 2.6, 2.4), (0, front, up))
    for along, reach, high in ((13, 4, 17), (5, 9, 20), (-6, 9, 20), (-15, 5, 18)):
        for side in (-1, 1):
            spider_leg(side, along, reach, high)
    with group((0, 2, 0)):
        ball("web", (8.6, 8.0, 7.6), (0, 6.0, 12.6))
        eyes(3.6, 13.0, 14.4, 1.05)
        for side in (-1, 1):
            ball("glare", (1.3, 0.9, 1.3), (side * 7.0, 10.4, 17.0))
            ball("night", (2.4, 2.4, 2.6), (side * 2.8, 13.2, 8.4))
        fangs([(side * 2.9, 14.6, 8.0) for side in (-1, 1)], 5.4, 1.5)


def boar():
    """A boar that has never stepped aside: mostly shoulders, with tusks."""
    ball("mane", (10.0, 15.0, 10.4), (0, -7.0, 17.0))
    ball("mane", (11.4, 11.0, 12.4), (0, 5.0, 19.4))
    for side in (-1, 1):
        for front, lean in ((8.0, 1.0), (-14.0, -1.0)):
            limb("mane", (side * 5.8, front, 10.0), (side * 6.2, front + lean, 4.0), 3.2)
            ball("fur", (3.4, 3.8, 2.2), (side * 6.2, front + lean + 0.8, 1.9))
    # Bristles from the brow to the tail, which is thin and has a tuft.
    for step in range(8):
        front = 9.0 - step * 3.9
        high = 30.0 - abs(step - 2.4) * 1.1
        rod("fur", (0, front, high - 3.0), (0, front - 4.6, high + 6.0), 3.6, 0.3)
    limb("mane", (0, -21.0, 21.0), (0, -25.0, 26.0), 1.2)
    ball("fur", (2.0, 2.0, 2.6), (0, -25.6, 27.6))
    with group((0, 4, 0)):
        boar_head()


def boar_head():
    ball("mane", (9.6, 9.6, 9.6), (0, 12.0, 17.6))
    rod("mane", (0, 14.0, 15.6), (0, 26.0, 12.6), 7.4, 5.2)
    # The nose is flat, with two holes.
    rod("fur", (0, 25.0, 12.8), (0, 27.4, 12.2), 5.6, 5.2)
    for side in (-1, 1):
        ball("eye", (1.3, 1.0, 1.8), (side * 2.1, 27.8, 12.6))
        rod("mane", (side * 6.0, 9.0, 24.0), (side * 10.6, 6.0, 32.0), 3.6, 0.5)
        tusk(side)
    eyes(4.9, 20.0, 21.4, 1.0)


def tusk(side):
    """A tooth that comes out of the jaw and turns up."""
    last = (side * 4.6, 21.6, 9.0)
    for step in range(1, 5):
        turn = math.radians(step * 26)
        after = (side * (4.6 + 4.6 * math.sin(turn)), 22.0 + step * 0.7, 9.0 + 9.0 * (1 - math.cos(turn)))
        rod("fang", last, after, 2.0 - step * 0.32, 1.8 - step * 0.36)
        last = after


BODIES = {make.__name__: make for make in (spider, boar)}
