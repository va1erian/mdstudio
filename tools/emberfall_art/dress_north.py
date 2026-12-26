"""The people of Saltmere and the king's boat, for Blender's Python: see `costumes.py`."""

from rig import arms, ball, block, chest, face, frustum, group, head, legs, limb, rod, scaled, skirt, skull


def oona(pose, eyes):
    """Sister Oona, keeper of a flame that is dead: a white robe and a deep hood."""
    skirt(pose, "white", "steel", 6.4)
    low = pose["sink"]
    frustum("steel", 5.6, 4.4, 2.0, (0, 0, 8.6 - low), flat=0.9)
    limb("iron", (0, 4.4, 9.0 - low), (0, 5.4, 4.6 - low), 0.8)
    arms(pose, "white", "skin", 2.1)
    # A lantern without a light hangs from one hand.
    side, front, up = pose["hands"][0]
    rod("iron", (side, front, up - 1), (side, front, up - 3), 0.5)
    block("iron", (3.4, 3.4, 3.8), (side, front, up - 4.6))
    with head(pose):
        skull()
        face(eyes, cheeks=False)
        ball("white", (8.6, 7.9, 8.4), (0, -1.9, 18.4))
        for at in (-1, 1):
            ball("white", (2.2, 4.0, 6.6), (at * 7.0, 1.0, 15.6))
        ball("steel", (5.4, 1.6, 1.3), (0, 5.6, 21.8))
        rod("white", (0, -5.4, 21.6), (0, -9.6, 16.4), 4.4, 1.0)
        frustum("white", 5.6, 4.2, 2.8, (0, 0, 9.8), flat=0.95)


def fisher(pose, eyes):
    """A fisherman in oilskins and a hat with a broad brim at the back."""
    legs(pose, "iron", "leather")
    chest(pose, "straw", 5.2)
    low = pose["sink"]
    frustum("straw", 6.8, 5.4, 4.6, (0, 0, 2.6 - low), flat=0.88)
    for up in (5.4, 8.6):
        ball("leather", (0.8, 0.6, 0.8), (0, 5.0, up - low))
    arms(pose, "straw", "leather", 2.1)
    with head(pose):
        skull()
        face(eyes, cheeks=False)
        ball("white", (6.4, 4.4, 3.8), (0, 2.6, 11.8))
        ball("skin", (2.0, 1.0, 0.8), (0, 7.0, 13.0))
        ball("straw", (7.8, 7.4, 6.4), (0, -1.2, 21.0))
        brim = frustum("straw", 9.8, 8.2, 1.3, (0, -1.8, 20.0))
        brim.rotation_euler.x = 0.22


def child(pose, eyes):
    """A girl in a red shawl that is too large for her."""
    skirt(pose, "blue", "blue", 5.8)
    low = pose["sink"]
    frustum("red", 6.4, 4.2, 5.4, (0, 0, 6.2 - low), flat=0.92)
    arms(pose, "red", "skin", 1.9)
    with head(pose):
        skull()
        face(eyes)
        ball("red", (8.2, 7.6, 7.8), (0, -1.7, 18.6))
        for side in (-1, 1):
            ball("red", (1.9, 3.8, 5.6), (side * 6.8, 1.2, 15.4))
        ball("blond", (4.8, 1.8, 1.8), (0.6, 5.6, 21.0))
        limb("red", (0, 5.0, 10.6), (2.0, 5.6, 7.4), 1.5)
    scaled((0.88,) * 3)


def boat(pose, _eyes):
    """The king's boat under sail. Its second picture is a little higher, on a wave."""
    with group((0, 0, -1.7 * pose["sink"])):
        for i in range(3):
            ball("wood", (5.6 + i * 0.7, 10.0 + i * 0.8, 3.4), (0, 0, 2.6 + i * 1.3))
        # The bow is before the hull, and higher.
        rod("wood", (0, 7.0, 4.6), (0, 13.4, 9.6), 3.6, 0.9)
        rod("wood", (0, -7.0, 4.6), (0, -11.4, 8.8), 3.8, 2.4)
        ball("gold", (1.4, 1.4, 1.4), (0, 13.6, 10.2))
        ball("leather", (5.2, 8.8, 1.6), (0, 0, 7.0))
        rod("wood", (0, 0, 6.0), (0, 0, 28.0), 1.0)
        # A square sail, full of wind, with the flame of Emberfall.
        for i in range(5):
            up = 11.6 + i * 3.2
            ball("white", (8.6 - i * 0.35, 2.6, 2.4), (0, 2.2 - abs(i - 2) * 0.5, up))
        rod("wood", (-8.6, 1.0, 26.2), (8.6, 1.0, 26.2), 0.9)
        for front in (4.6, -0.6):
            ball("red", (2.8, 1.0, 3.0), (0, front, 17.0))
            rod("red", (0, front, 18.4), (0.8, front, 23.0), 2.2, 0.3)
        rod("red", (0, 0, 28.6), (0, -7.0, 29.4), 1.7, 0.4)


COSTUMES = {make.__name__: make for make in (oona, fisher, child, boat)}
