"""Those whom the city of Emberfall has gained, dressed, for Blender's Python: see
`costumes.py`, which has the others."""

from costumes import apron, belt, head
from rig import arms, ball, block, chest, face, frustum, legs, limb, rod, skull


def captain(pose, eyes):
    """Ysra, captain of the guard: in armour with a sash of gold, a long blue cape, and
    a plume on her helmet over a red braid."""
    legs(pose, "steel", "iron")
    chest(pose, "steel")
    low = pose["sink"]
    frustum("steel", 6.2, 4.7, 3.6, (0, 0, 3.4 - low), flat=0.88)
    limb("gold", (-3.6, 3.0, 11.6 - low), (4.0, 3.8, 5.8 - low), 1.0)
    belt(pose, "leather", "gold")
    for side in (-1, 1):
        ball("gold", (2.9, 2.9, 2.1), (side * 4.8, 0, 11.8 - low))
    arms(pose, "steel", "leather")
    cape = frustum("blue", 7.2, 3.8, 10.4 - low * 0.6, (0, -2.6, 1.4), flat=0.5)
    cape.scale.x = 1.0
    with head(pose):
        skull()
        face(eyes)
        ball("ginger", (7.9, 7.2, 7.2), (0, -1.7, 18.2))
        for side in (-1, 1):
            ball("ginger", (1.9, 2.6, 4.6), (side * 6.8, 1.8, 15.8))
        # An open helmet with a rim of gold, and a plume that falls back.
        ball("steel", (8.2, 7.8, 6.4), (0, -1.4, 20.6))
        rim = frustum("gold", 8.4, 8.1, 1.8, (0, -0.4, 20.4))
        rim.rotation_euler.x = 0.14
        for step in range(6):
            back = step / 5
            ball("blue", (1.7, 2.4, 2.4), (0, 0.6 - 10.8 * back, 28.0 - 7.4 * back ** 2))
        limb("ginger", (0, -8.4, 15.4), (0.6, -8.8, 8.0), 1.7)
        ball("gold", (2.0, 1.9, 1.0), (0.6, -8.8, 8.4))


def gambler(pose, eyes):
    """Rook, who keeps the dice den: a tall hat, a green coat, and a smile."""
    legs(pose, "leather", "leather")
    chest(pose, "green")
    low = pose["sink"]
    frustum("green", 6.2, 4.8, 4.6, (0, -0.5, 2.8 - low), flat=0.84)
    block("white", (3.2, 1.4, 6.4), (0, 3.8, 8.8 - low), (-12, 0, 0))
    ball("red", (2.2, 1.0, 1.2), (0, 4.6, 11.2 - low))
    arms(pose, "green", "white")
    with head(pose):
        skull()
        face(eyes, cheeks=False)
        ball("hair", (7.8, 7.0, 6.6), (0, -1.8, 17.6))
        for side in (-1, 1):
            ball("hair", (1.7, 2.0, 3.6), (side * 6.7, 2.0, 16.0))
            # A moustache that turns up.
            rod("hair", (side * 0.6, 7.0, 13.8), (side * 3.6, 6.4, 14.6), 0.9, 0.5)
        frustum("red", 10.6, 10.0, 1.2, (0, -0.4, 21.6))
        frustum("gold", 6.9, 6.8, 2.0, (0, -0.4, 22.6))
        frustum("red", 6.7, 7.2, 5.4, (0, -0.4, 24.2))


def smith(pose, eyes):
    """Hagen, the smith: bald and broad, with a black beard and an apron of leather."""
    legs(pose, "iron", "leather")
    chest(pose, "white", 5.2)
    low = pose["sink"]
    part = frustum("leather", 6.0, 4.6, 7.0 - low, (0, 1.4, 2.8), flat=0.8)
    part.scale.x = 0.9
    block("leather", (6.4, 1.6, 5.4), (0, 3.9, 9.6 - low))
    for side in (-1, 1):
        rod("leather", (side * 2.6, 3.6, 11.8 - low), (side * 2.0, -3.4, 12.6 - low), 0.8)
    arms(pose, "skin", "leather", 2.3)
    with head(pose):
        skull()
        face(eyes, cheeks=False)
        ball("hair", (7.4, 6.0, 4.6), (0, 0.8, 12.6))
        ball("skin", (2.2, 1.2, 1.0), (0, 6.5, 13.6))
        ball("hair", (4.4, 2.6, 3.4), (0, 4.6, 9.6))
        for side in (-1, 1):
            ball("hair", (1.9, 0.9, 0.9), (side * 3.0, 6.8, 20.2))
        frustum("red", 7.5, 7.5, 1.8, (0, 0, 20.8), flat=0.95)


def sailor(pose, eyes):
    """Someone from the sea: a striped shirt, a blue cap and a white beard."""
    legs(pose, "blue", "leather")
    chest(pose, "white")
    low = pose["sink"]
    for high in (6.4, 9.2):
        frustum("blue", 5.1, 4.9, 1.2, (0, 0, high - low), flat=0.88)
    ball("red", (3.4, 1.6, 1.4), (0, 3.6, 12.0 - low))
    arms(pose, "white")
    with head(pose):
        skull()
        face(eyes, cheeks=False)
        ball("white", (7.3, 5.4, 4.2), (0, 0.8, 12.8))
        ball("skin", (2.2, 1.2, 1.0), (0, 6.3, 13.8))
        ball("white", (7.6, 6.0, 5.0), (0, -2.4, 17.4))
        frustum("blue", 7.9, 8.4, 2.6, (0, -0.8, 20.6))
        ball("blue", (8.8, 8.4, 3.2), (0, -0.8, 23.8))
        ball("leather", (5.6, 3.0, 0.9), (0, 7.0, 20.8))
        ball("gold", (1.4, 0.8, 1.4), (0, 7.4, 22.6))


COSTUMES = {make.__name__: make for make in (captain, gambler, smith, sailor)}
