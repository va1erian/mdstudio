"""The scene behind a fight in the Frostmark: see `stagecraft.py`."""

import functools

import numpy as np

from frost import ROCK, berg, snow_fir
from solids import lump, material
from space import HORIZON
from stagecraft import HEIGHT, WIDTH, Stamp, ground, paint, ramp, sky, size_at, sprinkle
from vistas import grown, range_of


def lights(x, row):
    """A clear night, and lights that hang in the sky like curtains."""
    color = ramp((np.clip(row, 0, HORIZON) / HORIZON) ** 1.1, "n0 n0 z0 z0 z1")
    turn = 2 * np.pi * x / WIDTH
    for hem, high, wave, strong in ((40, 30, 2, 1.0), (27, 20, 3, 0.65)):
        low = hem + 7 * np.sin(turn * wave + hem) + 3 * np.sin(turn * (wave * 2 + 1))
        up = np.clip((low - row) / high, 0, 1)
        # Bright at the hem, and weaker upwards; folds run up and down.
        fold = 0.72 + 0.28 * np.sin(turn * 16 + 2 * np.sin(turn * 3))
        glow = np.where(row < low, (1 - up) ** 1.5, np.clip(1 - (row - low) / 3, 0, 1)) * strong * fold
        color = color * (1 - glow[..., None]) + ramp(glow, "a1 a1 a2 a3") * glow[..., None]
    return color


def snowed_rock():
    look = material("rock", tuple(ROCK), 0.9)
    for i, (x, y, r) in enumerate(((0, 0, 8), (9, -4, 4.6), (-8, -5, 3.2))):
        lump(look, (r, r * 0.8, r * 0.74), (x, y, r * 0.3), 0.10, 4 + i, 2, smooth=False)
        lump(material("snow", (0.88, 0.93, 1.0), 0.8), (r * 0.86, r * 0.7, r * 0.4), (x, y + r * 0.1, r * 0.72), 0.05, i, 2)


def tundra():
    """Snow up to the mountains, at night."""
    sky(lights)
    range_of(HORIZON - 5, 34, 33, tuple(ROCK * 1.1), 0.36, (26, 48))
    ground(functools.partial(grown, color=(0.36, 0.50, 0.78), seed=61, contrast=0.42))
    fir = Stamp(snow_fir)
    chance = np.random.default_rng(12)
    for column in range(0, WIDTH, 9):
        if chance.random() < 0.72:
            fir.put(column + chance.uniform(-3, 3), HORIZON + chance.uniform(-1, 3), chance.uniform(0.26, 0.42), shadow=False)
    for column, row in ((8, 86), (238, 93), (120, 78)):
        fir.put(column, row, size_at(row) * 0.95)
    sprinkle([Stamp(snowed_rock), Stamp(berg)], 11, 29, HORIZON + 10, 0.8, lambda column, row: row < HEIGHT - 30)


SCENES = {"tundra": tundra}
