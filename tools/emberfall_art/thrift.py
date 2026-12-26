"""Making an area fit into video memory: tiles that hardly differ become the same one.

Where grass, snow and trees meet in ever new ways, many tiles are there only once, and are
almost like another. Those that lose the least are replaced first.
"""

import numpy as np

from colors import COLORS
from core import NAMES

RGB = np.array([(0, 0, 0)] + [COLORS[name] for name in NAMES[1:]], float)
FLIPS = [(slice(None, None, down), slice(None, None, along)) for down in (1, -1) for along in (1, -1)]


def tiles_of(picture):
    """The different tiles of a picture, and which of them, flipped how, is where."""
    rows, columns = picture.shape[0] // 8, picture.shape[1] // 8
    known, tiles, places = {}, [], np.zeros((rows, columns, 2), int)
    for y, x in np.ndindex(rows, columns):
        tile = picture[y * 8 : y * 8 + 8, x * 8 : x * 8 + 8]
        ways = [tile[flip].tobytes() for flip in FLIPS]
        way = ways.index(min(ways))
        if ways[way] not in known:
            known[ways[way]] = len(tiles)
            tiles.append(tile[FLIPS[way]].copy())
        places[y, x] = known[ways[way]], way
    return np.array(tiles), places


def seen(tiles):
    """What one sees of tiles from afar, where a dither is an even colour, and a little
    of each pixel by itself."""
    light = RGB[tiles]
    wide = np.pad(light, ((0, 0), (1, 1), (1, 1), (0, 0)), mode="edge")
    soft = sum(wide[:, 1 + dy : 9 + dy, 1 + dx : 9 + dx] for dy in (-1, 0, 1) for dx in (-1, 0, 1)) / 9
    return np.concatenate([soft, 0.6 * light], -1).reshape(len(tiles), -1)


def saved(picture, most):
    """The picture with at most so many different tiles, mirrored ones counted once."""
    tiles, places = tiles_of(picture)
    used = np.bincount(places[..., 0].ravel(), minlength=len(tiles)).astype(float)
    own = seen(tiles)
    square = (own ** 2).sum(1)
    # How far every tile is from every other one, however that is flipped.
    far = np.stack([square[:, None] + square[None] - 2 * own @ seen(tiles[(slice(None), *flip)]).T for flip in FLIPS])
    way, far = far.argmin(0), far.min(0)
    np.fill_diagonal(far, np.inf)
    becomes = {}
    for _ in range(len(tiles) - most):
        # Whatever is there often is worth more.
        nearest = far.argmin(1)
        cost = far[np.arange(len(tiles)), nearest] * used
        cost[list(becomes)] = np.inf
        lost = int(cost.argmin())
        kept = int(nearest[lost])
        becomes[lost] = kept, int(way[lost, kept])
        used[kept] += used[lost]
        far[:, lost] = np.inf
    out = picture.copy()
    for (y, x), n in np.ndenumerate(places[..., 0]):
        flips, flip = [places[y, x, 1]], n
        while flip in becomes:
            flip, turned = becomes[flip]
            flips.append(turned)
        tile = tiles[flip]
        for turned in reversed(flips):
            tile = tile[FLIPS[turned]]
        out[y * 8 : y * 8 + 8, x * 8 : x * 8 + 8] = tile
    return out
