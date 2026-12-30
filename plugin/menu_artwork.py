"""Regenerate the menu artwork with Pillow and the Windows Arial Bold font."""
import json
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

root = Path(__file__).parent / "sign-maker"
fields = json.loads((root / "plugin.json").read_bytes())["$defs"]
ink, sea, gold, cream = "#103045", "#087778", "#FFBF4D", "#FFFAE9"
for option in fields["k_plate_preset"]["oneOf"]:
    path = root / option["x-solidcraft-swatch"]
    path.parent.mkdir(exist_ok=True)
    value = option["const"]
    tile = Image.new("RGB", (128, 128), value if value != "custom" else ink)
    if value == "custom":
        draw = ImageDraw.Draw(tile)
        for i, colour in enumerate(["#B63952", gold, sea, "#4282D7"]):
            draw.rectangle((32*i, 0, 32*i+31, 127), colour)
        draw.ellipse((26, 26, 102, 102), ink)
        draw.text((64, 64), "#", cream, ImageFont.truetype("arialbd.ttf", 62), anchor="mm")
    tile.save(path)


def label(x, y, text, size, colour=cream):
    font = ImageFont.truetype("arialbd.ttf", size)
    left, top, right, bottom = pen.textbbox((0, 0), text, font)
    pen.text((x-(left+right)/2, y-(top+bottom)/2), text, colour, font)


def plaque(box, radius, colour=sea):
    x, y, u, v = box
    pen.rounded_rectangle((x, y+22, u, v+22), radius, ink)
    pen.rounded_rectangle(box, radius, colour, ink, 10)


def preview(name):
    if name in ("round", "curved", "straight"):
        plaque((36, 24, 476, 464), 220)
        pen.ellipse((64, 52, 448, 436), outline=gold, width=9)
        if name == "curved":
            for x, y, letter in [(144, 254, "A"), (256, 186, "B"), (368, 254, "C")]:
                label(x, y, letter, 137)
        elif name == "straight":
            label(256, 244, "ABC", 147)
    elif name == "contour":
        for colour, radius, dy in [(ink, 128, 16), (sea, 118, 0)]:
            for x, y in [(142, 228), (295, 277), (388, 267)]:
                pen.ellipse((x-radius, y-radius+dy, x+radius, y+radius+dy), colour)
        label(254, 245, "Abc", 210)
    elif name == "garden-marker":
        pen.polygon([(215, 260), (297, 260), (297, 399), (256, 498), (215, 399)], ink)
        plaque((48, 37, 464, 284), 45)
        pen.ellipse((218, 68, 294, 144), gold)
        label(256, 209, "MINT", 114)
    elif name == "keyring":
        plaque((94, 146, 495, 344), 99, gold)
        pen.ellipse((139, 218, 197, 276), ink)
        pen.ellipse((12, 144, 175, 307), outline=ink, width=32)
        pen.ellipse((12, 144, 175, 307), outline="#BECFD5", width=14)
        label(335, 245, "ID", 163, ink)
    elif name in ("sign", "rectangle"):
        plaque((18, 108, 494, 380), 34)
        pen.rounded_rectangle((44, 134, 468, 354), 15, outline=gold, width=8)
        if name == "sign":
            label(256, 244, "OPEN", 132)
    else:
        plaque((58, 46, 454, 438), 62)
        if name in ("raised", "mirrored-stamp"):
            for y in range(268, 219, -4):
                label(256, y, "R", 366, ink)
            label(256, 213, "R", 366, gold)
        elif name == "engraved":
            label(256, 250, "R", 366, "#72C2B2")
            label(256, 238, "R", 366, ink)
            label(256, 256, "R", 319, "#075154")
        else:
            label(256, 242, "R", 366, gold)


for field in ("sign_type", "h_backing", "round_layout", "lettering_style"):
    for option in fields[field]["oneOf"]:
        path = root / option["x-solidcraft-image"]
        path.parent.mkdir(exist_ok=True)
        image = Image.new("RGBA", (512, 512))
        pen = ImageDraw.Draw(image)
        preview(path.stem)
        if path.stem == "mirrored-stamp":
            image = image.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
        image.resize((192, 192), Image.Resampling.LANCZOS).save(path)
