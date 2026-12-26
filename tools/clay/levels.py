"""Writes the maps of the examples, which BitStudio's editor places things in.

The tiles are painted by a tool, but what stands where is placed in the editor. So a
map that is written again keeps what the editor put into the one before: the things
after its rows, and the comments that tell the editor how to show it.
"""

import pathlib
from collections.abc import Iterable


def write(path: pathlib.Path, about: list[str], rows: Iterable[Iterable[object]]) -> None:
    """Writes the map of `rows` to `path`. `about` are the comments at its beginning,
    without their `#`."""
    lines = [" ".join(map(str, row)) for row in rows]
    snap, placed = _kept(path)
    text = [*(f"# {line}" for line in about), *snap,
            f"map {len(lines[0].split())} {len(lines)}", *lines, *placed]
    path.write_text("\n".join(text) + "\n", "utf-8", newline="\n")


def _kept(path: pathlib.Path) -> tuple[list[str], list[str]]:
    """The grid the things are on, and all that follows the rows."""
    if not path.exists():
        return [], []
    snap, left = [], None
    lines = path.read_text("utf-8").splitlines()
    for number, line in enumerate(lines):
        words = line.split("#")[0].split()
        if left is None and line.split()[:2] == ["#", "snap"]:
            snap = [line]
        if not words:
            continue
        if left is None:
            left = int(words[2])
        else:
            left -= 1
        if left == 0:
            return snap, lines[number + 1:]
    return snap, []
