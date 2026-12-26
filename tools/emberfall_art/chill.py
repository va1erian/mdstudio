"""The beasts of the Frostmark, for Blender's Python: see `beasts.py`."""

import math

from beasts import eyes, fangs
from rig import ball, block, group, limb, rod


def shade():
    """A cold ghost: a torn cloak around nothing, and one pale hand."""
    with group((0, 0, -4)):
        # The cloak gets narrow below and ends in rags above the ground.
        for step in range(9):
            part = step / 8
            wide = 5.0 + 10.4 * math.sin(part * math.pi * 0.62) ** 1.2
            ball("night", (wide, wide * 0.72, 5.0), (3.4 * math.sin((1 - part) * 3.6), -6.0 * (1 - part), 8 + part * 25))
        for side, front, long in ((-8.5, 3, 11), (-3, 7, 14), (4, 6, 10), (9, 1, 13), (0, -6, 13)):
            rod("night", (side, front * 0.8, 17), (side * 0.66 + 2, front * 0.4 - 4, 17 - long), 4.4, 0.3)
        for side in (-1, 1):
            ball("night", (6.6, 6.6, 5.6), (side * 10.2, 0, 32))
            rod("night", (side * 12.0, -1, 33), (side * 15.6, -4, 36.6), 4.2, 0.4)
        # Nothing is in the hood but two eyes.
        ball("night", (11.6, 10.6, 11.8), (0, 0.4, 41))
        rod("night", (0, -4, 48), (0, -13, 55), 6.4, 0.5)
        ball("eye", (7.8, 5.0, 8.4), (0, 7.4, 39.6))
        for side in (-1, 1):
            ball("fang", (2.3, 1.2, 2.9), (side * 3.6, 12.6, 40.4))
            block("eye", (5.6, 1.6, 1.8), (side * 3.8, 13.2, 43.8), (0, side * -26, 0), 0.4)
        limb("night", (-10.4, 3, 30), (-14.0, 9.0, 21.0), 3.9)
        rod("web", (-13.6, 8.4, 22), (-14.6, 11.0, 16.4), 4.8, 5.8)
        # The other sleeve is held out to the right.
        limb("night", (10.4, 3, 30), (13.4, 12.0, 27.4), 3.9)
        rod("web", (12.4, 11.0, 27.6), (13.4, 15.4, 27.6), 5.0, 5.8)
        hand((13.8, 19.4, 31.4))


def hand(at):
    """A hand with long fingers, held out."""
    side, front, up = at
    ball("pale", (4.4, 3.4, 4.6), at)
    for turn in (-46, -16, 12, 40):
        slant = math.radians(turn)
        knee = (side + 6.6 * math.sin(slant), front + 3.4, up + 6.4 * math.cos(slant))
        limb("pale", (side + 2.8 * math.sin(slant), front + 1.4, up + 2.6 * math.cos(slant)), knee, 1.45)
        rod("pale", knee, (knee[0] + 1.6 * math.sin(slant), knee[1] + 5.0, knee[2] + 1.6), 1.4, 0.5)
    limb("pale", (side + 3.2, front + 1.0, up - 1.0), (side + 7.4, front + 3.6, up + 0.4), 1.4)


def tufts(places, long, thick):
    """Hair that stands out: from places, down and to the outside."""
    for side, front, up in places:
        rod("rime", (side, front, up), (side * 1.24, front * 1.2, up - long), thick, 0.3)


def yeti():
    """A hill of white hair with a dark face, horns and fists."""
    for side in (-1, 1):
        ball("rime", (7.6, 8.6, 9.0), (side * 9.0, 0, 9.0))
        ball("mane", (7.0, 9.6, 3.8), (side * 9.6, 4.0, 3.6))
        for toe in (-3.8, 0, 3.8):
            ball("fang", (1.5, 2.2, 1.5), (side * 9.6 + toe, 13.0, 2.4))
    ball("rime", (17.4, 13.4, 16.4), (0, -1, 24.0))
    ball("rime", (19.4, 13.4, 11.0), (0, -1.4, 34.0))
    ball("fur", (10.0, 4.0, 10.0), (0, 10.0, 22.6))
    tufts([(side * wide, front, up) for side in (-1, 1) for wide, front, up in (
        (14.4, 6, 20), (10.0, 10, 15), (4.0, 12, 13.4), (16.6, 0, 26))], 8.0, 4.0)
    # One fist is raised, the other one hangs down to the ground.
    limb("rime", (-18.0, 0, 37.0), (-24.4, 6.6, 26.6), 6.6)
    limb("rime", (-24.4, 6.6, 26.6), (-23.0, 14.0, 17.0), 6.2)
    limb("rime", (18.0, 0, 37.0), (26.0, 4.0, 42.6), 6.6)
    limb("rime", (26.0, 4.0, 42.6), (24.0, 12.0, 49.0), 6.0)
    for side, front, up, way in ((-22.6, 17.0, 12.0, -1), (23.6, 14.4, 52.6, 1)):
        ball("mane", (6.4, 6.4, 6.0), (side, front, up))
        for finger in (-4.0, 0.0, 4.0):
            rod("fang", (side + finger, front + 4.6, up + way * 1.6), (side + finger, front + 9.0, up + way * 5.4), 1.6, 0.2)
    tufts([(side * wide, front, up) for side in (-1, 1) for wide, front, up in ((19.4, 6, 33), (23.4, 0, 28))], 7.0, 3.6)
    with group((0, 5, 0)):
        yeti_head()


def yeti_head():
    ball("rime", (12.6, 10.6, 11.4), (0, 1.0, 45.4))
    for side in (-1, 1):
        rod("rime", (side * 9.4, 2, 42), (side * 15.6, 0, 35.4), 5.0, 0.4)
        # Horns, first to the side and then up.
        limb("mane", (side * 9.6, 0, 51.0), (side * 15.0, 0, 53.4), 2.9)
        rod("mane", (side * 15.0, 0, 53.4), (side * 16.8, 1.0, 61.6), 2.9, 0.3)
    ball("fur", (9.4, 5.0, 8.4), (0, 8.4, 43.4))
    ball("mane", (9.6, 4.0, 2.4), (0, 11.0, 49.4))
    eyes(4.3, 12.8, 45.6, 1.05)
    ball("mane", (2.4, 1.6, 1.6), (0, 14.0, 42.6))
    ball("eye", (6.4, 2.8, 3.4), (0, 11.6, 38.0))
    fangs(((-4.0, 14.2, 40.4), (4.0, 14.2, 40.4)), 3.6, 1.3)
    for side in (-1, 1):
        rod("fang", (side * 2.2, 14.0, 35.4), (side * 2.4, 14.2, 38.6), 1.2, 0.3)
    tufts([(side * 5.0, 9.0, 36.6) for side in (-1, 1)] + [(0, 10.0, 35.6)], 7.0, 3.6)


BODIES = {"shade": shade, "yeti": yeti}
