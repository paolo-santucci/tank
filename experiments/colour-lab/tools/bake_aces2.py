#!/usr/bin/env python3
"""Bake the official ACES 2.0 SDR Rec.709 rendering to out/aces2.lut.

Needs OpenColorIO 2.6 (BSD-3-Clause). The table is 65^3 little-endian f32 RGB
triplets, red fastest. Its axes are log2 of linear Rec.2020, from -12 to +8 EV
around 0.18; its values are display-linear Rec.709, with 1.0 at 100 cd/m2.
"""
import pathlib

import colour
import numpy as np
import PyOpenColorIO as ocio

N = 65
OUT = pathlib.Path(__file__).resolve().parent.parent / "out"
OUT.mkdir(exist_ok=True)
axis = 0.18 * 2.0 ** np.linspace(-12, 8, N)
b, g, r = np.meshgrid(axis, axis, axis, indexing="ij")
rec2020 = np.stack([r, g, b], -1).reshape(-1, 3)
ap0 = colour.RGB_to_RGB(rec2020, "ITU-R BT.2020", "ACES2065-1", "CAT02").astype(np.float32)
# The transform expects AP0 and returns XYZ relative to 100 cd/m2.
ap0 = np.ascontiguousarray(ap0)
name = "ACES-OUTPUT - ACES2065-1_to_CIE-XYZ-D65 - SDR-100nit-REC709_2.0"
processor = ocio.Config.CreateRaw().getProcessor(ocio.BuiltinTransform(name))
processor.getDefaultCPUProcessor().applyRGB(ap0)
rec709 = colour.XYZ_to_RGB(ap0.astype(np.float64), "ITU-R BT.709", apply_cctf_encoding=False)
rec709.astype("<f4").tofile(OUT / "aces2.lut")
