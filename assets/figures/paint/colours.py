"""The colours of the figures, measured in the reference. A sheet is made of numbers into PALETTE, and
no person uses more than 48 of them."""
import numpy as np
from PIL import Image

RAMPS = {
    "line": "0e0e11 161518",
    "dark": "1d1c20 242327 2b2a2e 333237 3d3b41",
    "jacket": "2b2021 3a2924 4a322a 57392e 633f31 6d4838",
    "fur": "4a3f39 62534a 7b6c62 8d7c70 9a897c",
    "scarf": "182123 212c2e 2b3a3b 354a4a",
    "skin": "5c3f35 88604e a37560 b5866f",
    "band": "4a4746 5f5d5d 6e6d6d 7c7b7b",
    "shine": "918f90",
    "bag": "3d332e 4a3f39 584b44",
    "brass": "6b573f 8d7552",
    "rim": "242c3b 333c52 46526e 4d6186 7f7c90",
    "bald": "2a1f1e 41302c 4f3a34 5c433a 6d4f45",
    "olive": "242321 2f2d29 383731 403e35 4f4c42 5f5b4e",
    "plaid": "241d1d 2f2523 3a2d29 44352e 4c3b33 554439",
    "grey": "201f22 2e2c30 3b393d 454347 4f4d51 5e5c5f",
    "apron": "2a2422 383030 443935 53453b",
    "navy": "15161b 1c1d24 20222a 272a33 323843",
    "wine": "2a1d21 3b282d 462e34 54373d 634348",
    "pale": "5c4236 86654f a37962 b88d71",
    "pink": "513d37 74564b 8b685b 99776a ab8a7c",
    "helmet": "4b3f38 6b5137 8f6835 a1773f ae8547",
    "lens": "776655 a38762 c3a67c",
    "shirt": "211f21 2a2729 332e2f 3d3535 483f3e",
    "teal": "1a1f22 23292d 2b3338 343f45 404d54",
    "canvas": "27241f 35312c 433c33 4e453a 5f5343",
    "rags": "1c1b1e 272528 322f32 3c3839 484344",
    "rust": "2a2322 372e2c 443733 544539",
    "wrap": "4a403c 5d5148 6a5c52 78695e 88786c",
    "gilt": "4b3c2f 675747 7a6550",
    "piping": "473d3c 5f534e",
    "steel": "3a444c 5c676e 8c979c",
    "red": "4a2522 723c33",
    "wood": "553e2f 7a5f47",
    # What the creatures are made of.
    "dead": "262a33 444a55 69717a 8d9597 b3b8b1 d3d3c5",
    "gore": "1d080b 3a0f11 5e171a 842422 a83a2e",
    "frost": "4c6072 7690a0 a5bcc6 d5e3e6",
    "iron": "15191d 252b30 3a4248 566067 7d888c",
    "scale": "2c1a14 4d2c1e 74432a 9a6238",
    "ember": "7a1d0f c03f18 ee7a28 ffb950 ffeba8",
    "burnt": "241210 44201a 6e2f1c 9c4a26",
    # What the ice desert has made of them.
    "glacier": "0f3350 1f5f83 3f93b4 86cadd e2f8fb",
    "hide": "111723 1c2738 2d3d55 48607c 6f8aa4",
    # The ones from the institute: skin that has never seen the sun, a gown, and what they were kept in.
    "wan": "3a3444 63596b 958793 c2b3b5 e6d9d3",
    "gown": "414b57 66727d 94a0a7 bfc7c9 e8edea",
    "broth": "0d4a44 17786a 2fae93 6fe0bd d2ffe9",
    # Only for the icons.
    "timber": "3a2a20 553e2f 7a5f47 9a7d5e",
    "leaf": "1f2a1e 34452e 4f6440 718553",
    "gold": "4b3c2f 6b573f 8d7552 ae8547 d9b877",
    "blade": "3a444c 5c676e 8c979c b9c4c6",
    # The four who came later.
    "oilskin": "3f3012 6b521a 95752a b8943a d3b35a",
    "ginger": "3a1c10 5e2d17 84411f a65b2e",
    "diving": "2b2a22 3f3d30 575341 6e6952 878067",
    "brazen": "38200f 633719 8f5426 b5773a d6a05f",
    "slate": "1e2630 2b3643 3a4858 4b5c6d 5f7183",
    "linen": "55565a 77787a 989894 b4b3ab cbc9be",
    "burgundy": "241015 3b1820 55232b 6d3037 844448",
    # What one has earned. It has to be told apart at a glance and in the dark, so it is brighter than cloth.
    "soot": "111115 1d1e23 2c2e35 444853",
    "buoy": "7c2a12 bf4a1a ee7430",
    "pitch": "1f1510 32221a 463126",
    "midnight": "14163a 1f2458 2e3678 4350a0 6a7cc8",
    "starlight": "d9c274 fff2b8",
    "harbour": "16263f 213a60 2f5286 4a74ad",
    "sailcloth": "6f7a84 9aa5ac c4ccce eaeee8",
    "kelp": "0f2f28 1b4a3c 2a6a50 45906a 7cc090",
    "night": "15131c 201d2b 2d293c 3d3850",
    "lamp": "7d4210 e0861a ffcb5e",
    "cyan": "12707f 27b8c8 8af6f2",
    "hazard": "5f5410 978616 cdb322 eedb48 fbf2a0",
    "signal": "4f1016 85191f b92c31 dc5a50",
    "antler": "54412f 80664a a98c67 cfb893",
    "copper": "3f2012 713a1e a85c30 d98b52",
    "crown": "5e3f12 a87718 e4b534 ffe58c",
    "silver": "76838b b9c5ca f1f7f7",
}
PALETTE, RAMP = [], {}
for name, colours in RAMPS.items():
    RAMP[name] = []
    for colour in colours.split():
        value = tuple(int(colour[i : i + 2], 16) for i in (0, 2, 4))
        if value not in PALETTE:
            PALETTE.append(value)
        RAMP[name].append(PALETTE.index(value))
