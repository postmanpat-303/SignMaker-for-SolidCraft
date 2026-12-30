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


def verify(manual):
    cli = "solidcraft-cli"
    core = ROOT / "build" / ("core.exe" if os.name == "nt" else "core")
    with TemporaryDirectory(dir=ROOT / "build") as tmp:
        directory = Path(tmp)
        info, = cli_steps(cli, directory, [step("plugin.inspect", path=str(PACKAGE))])
        params = dict(h_backing="Round", round_diameter=110, c_plate_thickness=3,
                      d_wording="Fête & Co. 88", d_line_2="Gjøvik • ÅØ", d_line_3="B8 & Q",
                      e_font_family="Georgia", e_font_2="Arial Black", e_font_3="Times New Roman",
                      c_screw_hole_diameter=5, c_screw_hole_count=4,
                      c_screw_hole_1="top-left", c_screw_hole_2="top-right",
                      c_screw_hole_3="bottom-left", c_screw_hole_4="bottom-right")
        if manual:
            params.update(auto_fit=False, line_1_size=5, line_2_size=6, line_3_size=9)
        reply, model, drilling, geometry = cli_steps(cli, directory, [
            step("plugin.run", path=str(PACKAGE), approval=info["approval"], entry="create-sign", params=params),
            step("inspect.measure"), step("inspect.holes"), step("sketch.inspect", sketch=3)])
    plate = next(b for b in model["bodies"] if b["name"] == "Plate")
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


if __name__ == "__main__":
    verify(False)
    verify(True)
