#!/usr/bin/env python3
"""Stack PNG renderings of one scene with their names, for a side-by-side look.

Usage: contact_sheet.py OUTPUT.png COLUMNS INPUT.png...   (needs Pillow)
"""
import pathlib
import sys

from PIL import Image, ImageDraw, ImageFont

output, columns, paths = sys.argv[1], int(sys.argv[2]), [pathlib.Path(p) for p in sys.argv[3:]]
images = [Image.open(p).convert("RGB") for p in paths]
width, height = images[0].size
rows = -(-len(images) // columns)
LABEL, GAP = 36, 12
# Neutral grey surround (UI-2), so that no panel is judged against black or white.
sheet = Image.new("RGB", (columns * (width + GAP) + GAP, rows * (height + LABEL + GAP) + GAP), "#777777")
draw = ImageDraw.Draw(sheet)
font = ImageFont.load_default(24)
for i, (path, image) in enumerate(zip(paths, images)):
    x = GAP + (i % columns) * (width + GAP)
    y = GAP + (i // columns) * (height + LABEL + GAP)
    draw.text((x, y), path.stem, fill="white", font=font)
    sheet.paste(image, (x, y + LABEL))
sheet.save(output)