PALETTE = np.array(PALETTE, np.uint8)
RAMP = {name: np.array(ramp) for name, ramp in RAMP.items()}
BLACK, INK = RAMP["line"]


def lab(rgb):
    """Colours as the eye spaces them, so that the nearest one is the one that looks nearest."""
    c = np.asarray(rgb, float) / 255
    c = np.where(c > 0.04045, ((c + 0.055) / 1.055) ** 2.4, c / 12.92)
    xyz = c @ np.array([[0.4124, 0.2126, 0.0193], [0.3576, 0.7152, 0.1192], [0.1805, 0.0722, 0.9505]])
    t = np.cbrt(xyz / [0.9505, 1, 1.089] + 1e-9)
    return np.stack([116 * t[..., 1] - 16, 500 * (t[..., 0] - t[..., 1]), 200 * (t[..., 1] - t[..., 2])], -1)


def nearest(rgb, among=None):
    """The number of the palette colour that looks nearest to each colour."""
    among = np.arange(len(PALETTE)) if among is None else np.asarray(among)
    far = ((lab(rgb)[..., None, :] - lab(PALETTE[among])) ** 2).sum(-1)
    return among[far.argmin(-1)]


def picture(cells):
    """Numbers as RGBA, below zero is nothing."""
    out = np.zeros(cells.shape + (4,), np.uint8)
    out[..., :3] = PALETTE[np.maximum(cells, 0)]
    out[..., 3] = 255
    out[cells < 0] = 0
    return out


def save(cells, path):
    """Writes numbers as a picture."""
    write(picture(cells), path)


def write(pixels, path):
    """With a table of its colours, which makes the file a third as large."""
    colours, which = np.unique(pixels.reshape(-1, 4), axis=0, return_inverse=True)
    image = Image.fromarray(which.reshape(pixels.shape[:2]).astype(np.uint8), "P")
    image.putpalette(colours[:, :3].astype(np.uint8).tobytes())
    image.save(path, optimize=True, transparency=colours[:, 3].astype(np.uint8).tobytes())
