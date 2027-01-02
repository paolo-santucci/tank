#!/usr/bin/env python3
"""Checks that the code values of --chart reach a screenshot unchanged. Usage: check-chart.py SCREENSHOT.png

The values must match those of CHART in trial-core/src/picture.rs. Each patch covers the same area, so every value
must be found on about as many pixels as the smallest whole patch; a value changed by the toolkit goes missing.
"""
import collections
import sys

from PIL import Image

GREYS = [0x77, 0x68, 0x00, 0xFF, 0x01, 0xFE, 0x80, 0x7F, 0x10, 0x20, 0x40, 0x60, 0xA0, 0xC0, 0xE0, 0xF0]
COLOURS = [(255, 0, 0), (0, 255, 0), (0, 0, 255), (255, 255, 0), (0, 255, 255), (255, 0, 255), (200, 134, 107), (58, 95, 140)]

counts = collections.Counter(Image.open(sys.argv[1]).convert("RGB").get_flattened_data())
expected = [(v, v, v) for v in GREYS] + COLOURS
# Colours appear nowhere else on the screen, so they give the area of one patch.
patch = sorted(counts[c] for c in COLOURS)[len(COLOURS) // 2]
missing = ["#%02x%02x%02x" % c for c in expected if counts[c] < patch * 0.95]
print(f"patch area {patch} px; {len(expected) - len(missing)} of {len(expected)} values exact", *(["missing:", *missing] if missing else []))
sys.exit(bool(missing) or patch == 0)
