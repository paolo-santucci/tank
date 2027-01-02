#!/usr/bin/env python3
"""Export the spectral reference data of the laboratory to data/*.csv.

Needs colour-science 0.4.7 (BSD-3-Clause), the source of every number here.
Everything is resampled to 380-780 nm in steps of 5 nm.
"""
import pathlib

import colour
import numpy as np

OUT = pathlib.Path(__file__).resolve().parent.parent / "data"
SHAPE = colour.SpectralShape(380, 780, 5)
LIGHTS = ["A", "D50", "D55", "D65", "D75", "FL2", "FL11", "LED-B1", "LED-B3",
          "LED-B5", "LED-BH1", "LED-RGB1", "LED-V1", "LED-V2"]


def write(name, columns):
    header = ",".join(["nm", *columns])
    table = np.column_stack([SHAPE.wavelengths, *columns.values()])
    np.savetxt(OUT / name, table, delimiter=",", header=header, comments="", fmt="%.6g")


def column(sd):
    return sd.copy().align(SHAPE).values


cmfs = colour.MSDS_CMFS["CIE 1931 2 Degree Standard Observer"].copy().align(SHAPE)
write("observer.csv", {axis: cmfs.values[:, i] for i, axis in enumerate("xyz")})
write("illuminants.csv", {k: column(colour.SDS_ILLUMINANTS[k]) for k in LIGHTS})
checker = colour.SDS_COLOURCHECKERS["BabelColor Average"]
write("colorchecker.csv", {k.replace(",", ""): column(sd) for k, sd in checker.items()})

package = pathlib.Path(colour.__file__).parent / "characterisation/datasets/rawtoaces"
for source, target in (("190_Patches.csv", "training190.csv"),):
    sds = colour.read_sds_from_csv_file(str(package / source))
    write(target, {k: column(sd) for k, sd in sds.items()})

cameras = {}
for key, name in (("Nikon 5100 (NPL)", "NikonD5100"), ("Sigma SDMerill (NPL)", "SigmaSDMerrill")):
    msds = colour.MSDS_CAMERA_SENSITIVITIES[key].copy().align(SHAPE)
    for i, channel in enumerate("RGB"):
        cameras[f"{name}.{channel}"] = np.clip(msds.values[:, i], 0, None)
canon = colour.read_sds_from_csv_file(str(package / "CANON_EOS_5DMark_II_RGB_Sensitivities.csv"))
for channel, sd in zip("RGB", canon.values()):
    cameras[f"Canon5DMarkII.{channel}"] = np.clip(column(sd), 0, None)
write("cameras.csv", cameras)
