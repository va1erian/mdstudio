"""The people of the castle, dressed, for Blender's Python: see `costumes.py`."""

from costumes import belt, head
from rig import arms, ball, block, chest, face, frustum, legs, limb, rod, skirt, skull


def king(pose, eyes):
    """King Aldric on his throne: he sits, so his knees are before him, and he does not
    get up for anybody."""
    skirt(pose, "blue", "gold", 6.0)
    for side in (-1, 1):
        limb("blue", (side * 2.6, 1.0, 6.4), (side * 3.0, 5.6, 6.0), 2.5)
        limb("blue", (side * 3.0, 5.6, 5.4), (side * 3.0, 5.6, 2.2), 2.1)
        ball("leather", (2.2, 3.0, 1.6), (side * 3.0, 6.6, 1.4))
    arms({**pose, "hands": ((-6.4, 4.4, 7.6), (6.4, 4.4, 7.6))}, "blue", "skin", 2.0)
    # A cape of white fur with dark tails, over red.
    ball("red", (7.0, 3.4, 6.6), (0, -2.2, 7.4))
    frustum("white", 6.6, 4.4, 3.4, (0, -0.2, 9.4), flat=0.86)
    for side in (-4.4, 4.4):
        ball("eye", (0.6, 0.6, 0.9), (side, 4.0, 10.2))
    with head(pose):
        skull()
        face(eyes, cheeks=False)
        for side in (-1, 1):
            limb("white", (side * 6.8, -0.6, 19.0), (side * 6.6, 0.0, 12.6), 2.0)
            ball("white", (1.7, 0.9, 0.8), (side * 3.1, 6.7, 20.0))
        ball("white", (7.2, 6.0, 5.0), (0, -2.0, 20.0))
        ball("white", (5.6, 3.6, 4.4), (0, 4.2, 11.0))
        ball("white", (3.4, 2.6, 4.4), (0, 5.4, 7.6))
        crown()


def crown():
    """A band of gold with five points, and a red stone in the one before."""
    frustum("gold", 7.4, 7.8, 3.0, (0, -1.0, 22.0))
    for side, front in ((0, 6.6), (-5.0, 4.4), (5.0, 4.4), (-7.0, -1.0), (7.0, -1.0), (-4.0, -7.4), (4.0, -7.4)):
        rod("gold", (side, front, 24.0), (side * 1.06, front * 1.06, 28.6), 1.7, 0.4)
    ball("red", (1.3, 0.8, 1.3), (0, 7.2, 23.4))
    ball("red", (6.4, 6.2, 3.0), (0, -1.0, 24.6))


def captain(pose, eyes):
    """Captain Ysra: steel, a red cape, and dark hair in a plait."""
    legs(pose, "steel", "iron")
    chest(pose, "steel")
    low = pose["sink"]
    frustum("steel", 6.0, 4.8, 3.0, (0, 0, 3.4 - low * 0.8), flat=0.86)
    belt(pose, "gold", "red")
    for side in (-1, 1):
        ball("steel", (2.9, 2.8, 2.3), (side * 4.8, 0, 11.7 - low))
    arms(pose, "iron", "steel")
    frustum("red", 6.2, 3.8, 10.4 - low * 0.6, (0, -2.5, 1.8), flat=0.5)
    frustum("red", 4.8, 4.0, 1.8, (0, 0, 11.4 - low), flat=0.9)
    with head(pose):
        skull()
        face(eyes)
        ball("hair", (8.0, 7.4, 7.6), (0, -1.6, 18.8))
        for side in (-1, 1):
            limb("hair", (side * 6.7, 0.8, 19.0), (side * 6.6, 0.6, 14.4), 1.6)
        ball("hair", (4.2, 2.4, 2.0), (-2.4, 4.8, 22.4))
        # The plait hangs over her left shoulder, and is held by gold.
        for step in range(5):
            ball("hair", (2.1, 2.0, 1.9), (5.6 + step * 0.3, -3.6 + step * 1.2, 13.6 - step * 2.2))
        ball("gold", (1.7, 1.7, 1.2), (6.8, 2.2, 3.4))
        frustum("gold", 7.9, 7.8, 1.3, (0, -1.0, 21.4)).rotation_euler.x = 0.14


def steward(pose, eyes):
    """Lady Wynn, who keeps the king's house: a dark dress, high hair and many keys."""
    skirt(pose, "iron", "gold", 6.8)
    low = pose["sink"]
    block("white", (3.6, 1.2, 4.6), (0, 3.7, 9.6 - low), (-14, 0, 0))
    belt(pose, "gold", "white", 5.4, 5.2)
    rod("gold", (-3.8, 4.0, 5.6 - low), (-4.6, 5.4, 2.8), 0.9)
    ball("steel", (1.5, 1.0, 1.7), (-4.6, 5.8, 2.6))
    arms(pose, "iron", "skin", 2.0)
    frustum("white", 5.2, 4.2, 1.8, (0, 0, 11.0 - low), flat=0.9)
    with head(pose):
        skull()
        face(eyes)
        ball("ginger", (7.9, 7.2, 7.2), (0, -1.7, 18.4))
        for side in (-1, 1):
            ball("ginger", (2.4, 2.6, 3.0), (side * 6.7, 0.2, 17.0))
            ball("gold", (1.1, 1.1, 1.5), (side * 7.4, 1.6, 13.2))
        # The hair is piled up around a golden band.
        frustum("gold", 6.0, 5.8, 1.6, (0, -1.8, 23.4))
        ball("ginger", (5.6, 5.4, 4.0), (0, -2.0, 26.0))
        ball("ginger", (3.8, 1.8, 1.8), (1.8, 5.0, 22.0))


COSTUMES = {make.__name__: make for make in (king, captain, steward)}
