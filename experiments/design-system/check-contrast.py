#!/usr/bin/env python3
"""Checks the themes against the contrast targets of the UX wiki (ACC-1: 4.5:1 for text, ACC-2: 3:1 for controls)."""
import json
import pathlib
import sys

TEXT = [("text.normal", "surface.chrome"), ("text.muted", "surface.chrome"), ("text.normal", "surface.background"),
        ("text.muted", "surface.background"), ("text.normal", "surface.sunken"), ("text.normal", "state.selected")]
CONTROLS = [("line.button_edge", "surface.chrome"), ("accent.indicator", "surface.chrome"),
            ("line.control_edge", "surface.chrome"), ("line.focus", "surface.chrome")]


def luminance(colour):
    parts = [int(colour[i:i + 2], 16) / 255 for i in (1, 3, 5)]
    r, g, b = [p / 12.92 if p <= 0.04045 else ((p + 0.055) / 1.055) ** 2.4 for p in parts]
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


failed = False
for path in sorted((pathlib.Path(__file__).parent / "themes").glob("*.json")):
    theme = json.loads(path.read_text())["dark"]
    for pairs, least in ((TEXT, 4.5), (CONTROLS, 3.0)):
        for front, back in pairs:
            light, dark = sorted((luminance(theme[front]), luminance(theme[back])), reverse=True)
            ratio = (light + 0.05) / (dark + 0.05)
            failed |= ratio < least
            print(f"{path.stem:5} {front:18} on {back:19} {ratio:5.2f} {'ok' if ratio >= least else 'TOO LOW'}")
sys.exit(failed)
