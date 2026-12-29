"""Build the installable plugin and optionally check it on SolidCraft 0.66.0."""

import argparse
import json
import math
from pathlib import Path
import subprocess
from time import perf_counter
from tempfile import TemporaryDirectory
from zipfile import ZIP_DEFLATED, ZipFile


ROOT = Path(__file__).resolve().parent
PACKAGE = ROOT / "sign-maker"
MODULE = PACKAGE / "sign-maker.wasm"
MANIFEST = PACKAGE / "plugin.json"


def cli_steps(cli, directory, steps):
    script = directory / "commands.json"
    script.write_text(json.dumps(steps), encoding="utf-8")
    output = subprocess.check_output(
        [cli, "run", str(script), "--results"], cwd=ROOT, encoding="utf-8"
    )
    return json.loads(output)


def step(command, **params):
    return {"command": command, "params": params}


def border_options(manifest):
    entry = manifest["runtime"]["entries"][0]
    return entry["input_schema"]["properties"]["i_border"]["oneOf"]


def check(cli, archive):
    styles = {
        "None": (0, 0), "Single Line": (1, 1), "Double Line": (2, 2),
        "Bold Frame": (1, 1), "Rounded Frame": (1, 1), "Chamfered Frame": (1, 1),
        "Capsule Frame": (1, 1), "Gallery Corners": (0, 4), "Split Frame": (0, 2),
        "Twin Rails": (0, 2), "Side Brackets": (0, 2), "Dash Frame": (0, 30),
        "Offset Corners": (0, 8), "Rivet Frame": (0, 6), "Art Deco": (2, 2),
    }
    cases = [(style, 63, 15, "Welcome", counts) for style, counts in styles.items()]
    cases.extend([
        ("Capsule Frame", 20, 20, "Fáilte", (1, 1)),
        ("Dash Frame", 15, 63, "Hi", (0, 30)),
        ("Art Deco", 126, 30, "Fáilte", (2, 2)),
        ("Offset Corners", 5, 5, "A", (0, 8)),
    ])
    declared = json.loads(MANIFEST.read_text(encoding="utf-8"))
    create, launch_edit, apply_edit = declared["runtime"]["entries"]
    assert launch_edit["name"] == "edit-sign"
    assert apply_edit["input_schema"]["x-solidcraft-submit-label"] == "Apply Changes"
    assert {key: value for key, value in apply_edit["input_schema"]["properties"].items()
            if key != "sign_id"} == create["input_schema"]["properties"]
    assert "x-solidcraft-preview" not in declared["runtime"]["entries"][0]["input_schema"]
    assert "plugin.preview" in declared["runtime"]["commands"]
    schema = declared["runtime"]["entries"][0]["input_schema"]
    assert schema["x-solidcraft-field-order"] == "declared"
    keys = list(schema["properties"])
    assert schema["x-solidcraft-sections"] == "collapsible"
    assert [(field["x-solidcraft-section"], field["x-solidcraft-section-open"])
            for field in schema["properties"].values() if "x-solidcraft-section" in field] == [
                ("Backing & style", True), ("Dimensions & mounting", True),
                ("Embedded magnets", True), ("Lettering", True), ("Colours", False)]
    assert keys[:5] == ["h_backing", "i_border", "h_outline_width", "h_join_backing", "h_bridge_width"]
    options = border_options(declared)
    assert [option["const"] for option in options] == list(styles)
    with ZipFile(archive) as packaged:
        assert all(option["x-solidcraft-icon"] in packaged.namelist() for option in options)
    with TemporaryDirectory(dir=ROOT / "dist") as scratch:
        directory = Path(scratch)
        installer, = cli_steps(cli, directory, [
            step("plugin.install", path=str(archive), dry_run=True),
        ])
        permissions = installer["permissions"]
        assert not permissions["command_groups"] and not permissions["files"], permissions
        inspected, = cli_steps(cli, directory, [step("plugin.inspect", path=str(PACKAGE))])
        for params in [
            dict(d_wording="Welcome"),
            dict(d_wording="Welcome", b_plate_width=73, a_plate_height=40),
            dict(i_border="Dash Frame", d_wording="Welcome"),
            dict(h_backing="Contour", d_wording="GAMING ROOM", b_plate_width=180,
                 a_plate_height=45, h_outline_width=3),
            dict(h_backing="Contour", d_wording="A B", h_join_backing=False,
                 b_plate_width=90, a_plate_height=25, h_outline_width=0.5),
        ]:
            invocation = dict(path=str(PACKAGE), approval=inspected["approval"],
                              entry="create-sign", params=params)
            start = perf_counter()
            reply, model = cli_steps(cli, directory, [
                step("plugin.run", preview=True, **invocation),
                step("inspect.measure"),
            ])
            preview_time = perf_counter() - start
            assert reply["result"]["preview"] is True, reply
            assert reply["result"]["geometry"] == "solid", reply
            assert reply["view"]["kind"] == "fit", reply
            assert reply["result"]["preview_bodies"] >= 2, reply
            # CLI exposes the preview bodies for measurement; the desktop itself
            # uses a disposable scratch session.
            assert model["body_count"] == reply["result"]["preview_bodies"], model
            assert all(b["closed"] and b["volume_mm3"] > 0 for b in model["bodies"]), model
            assert any(b["name"].startswith("Plate") for b in model["bodies"]), model
            assert any(b["name"].startswith("Text") for b in model["bodies"]), model
            start = perf_counter()
            committed, model = cli_steps(cli, directory, [
                step("plugin.run", **invocation), step("inspect.measure"),
            ])
            final_time = perf_counter() - start
            assert not committed["result"].get("preview"), committed
            assert model["body_count"] >= 2, model
            if params.get("h_backing") == "Contour":
                assert reply["result"]["backing_pieces"] == committed["result"]["backing_pieces"]
            print(f"Passed preview {params}: {preview_time:.2f}s vs final {final_time:.2f}s", flush=True)
        for border, width, height, wording, (rings, pieces) in cases:
            reply, model = cli_steps(cli, directory, [
                step("plugin.run", path=str(PACKAGE), approval=inspected["approval"],
                     entry="create-sign", params=dict(
                         i_border=border, b_plate_width=width, a_plate_height=height, d_wording=wording,
                     )),
                step("inspect.measure"),
            ])
            assert reply["result"]["border_rings"] == rings, reply
            assert reply["result"]["border_pieces"] == pieces, reply
            assert model["body_count"] == 2, model
            bodies = {body["name"]: body for body in model["bodies"]}
            plate = bodies["Plate"]
            accent = bodies["Text"]
            assert plate["closed"] and accent["closed"], bodies
            assert math.isclose(plate["volume_mm3"], width * height * 0.8), plate
            assert accent["volume_mm3"] > 0, accent
            for axis, size in enumerate((width, height)):
                assert -size / 2 < accent["bbox"]["min"][axis], accent
                assert accent["bbox"]["max"][axis] < size / 2, accent
            assert math.isclose(accent["bbox"]["min"][2], 0.8), accent
            assert math.isclose(accent["bbox"]["max"][2], 1.8), accent
            print(f"Passed {border} on {width} × {height} mm ({wording})", flush=True)
        for wording, width, height, margin, joined, join_width in [
            ("B O i", 90, 30, 2, True, 0),
            ("GAMING ROOM", 180, 45, 3, True, 0),
            ("GAMING ROOM", 180, 45, 3, True, 2),
            ("Fáilte", 100, 30, 1, True, 0),
            ("A B", 90, 25, 0.5, False, 0),
            ("O", 50, 50, 3, True, 0),
        ]:
            reply, model = cli_steps(cli, directory, [
                step("plugin.run", path=str(PACKAGE), approval=inspected["approval"],
                     entry="create-sign", params=dict(h_backing="Contour",
                         h_outline_width=margin,h_join_backing=joined,h_bridge_width=join_width,
                         b_plate_width=width,a_plate_height=height,d_wording=wording)),
                step("inspect.measure"),
            ])
            pieces = reply["result"]["backing_pieces"]
            assert pieces == 1 if joined else pieces > 1, reply
            assert model["body_count"] == pieces + 1, model
            assert all(body["closed"] and body["volume_mm3"] > 0 for body in model["bodies"]), model
            accent = next(b for b in model["bodies"] if b["name"] == "Text")
            plates = [b for b in model["bodies"] if b["name"] != "Text"]
            assert sum(p["volume_mm3"] for p in plates) < width*height*0.8, plates
            for body in plates:
                assert math.isclose(body["bbox"]["min"][2], 0, abs_tol=1e-6), body
                assert math.isclose(body["bbox"]["max"][2], 0.8, abs_tol=1e-6), body
                for axis, size in enumerate((width,height)):
                    assert body["bbox"]["min"][axis] >= -size/2 - 0.05, body
                    assert body["bbox"]["max"][axis] <= size/2 + 0.05, body
            assert math.isclose(accent["bbox"]["min"][2], 0.8, abs_tol=1e-6), accent
            assert math.isclose(accent["bbox"]["max"][2], 1.8, abs_tol=1e-6), accent
            print(f"Passed contour {wording}: {pieces} backing pieces", flush=True)
        for colours in [
            dict(k_plate_preset="#192B4D", m_accent_preset="#25C9D0",
                 l_plate_hex="unused", n_accent_hex="unused"),
            dict(l_plate_hex="#E8B44D", n_accent_hex="#192B4D"),
        ]:
            _, model = cli_steps(cli, directory, [
                step("plugin.run", path=str(PACKAGE), approval=inspected["approval"],
                     entry="create-sign", params=colours),
                step("inspect.measure"),
            ])
            assert model["body_count"] == 2 and all(b["closed"] for b in model["bodies"]), model
            print(f"Passed colour selection: {colours}", flush=True)


        for count, positions in [
            (1, ["left"]),
            (2, ["left", "right"]),
            (3, ["top-left", "bottom-left", "right"]),
            (4, ["top-left", "top-right", "bottom-left", "bottom-right"]),
        ]:
            diameter = 3.5
            width, height, thickness = 63, 24, 0.8
            reply, model = cli_steps(cli, directory, [
                step("plugin.run", path=str(PACKAGE), approval=inspected["approval"],
                     entry="create-sign", params={
                         "b_plate_width": width, "a_plate_height": height,
                         "c_plate_thickness": thickness, "i_border": "Capsule Frame",
                         "c_screw_hole_count": count, "c_screw_hole_diameter": diameter,
                         **{f"c_screw_hole_{index}": position
                            for index, position in enumerate(positions, 1)},
                     }),
                step("inspect.measure"),
            ])
            assert reply["result"]["screw_holes"] == count, reply
            assert model["body_count"] == 2, model
            plate = next(body for body in model["bodies"] if body["name"] == "Plate")
            expected_volume = (width * height - count * math.pi * (diameter / 2) ** 2) * thickness
            assert plate["closed"] and math.isclose(plate["volume_mm3"], expected_volume, rel_tol=1e-5), plate
            print(f"Passed {count} through-holes at {', '.join(positions)}")
        for backing, joined in [("Rectangle", True), ("Contour", True), ("Contour", False)]:
            params = dict(h_backing=backing, h_join_backing=joined, d_wording="A B",
                          b_plate_width=90, a_plate_height=26, h_outline_width=2,
                          c_screw_hole_count=2, c_screw_hole_placement="outside")
            invocation = dict(path=str(PACKAGE), approval=inspected["approval"],
                              entry="create-sign")
            _, plain = cli_steps(cli, directory, [
                step("plugin.run", **invocation, params={**params, "c_screw_hole_count": 0}),
                step("inspect.measure"),
            ])
            for preview in (True, False):
                reply, mounted = cli_steps(cli, directory, [
                    step("plugin.run", **invocation, params=params, preview=preview),
                    step("inspect.measure"),
                ])
                assert reply["result"]["screw_holes"] == 2, reply
                assert all(body["closed"] for body in mounted["bodies"]), mounted
                plates = [body for body in mounted["bodies"] if body["name"].startswith("Plate")]
                plain_plates = [body for body in plain["bodies"] if body["name"].startswith("Plate")]
                assert len(plates) == len(plain_plates), mounted
                assert min(body["bbox"]["min"][0] for body in plates) < min(
                    body["bbox"]["min"][0] for body in plain_plates), mounted
                assert max(body["bbox"]["max"][0] for body in plates) > max(
                    body["bbox"]["max"][0] for body in plain_plates), mounted
            print(f"Passed exterior mounting tabs in {backing}, joined={joined}")
        for position, baseline_volume in [("left", 4154.11), ("top-left", 4174.21)]:
            _, model = cli_steps(cli, directory, [
                step("plugin.run", **invocation, params=dict(
                    b_plate_width=85, a_plate_height=24, c_plate_thickness=2,
                    c_screw_hole_count=1, c_screw_hole_placement="outside",
                    c_screw_hole_1=position, c_screw_hole_diameter=4)),
                step("inspect.measure"),
            ])
            plate = next(body for body in model["bodies"] if body["name"] == "Plate")
            # The prior capsule had the same hole and bounds, with less material at the root.
            assert plate["closed"] and plate["volume_mm3"] > baseline_volume + 5, plate
            print(f"Passed rounded shoulders at the {position} tab")
        for shape, alignment, preview in [
            ("Rectangle", "Left", True), ("Rectangle", "Right", False),
            ("Contour", "Centre", False), ("Contour", "Centre", True),
        ]:
            params = dict(h_backing=shape, d_wording="TOP", d_line_2="Middle",
                          d_line_3="End", d_alignment=alignment, d_spacing=2,
                          b_plate_width=120, a_plate_height=55)
            reply, model = cli_steps(cli, directory, [
                step("plugin.run", **invocation, preview=preview, params=params),
                step("inspect.measure"),
            ])
            assert reply["result"]["wording"] == "TOP\nMiddle\nEnd"
            assert all(body["closed"] for body in model["bodies"])
            boxes = [body["bbox"] for body in model["bodies"]]
            assert all(max(abs(b[k][0]) for k in ("min","max")) <= 60.01 and
                       max(abs(b[k][1]) for k in ("min","max")) <= 27.51 for b in boxes)
            if shape == "Rectangle":
                text = [b for b in boxes if b["min"][2] > 0.1]
                left, right = min(b["min"][0] for b in text), max(b["max"][0] for b in text)
                assert (left + right < -1 if alignment == "Left" else left + right > 1)
            print(f"Passed multiline {shape} {alignment}, preview={preview}")
        for count, size, diameter, magnet_depth, pause_setting, width, thickness, preview in [
            (1, "10x3", 10.4, 3, 0, 12, 0.8, False),
            (5, "6x2", 6.4, 2, 0, 25, 0.8, False),
            (1, "6x2", 6.4, 2, 3.2, 63, 5, False),
            (2, "10x3", 10.4, 3, 0, 63, 0.8, False),
            (2, "custom", 7.4, 2.5, 4.0, 63, 5, True),
            (3, "custom", 7.4, 5, 0, 63, 0.8, False),
            (6, "6x2", 6.4, 2, 0, 25, 0.8, False),
            (6, "6x2", 6.4, 2, 0, 25, 0.8, True),
            (32, "6x2", 6.4, 2, 0, 105, 0.8, False),
        ]:
            depth = magnet_depth + 0.2
            pause = pause_setting or 1.0 + depth
            reply, model = cli_steps(cli, directory, [
                step("plugin.run", **invocation, preview=preview, params=dict(
                    b_plate_width=width, a_plate_height=24, c_plate_thickness=thickness,
                    magnet_count=count, magnet_size=size, magnet_diameter=7,
                    magnet_thickness=magnet_depth, magnet_pause_height=pause_setting)),
                step("inspect.measure"),
            ])
            assert reply["result"]["magnet_pockets"] == count, reply
            centers = reply["result"]["magnet_centers_mm"]
            assert len(centers) == count
            for x, y in centers:
                assert any(math.hypot(x + u, y + v) < 1e-7 for u, v in centers)
            if count == 5:
                assert [0, 0] in centers and len({x for x,y in centers}) == 3
            assert math.isclose(reply["result"]["slicer_pause_height_mm"], pause), reply
            plate = max(model["bodies"], key=lambda body: body["volume_mm3"])
            actual_thickness = max(thickness, pause + 0.8)
            assert math.isclose(reply["result"]["plate_thickness_mm"], actual_thickness), reply
            expected_volume = width * 24 * actual_thickness - count * math.pi * (diameter / 2) ** 2 * depth
            assert plate["closed"] and math.isclose(plate["volume_mm3"], expected_volume, rel_tol=1e-5), plate
            assert math.isclose(plate["bbox"]["min"][2], 0, abs_tol=1e-6), plate
            assert math.isclose(plate["bbox"]["max"][2], actual_thickness), plate
            print(f"Passed {count} enclosed magnet pockets ({size}), pause Z {pause} mm, preview={preview}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--wasm-tools", default="wasm-tools")
    parser.add_argument("--check-with", metavar="SOLIDCRAFT_CLI")
    parser.add_argument("--reuse-module", action="store_true", help="Package an existing, previously built WASM component for manifest-only changes")
    args = parser.parse_args()
    if args.reuse_module:
        if not MODULE.is_file():
            parser.error("--reuse-module requires an existing sign-maker.wasm")
    else:
        subprocess.run(
            ["cargo", "build", "--locked", "--release", "--target", "wasm32-unknown-unknown"],
            cwd=ROOT, check=True,
        )
        subprocess.run(
            [args.wasm_tools, "component", "new",
             "target/wasm32-unknown-unknown/release/sign_maker.wasm", "-o", str(MODULE)],
            cwd=ROOT, check=True,
        )
    dist = ROOT / "dist"
    dist.mkdir(exist_ok=True)
    manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
    version = manifest["version"]
    archive = dist / f"sign-maker-{version}.zip"
    with ZipFile(archive, "w", ZIP_DEFLATED) as output:
        for item in (MANIFEST, MODULE):
            output.write(item, item.name)
        for option in border_options(manifest):
            icon = option["x-solidcraft-icon"]
            output.write(PACKAGE / icon, icon)
    if args.check_with:
        check(args.check_with, archive)
    print(archive)


if __name__ == "__main__":
    main()
