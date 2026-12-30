"""Cross-check measured SolidCraft holes and guide geometry against Blood."""
import math
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT.parent / "plugin"))
from build import PACKAGE, cli_steps, step


def verify(manual, style):
    cli = "solidcraft-cli"
    core = ROOT / "build" / ("core.exe" if os.name == "nt" else "core")
    with TemporaryDirectory(dir=ROOT / "build") as tmp:
        directory = Path(tmp)
        info, = cli_steps(cli, directory, [step("plugin.inspect", path=str(PACKAGE))])
        params = dict(lettering_style=style, j_relief=0.6, h_backing="Round", round_diameter=110, c_plate_thickness=3,
                      d_wording="Fête & Co. 88", d_line_2="Gjøvik • ÅØ", d_line_3="B8 & Q",
                      e_font_family="Georgia", e_font_2="Arial Black", e_font_3="Times New Roman",
                      c_screw_hole_diameter=5, c_screw_hole_count=4,
                      c_screw_hole_1="top-left", c_screw_hole_2="top-right",
                      c_screw_hole_3="bottom-left", c_screw_hole_4="bottom-right")
        if manual:
            params.update(auto_fit=False, line_1_size=5, line_2_size=6, line_3_size=9)
        reply, model, drilling, geometry, faces = cli_steps(cli, directory, [
            step("plugin.run", path=str(PACKAGE), approval=info["approval"], entry="create-sign", params=params),
            step("inspect.measure"), step("inspect.holes"), step("sketch.inspect", sketch=3),
            step("model.faces", body="Plate")])
    plate = next(b for b in model["bodies"] if b["name"] == "Plate")
    print(style, "manual" if manual else "auto")
    top = plate["bbox"]["max"][2]
    bottom = top
    if style in ("Engraved", "Flush inlay"):
        floors = [f["centroid"][2] for f in faces["faces"] if f.get("plane_normal")
                  and abs(f["plane_normal"][2]) > 0.999999 and 1e-6 < f["centroid"][2] < top - 1e-6]
        assert floors and all(math.isclose(z, top - 0.6, abs_tol=1e-6) for z in floors), floors
        bottom = min(floors)
    text = next((b for b in model["bodies"] if b["name"] == "Text"), None)
    assert (text is None) == (style == "Engraved")
    if text:
        assert math.isclose(text["bbox"]["min"][2], bottom, abs_tol=1e-6)
        assert math.isclose(text["bbox"]["max"][2], bottom+0.6, abs_tol=1e-6)
    request = f"depth,{style},3,0.6,0,{top},{bottom}"
    measured = subprocess.check_output([core], input=request + "\n", text=True).strip()
    assert measured.startswith("ok,"), measured
    print("Blood verified backing below lettering", measured.split(",")[1], "mm")
    diameter = plate["bbox"]["max"][0] - plate["bbox"]["min"][0]
    holes = [h for h in drilling["holes"] if h["body"] == "Plate" and h["through"]]
    assert len(holes) == 4 and math.isclose(diameter,110)
    assert all(math.isclose(h["diameter"],5) for h in holes)
    request = f"disc,{diameter},5,1,1,0,-1,1,1,1,-1,-1,1,-1"
    output = subprocess.check_output([core], input=request + "\n", text=True)
    tag, *values = output.strip().split(",")
    assert tag == "ok"
    safe, guide, _, *xy = map(float, values)
    for p in zip(xy[::2],xy[1::2]):
        assert any(math.dist(h["center"][:2], p) < 1e-6 for h in holes)
    arcs = [c for c in geometry["curves"] if c.get("construction") and c["type"] == "arc"]
    assert len(arcs) == 2 and all(math.isclose(c["radius"],guide) for c in arcs)
    points = [p["at"] for p in geometry["points"] if p.get("link")]
    outer = max(math.hypot(*p) for p in points)
    assert outer <= safe
    labels = ["top", "bottom", "centre"]
    links = [link for link in geometry["links"] if link["kind"] == "text"]
    sizes = [link["source"]["height"] for link in links]
    assert len(links) == 3 and sizes == reply["result"]["line_heights_mm"]
    if manual:
        assert sizes == [5, 6, 9]
    names = {link["id"]: label for link, label in zip(links, labels)}
    fields = ["outline", str(diameter), str(holes[0]["diameter"])]
    for point in geometry["points"]:
        if point.get("link"):
            fields.extend([names[point["link"]], *map(str, point["at"])])
    measured = subprocess.check_output([core], input=",".join(fields) + "\n", text=True).strip()
    assert measured.startswith("ok,"), measured
    _, checked, clearance = measured.split(",")
    assert math.isclose(float(checked), outer) and float(clearance) >= 1.5 - 1e-8
    print(f"Native font sizes {sizes}, Blood minimum hole clearance bound {float(clearance):.3f} mm")
    print(f"{len(points)} lettering points within {outer:.3f} mm, Blood limit {safe:.3f} mm, "
          f"guide radius {guide:.3f} mm, 4 measured hole centres matched")


def verify_roof():
    core = ROOT / "build" / ("core.exe" if os.name == "nt" else "core")
    cli = "solidcraft-cli"
    with TemporaryDirectory(dir=ROOT / "build") as tmp:
        directory = Path(tmp)
        info, = cli_steps(cli, directory, [step("plugin.inspect", path=str(PACKAGE))])
        for style in ["Engraved", "Flush inlay"]:
            params = dict(lettering_style=style, j_relief=0.6, c_plate_thickness=0.8,
                          magnet_count=1, magnet_size="6x2", d_wording="H")
            reply, model, geometry = cli_steps(cli, directory, [
                step("plugin.run", path=str(PACKAGE), approval=info["approval"],
                     entry="create-sign", params=params),
                step("inspect.measure"), step("model.faces", body="Plate")])
            top = next(b["bbox"]["max"][2] for b in model["bodies"] if b["name"] == "Plate")
            levels = sorted(f["centroid"][2] for f in geometry["faces"]
                            if f.get("plane_normal") and abs(f["plane_normal"][2]) > 0.999999
                            and 1e-6 < f["centroid"][2] < top - 1e-6)
            assert len(levels) == 3, levels
            _, ceiling, floor = levels
            assert math.isclose(ceiling, reply["result"]["slicer_pause_height_mm"])
            request = f"depth,{style},0.8,0.6,{ceiling},{top},{floor}"
            output = subprocess.check_output([core], input=request + "\n", text=True).strip()
            assert output.startswith("ok,") and math.isclose(float(output.split(",")[1]), 0.8), output
            print(f"{style} Blood verified {top:.2f} mm backing, {floor-ceiling:.2f} mm magnet roof")


if __name__ == "__main__":
    verify_roof()
    for style in ["Engraved", "Flush inlay", "Mirrored stamp", "Raised"]:
        for manual in (False, True):
            verify(manual, style)
