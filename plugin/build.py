"""Build the installable plugin and optionally check it with SolidCraft CLI."""

import argparse
import json
import math
import os
from unittest.mock import patch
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
    return manifest["$defs"]["i_border"]["oneOf"]


def package_artwork(manifest):
    paths = set()
    def collect(node):
        if isinstance(node, dict):
            for key, value in node.items():
                if key in ("x-solidcraft-icon", "x-solidcraft-swatch", "x-solidcraft-image"):
                    paths.add(value)
                else:
                    collect(value)
        elif isinstance(node, list):
            for value in node:
                collect(value)
    collect(manifest)
    return sorted(paths)


def check_raised_text(model, document):
    timeline = document["timeline"]
    assert not any(row.get("warning") or row["type"] == "CombineFeature"
                   for row in timeline), timeline
    accents = [b for b in model["bodies"] if b["name"].startswith("Text")]
    assert len(accents) == 1 and accents[0]["name"] == "Text" and accents[0]["closed"], accents


def check_favourites(cli, directory, invocation):
    # Every cli_steps run opens a fresh design. Never touch the user's library.
    with TemporaryDirectory(dir=directory) as profile, patch.dict(
        os.environ, SOLIDCRAFT_SETTINGS_DIR=str(profile)
    ):
        def create(**params):
            return step("plugin.run", **invocation, params=params)

        def read(*steps):
            *_, reply, saved = cli_steps(cli, directory, [
                *steps, step("storage.get", plugin="sign-maker")])
            settings = saved["document"]["signs"][-1]["settings"]
            assert not any("favourite" in k or k in ("sign_id", "loaded_sign") for k in settings)
            return reply["result"]["sign_id"], settings

        name = "Café"
        new = dict(favourite_action="Save new", favourite_name=name)
        original = create(**new, h_backing="Round", round_diameter=110,
                          c_screw_hole_count=4, lettering_style="Flush inlay",
                          d_wording="CAFE", d_line_2="Open", e_font_2="Georgia",
                          sizing="Manual", line_1_size=7, line_2_size=5,
                          l_plate_hex="#226644")
        cli_steps(cli, directory, [dict(original, params=dict(original['params'], preview=True))])
        _, stored = read(original)
        _, loaded = read(create(favourite=name))
        assert stored == loaded, (stored, loaded)
        assert loaded["round_diameter"] == 110 and loaded["line_2_size"] == 5
        assert loaded["auto_fit"] is False and loaded["c_screw_hole_count"] == 4
        _, changed = read(create(favourite=name, d_wording="SHOP", d_line_2=""))
        assert changed["d_wording"] == "SHOP" and not changed["d_line_2"]
        assert read(create(favourite=name))[1] == stored

        def refused(command, reason):
            script = directory / "reject.json"
            script.write_text(json.dumps([command]), encoding="utf-8")
            result = subprocess.run([cli, "run", str(script), "--results"],
                                    capture_output=True, encoding="utf-8")
            assert result.returncode and reason in result.stderr + result.stdout, result

        refused(create(**dict(new, favourite_name="  CAFÉ ")), "Name already used")
        refused(create(**dict(new, favourite_name=" ")), "non-empty")
        refused(create(favourite_action="Delete"), "Choose an existing")
        tag = create(sign_type="Keyring", d_wording="KEY", ring_side="Right")
        key, _ = read(tag)
        edit = step("plugin.run", **dict(invocation, entry="edit-sign"),
                    params=dict(sign_id=key, favourite_action="Replace",
                                favourite_target=name, d_wording="BIKE"))
        cli_steps(cli, directory, [tag, dict(edit, params=dict(edit['params'], preview=True))])
        assert read(create(favourite=name))[1] == stored
        _, updated = read(tag, edit)
        assert updated["d_wording"] == "BIKE" and updated["ring_side"] == "Right"
        assert read(create(favourite=name))[1] == updated
        read(create(favourite_action="Delete", favourite_target=name))
        read(original)  # Name becomes available again after removal.
        print("Passed cross-design favourites, previews, overrides, validation, edit and removal", flush=True)


def check_presets(cli, directory, invocation):
    def generate(params, preview=False, original=None):
        steps = []
        if original:
            steps.append(step("plugin.run", **invocation, params=original))
        entry = "apply-sign-changes" if original else "create-sign"
        steps.extend([
            step("plugin.run", **dict(invocation, entry=entry), params=params, preview=preview),
            step("inspect.measure"), step("inspect.holes"),
            step("document.inspect", timeline="summary", bodies=False),
        ])
        reply, model, drilling, doc = cli_steps(cli, directory, steps)[-4:]
        check_raised_text(model, doc)
        assert model["body_count"] == 2 and all(b["closed"] for b in model["bodies"])
        bodies = {b["name"]: b for b in model["bodies"]}
        return reply["result"], bodies["Plate"], bodies["Text"]["bbox"], drilling["holes"]

    for side, diameter, w, h, preview in [
        ("Left", 5, 55, 20, False), ("Right", 6, 65, 24, True),
        ("Right", 8, 18.5, 12, False), ("Left", 3, 13.5, 7, True),
    ]:
        params = dict(sign_type="Keyring")
        if w != 55:
            params.update(ring_side=side, ring_diameter=diameter, b_plate_width=w,
                          a_plate_height=h, d_wording="Alex", d_line_2="K" if h > 15 else "",
                          d_alignment=side, magnet_count=3, c_screw_hole_count=2, h_backing="Contour")
        result, plate, text, holes = generate(params, preview)
        assert result["sign_type"] == "Keyring" and len(holes) == 1 and holes[0]["through"]
        hole = holes[0]
        x = (w / 2 - 2 - diameter / 2) * (-1 if side == "Left" else 1)
        assert math.dist(hole["center"][:2], [x, 0]) < 1e-5
        assert math.isclose(hole["diameter"], diameter) and math.isclose(hole["depth"], 3)
        gap = (text["min"][0] - x if side == "Left" else x - text["max"][0]) - diameter / 2
        assert gap >= 1.5 - 1e-5 and text["min"][1] >= -h/2 + 2 - 1e-5
        assert text["max"][1] <= h/2 - 2 + 1e-5
        area = w*h - (4-math.pi)*9 - math.pi*(diameter/2)**2
        assert math.isclose(plate["volume_mm3"], area*3, rel_tol=1e-5)
        print(f"Passed keyring {side}, {diameter} mm, preview={preview}")

    for width, stem, length, preview in [(80, 10, 90, False), (14, 6, 30, True), (90, 24, 200, False)]:
        params = dict(sign_type="Garden marker", d_line_2="Genovese")
        if width != 80:
            params.update(b_plate_width=width, stake_width=stem, stake_length=length)
        result, plate, text, holes = generate(params, preview)
        assert not holes and result["overall_height_mm"] == 26 + length
        assert math.dist(plate["bbox"]["min"], [-width/2, -13-length, 0]) < 1e-5
        assert math.dist(plate["bbox"]["max"], [width/2, 13, 3]) < 1e-5
        taper = min(length/3, stem*1.5)
        area = width*26 + 9 + stem*length - (stem-1)*taper/2
        assert math.isclose(plate["volume_mm3"], area*3, rel_tol=1e-5)
        assert text["min"][1] >= -13 + min(width,26)*0.1 - 1e-5
        print(f"Passed garden marker {stem} x {length} mm, preview={preview}")

    original = dict(sign_type="Keyring", d_wording="Sage")
    saved = generate(original)[0]
    result, _, _, holes = generate(dict(sign_type="Garden marker", sign_id=saved["sign_id"],
                                        d_wording="Sage"), original=original)
    assert not holes and result["overall_height_mm"] == 116
    print("Passed Edit Sign from keyring to garden marker")

    for params, reason in [
        (dict(sign_type="Keyring", a_plate_height=8), "hole diameter plus"),
        (dict(sign_type="Keyring", b_plate_width=15), "hole diameter plus"),
        (dict(sign_type="Garden marker", b_plate_width=17), "wider than the stake"),
    ]:
        script = directory / "invalid.json"
        script.write_text(json.dumps([step("plugin.run", **invocation, params=params)]))
        rejected = subprocess.run([cli, "run", str(script), "--results"], capture_output=True, text=True)
        assert rejected.returncode and reason in rejected.stderr, rejected.stderr
        print(f"Passed invalid preset rejection {params}")


def check_edit_selection(cli, directory, invocation):
    first = step("plugin.run", **invocation, params=dict(d_wording="Oak", b_plate_width=90))
    second = step("plugin.run", **invocation, params=dict(d_wording="Birch", b_plate_width=120))
    storage = step("storage.get", plugin="sign-maker")
    measure = step("inspect.measure")
    create = [first, second]
    one, two, saved, model = cli_steps(cli, directory, create + [storage, measure])
    old, untouched = saved["document"]["signs"]
    assert old["settings"]["d_wording"] == "Oak"
    assert untouched["settings"]["d_wording"] == "Birch"
    assert old["features"][-1] == int(one["result"]["sign_id"])
    params = dict(old["settings"], sign_id=one["result"]["sign_id"], d_wording="Maple", b_plate_width=75)
    apply = step("plugin.run", **dict(invocation, entry="apply-sign-changes"), params=params)
    changed, after, actual = cli_steps(cli, directory, create + [apply, storage, measure])[-3:]
    other, new = after["document"]["signs"]
    assert other == untouched and new["settings"]["d_wording"] == "Maple"
    assert new["features"][-1] == int(changed["result"]["sign_id"])
    assert actual["body_count"] == model["body_count"] == 4
    widths = sorted(round(b["bbox"]["max"][0] - b["bbox"]["min"][0], 5)
                    for b in actual["bodies"] if b["name"].startswith("Plate"))
    assert widths == [75, 120], widths
    for steps, expected in [(create + [apply, apply], "No editable sign"),
                            (create + [step("timeline.delete", features=old["features"]), apply],
                             "features are still together")]:
        script = directory / "stale.json"
        script.write_text(json.dumps(steps))
        rejected = subprocess.run([cli, "run", str(script), "--results"], capture_output=True, text=True)
        assert rejected.returncode and expected in rejected.stderr, rejected.stderr
    print("Passed earlier sign edit, unchanged second sign, stale form and missing feature checks")

    # Exercise the actual ribbon entry, including the saved-value hook.
    edit = dict(invocation, entry="edit-sign")
    select = dict(sign_id=one["result"]["sign_id"], d_wording="Ash")
    preview = step("plugin.run", **edit, params=select, preview=True)
    reply, shown = cli_steps(cli, directory, [first, preview, measure])[-2:]
    assert reply["result"]["preview"] and reply["result"]["wording"] == "Ash"
    assert {b["name"] for b in shown["bodies"]} == {"Sign preview plate", "Sign preview text"}
    update = step("plugin.run", **edit, params=select)
    reply, after, actual = cli_steps(cli, directory, create + [update, storage, measure])[-3:]
    other, new = after["document"]["signs"]
    assert other == untouched and new["settings"]["d_wording"] == "Ash"
    assert new["settings"]["b_plate_width"] == 90 and "loaded_sign" not in new["settings"]
    assert actual["body_count"] == 4 and all("preview" not in b["name"] for b in actual["bodies"])
    print("Passed live Edit Sign preview, stored width, colour bodies and committed names")


def check_round_signs(cli, directory, invocation):
    base = dict(h_backing="Round", round_diameter=110, c_plate_thickness=3,
                c_screw_hole_diameter=5, c_screw_hole_count=4, c_screw_hole_1="top-left",
                c_screw_hole_2="top-right", c_screw_hole_3="bottom-left", c_screw_hole_4="bottom-right",
                d_wording="Fête & Co. 88", d_line_2="Gjøvik • ÅØ", d_line_3="B8 & Q",
                e_font_family="Georgia", e_font_2="Arial Black", e_font_3="Times New Roman")
    for params, preview in [
        (base, False),
        (dict(base, auto_fit=False, line_1_size=5, line_2_size=6, line_3_size=9), True),
        (dict(h_backing="Round", round_diameter=70, d_wording="WAVE 88",
              d_line_2="pgy & j", e_font_family="Arial", f_bold=True, c_screw_hole_count=2, c_screw_hole_diameter=4), True),
        (dict(h_backing="Round", round_layout="Straight", round_diameter=60,
              d_wording="A & B", d_line_2="Q8", c_screw_hole_count=1, c_screw_hole_diameter=3), False),
        (dict(h_backing="Round", round_diameter=42, d_wording="B8", g_font_height=3), False),
    ]:
        r, m, drilling, doc, geometry = cli_steps(cli, directory, [
            step("plugin.run", **invocation, params=params, preview=preview),
            step("inspect.measure"), step("inspect.holes"),
            step("document.inspect", timeline="summary", bodies=False),
            step("sketch.inspect", sketch=3)])
        result = r["result"]
        if params.get("auto_fit") is False:
            assert result["line_heights_mm"] == [5, 6, 9]
            assert [link["source"]["height"] for link in geometry["links"] if link["kind"] == "text"] == [5, 6, 9]
        check_raised_text(m, doc)
        assert len(m["bodies"]) == 2 and all(b["closed"] for b in m["bodies"])
        plate = next(b for b in m["bodies"] if b["name"] == "Plate")
        radius, hole = params["round_diameter"]/2, params.get("c_screw_hole_diameter", 0)/2
        count = params.get("c_screw_hole_count", 0)
        expected = math.pi * (radius**2-count*hole**2) * params.get("c_plate_thickness", 0.8)
        assert math.isclose(plate["volume_mm3"], expected, rel_tol=1e-6)
        holes = [h for h in drilling["holes"] if h["body"] == "Plate"]
        assert len(holes) == count and all(h["through"] for h in holes)
        for h in holes:
            xy = h["center"][:2]
            assert math.isclose(h["diameter"], hole*2)
            assert math.isclose(math.hypot(*xy) + hole, radius-2, abs_tol=1e-6)  # inspect.holes rounds to six decimals
            assert any(math.dist(xy, c) < 1e-6 for c in result["hole_centers_mm"])
        points = {}
        for point in geometry["points"]:
            if point.get("link"):
                xy = point["at"]
                points.setdefault(point["link"], []).append(xy)
                assert math.hypot(*xy) <= radius-2+1e-6
                assert all(math.dist(xy, h["center"][:2]) >= hole+1.5-1e-6 for h in holes)
        assert points
        guides = [c for c in geometry["curves"] if c.get("construction") and c["type"] == "arc"]
        curved = params.get("round_layout") != "Straight"
        assert len(guides) == (1 + bool(params.get("d_line_2")) if curved else 0)
        if curved:
            top = points["j1"]
            assert min(y for x,y in top) >= 0.5-1e-6
            assert top[0][0] < top[-1][0], "Upper line reversed"
            if params.get("d_line_2"):
                lower = points["j2"]
                assert max(y for x,y in lower) <= -0.5+1e-6 and lower[0][0] < lower[-1][0]
            if params.get("d_line_3"):
                mid = points["j3"]
                assert min(y for x,y in top)-max(y for x,y in mid) >= 1-1e-6
                assert min(y for x,y in mid)-max(y for x,y in lower) >= 1-1e-6
        print(f"Passed round sign {radius*2} mm, {count} through holes, {len(guides)} arcs, preview={preview}")


    first = step("plugin.run", **invocation, params=dict(h_backing="Round", round_diameter=75,
                 d_wording="TOP", d_line_2="BASE", c_screw_hole_count=2))
    original, = cli_steps(cli, directory, [first])
    edit = dict(invocation, entry="edit-sign")
    selection = dict(sign_id=original["result"]["sign_id"], round_diameter=90)
    change = step("plugin.run", **edit, params=dict(selection, h_backing="Round", d_line_3="88"))
    _, updated, model = cli_steps(cli, directory, [first, change, step("inspect.measure")])
    assert updated["result"]["wording"] == "TOP\nBASE\n88"
    assert updated["result"]["diameter_mm"] == 90 and model["body_count"] == 2
    sizes = dict(auto_fit=False, line_1_size=7, line_2_size=5, line_3_size=12)
    manual = step("plugin.run", **edit, params=dict(selection, h_backing="Round", d_wording="TOP",
                                                   d_line_2="BASE", d_line_3="88", **sizes))
    _, changed, saved = cli_steps(cli, directory, [first, manual, step("storage.get", plugin="sign-maker")])
    assert changed["result"]["line_heights_mm"] == [7, 5, 12]
    settings = saved["document"]["signs"][0]["settings"]
    assert all(settings.get(k) == v for k, v in sizes.items()), settings
    storage = step("storage.get", plugin="sign-maker")
    preview = step("plugin.run", **edit, preview=True, params=dict(
        settings, sign_id=changed["result"]["sign_id"], line_3_size=14))
    _, _, before, shown, after = cli_steps(cli, directory, [first, manual, storage, preview, storage])
    assert shown["result"]["line_heights_mm"] == [7, 5, 14] and before == after
    # A blank second line must not make line 3 inherit line 2's size.
    for shape in ["Rectangle", "Round"]:
        params = dict(sizes, h_backing=shape, round_layout="Straight", a_plate_height=55,
                      b_plate_width=110, d_wording="TOP", d_line_3="88", d_spacing=2)
        _, sketch = cli_steps(cli, directory, [step("plugin.run", **invocation, params=params),
                                                step("sketch.inspect", sketch=3)])
        assert [x["source"]["height"] for x in sketch["links"] if x["kind"] == "text"] == [7, 12]
        top, bottom = [[p["at"][1] for p in sketch["points"] if p.get("link") == key] for key in ("j1", "j2")]
        assert math.isclose(min(top) - max(bottom), 2, abs_tol=1e-6)
    for commands, reason in [
        ([first, step("plugin.run", **edit, params=dict(selection, h_backing="Round", **sizes))],
         "Include both the wording and size"),
        ([step("plugin.run", **invocation, params=dict(sizes, h_backing="Round", round_diameter=60,
               d_wording="W" * 20))], "Too long for the arc"),
        ([step("plugin.run", **invocation, params=dict(sizes, d_wording="A", d_line_3="B",
               a_plate_height=10))], "Lettering needs"),
        ([first, step("plugin.run", **edit, params=selection)], "h_backing"),
        ([step("plugin.run", **invocation, params=dict(h_backing="Round", c_screw_hole_count=2,
               c_screw_hole_2="left"))], "distinct mounting"),
        ([step("plugin.run", **invocation, params=dict(h_backing="Round", round_diameter=22,
               c_screw_hole_count=1, c_screw_hole_diameter=10))], "distinct mounting"),
    ]:
        script = directory / "invalid-round.json"
        script.write_text(json.dumps(commands))
        rejected = subprocess.run([cli, "run", str(script), "--results"], capture_output=True, text=True)
        assert rejected.returncode and reason in rejected.stderr, rejected.stderr
    print("Passed round edits, missing shape, duplicate and oversized hole checks")


def check_fit_feedback(cli, directory, invocation):
    narrow = dict(b_plate_width=28, a_plate_height=43, sizing="Manual", line_1_size=10,
                  d_wording="Welcome", weight="Regular")
    wide = dict(narrow, b_plate_width=100)
    def create(params, preview=True):
        return step("plugin.run", **invocation, params=params, preview=preview)

    for fields, expected in [
        (narrow, "line_1_size"),
        (dict(narrow, h_backing="Contour"), "line_1_size"),
        (dict(narrow, h_backing="Round", round_diameter=60, line_1_size=25), "line_1_size"),
        (dict(wide, a_plate_height=10, d_line_2="ALL", line_2_size=8), "sizing"),
    ]:
        reply, = cli_steps(cli, directory, [create(fields)])
        result = reply["result"]
        assert result["geometry"] == "fit_warning" and result["field"] == expected, result
    valid, = cli_steps(cli, directory, [create(wide)])
    assert valid["result"]["geometry"] == "solid"
    bold = dict(wide, weight="Bold", e_font_family="Liberation Sans")
    for sample in [bold, dict(bold, h_backing="Round", round_layout="Curved",
                             round_diameter=120, d_line_2="ALL", e_font_2="Liberation Sans")]:
        for preview in (True, False):
            reply, = cli_steps(cli, directory, [create(sample, preview)])
            assert reply["result"].get("geometry") != "fit_warning", reply
    first = create(wide, False)
    original, = cli_steps(cli, directory, [first])
    edit = dict(invocation, entry="edit-sign")
    params = dict(narrow, sign_id=original["result"]["sign_id"])
    storage = step("storage.get", plugin="sign-maker")
    _, before, warning, after = cli_steps(cli, directory, [
        first, storage, step("plugin.run", **edit, params=params, preview=True), storage])
    assert before == after and warning["result"]["geometry"] == "fit_warning"
    saved = before["document"]["signs"][0]["settings"]
    assert saved["auto_fit"] is False and saved["f_bold"] is False
    for steps in [[create(narrow, False)], [first, step("plugin.run", **edit, params=params)]]:
        script = directory / "oversize.json"
        script.write_text(json.dumps(steps))
        refused = subprocess.run([cli, "run", str(script), "--results"], capture_output=True, text=True)
        assert refused.returncode and "Too wide" in refused.stderr, refused.stderr
    print("Passed fit previews, recovery, storage and create/edit refusal")


def check_lettering_styles(cli, directory, invocation):
    def create(style, **extra):
        params = dict(d_wording="F", lettering_style=style, j_relief=0.6, **extra)
        return step("plugin.run", **invocation, params=params)

    # A single left hole shifts the available lettering area, not the frame.
    for style in ("Raised", "Mirrored stamp"):
        reply, model = cli_steps(cli, directory, [
            create(style, c_screw_hole_count=1, c_screw_hole_1="left", i_border="Single Line"),
            step("inspect.measure")])
        box = next(b["bbox"] for b in model["bodies"] if b["name"] == "Text")
        assert abs(box["min"][0] + box["max"][0]) < 1e-6, box
        assert reply["result"]["lettering_style"] == style
    moments = []
    for style in ("Raised", "Mirrored stamp"):
        _, model = cli_steps(cli, directory, [create(style), step("inspect.measure")])
        text = next(b for b in model["bodies"] if b["name"] == "Text")
        moments.append(text["center_of_mass"])
    x, y, z = moments[0]
    assert abs(x) > 0.01 and math.dist([-x, y, z], moments[1]) < 1e-5, moments
    for style in ("Engraved", "Flush inlay"):
        initial = create(style, magnet_count=1, magnet_size="6x2", i_border="Double Line")
        reply, model, saved = cli_steps(cli, directory, [
            initial, step("inspect.measure"), step("storage.get", plugin="sign-maker")])
        params = saved["document"]["signs"][0]["settings"]
        assert params["lettering_style"] == style
        bodies = {b["name"]: b for b in model["bodies"]}
        assert set(bodies) == ({"Plate", "Border", "Text"} if style == "Flush inlay" else {"Plate", "Border"})
        top = bodies["Plate"]["bbox"]["max"][2]
        assert math.isclose(top, reply["result"]["slicer_pause_height_mm"] + 1.4)
        assert math.isclose(bodies["Border"]["bbox"]["min"][2], top)
        if "Text" in bodies:
            assert math.isclose(bodies["Text"]["bbox"]["min"][2], top - 0.6)
            assert math.isclose(bodies["Text"]["bbox"]["max"][2], top)
        edit = dict(invocation, entry="edit-sign")
        change = dict(sign_id=reply["result"]["sign_id"], lettering_style="Mirrored stamp")
        _, updated, after = cli_steps(cli, directory, [
            initial, step("plugin.run", **edit, params=change), step("inspect.measure")])
        assert updated["result"]["lettering_style"] == "Mirrored stamp"
        assert len(after["bodies"]) == 2
    print("Passed reflection, asymmetric mounting, magnet roofs, independent borders and style edits")


def check_sections(declared):
    keys = list(declared["$defs"])
    style = declared["$defs"]["lettering_style"]
    assert style["default"] == "Raised"
    assert [item["const"] for item in style["oneOf"]] == ["Raised", "Engraved", "Flush inlay", "Mirrored stamp"]
    assert keys.index("lettering_style") == keys.index("sizing") + 1
    assert declared["$defs"]["auto_fit"]["default"] is True
    assert declared["$defs"]["sizing"]["x-solidcraft-section"] == "Lettering"
    for key, default in [("sizing", "Auto fit"), ("pieces", "Joined"), ("weight", "Regular")]:
        assert declared["$defs"][key]["default"] == default
        assert declared["$defs"][key]["type"] == "string"
    assert [(field["x-solidcraft-section"], field["x-solidcraft-section-open"])
            for field in declared["$defs"].values() if "x-solidcraft-section" in field] == [
                ("Backing & style", False), ("Dimensions & mounting", False),
                ("Embedded magnets", False), ("Lettering", False), ("Colours", False)]
    # SolidCraft ends a folded section even at a hidden heading. Keep one
    # shape-independent heading and all mounting fields together in every form.
    for entry in declared["runtime"]["entries"]:
        form = entry["input_schema"]
        assert form["x-solidcraft-sections"] == "collapsible"
        assert form["x-solidcraft-field-order"] == "declared"
        fields = form["properties"]
        assert [k for k in fields if k in declared["$defs"]] == keys
        for i, (text, font) in enumerate([("d_wording", "e_font_family"), ("d_line_2", "e_font_2"),
                                           ("d_line_3", "e_font_3")], 1):
            size = f"line_{i}_size"
            assert keys[keys.index(font) + 1] == size
            condition = {"all": [{"field": "sizing", "eq": "Manual"}, {"not": {"field": text, "eq": ""}}]}
            if entry["name"] == "edit-sign":
                condition = {"all": [{"not": {"field": "sign_id", "eq": ""}}, condition]}
            actual = {**declared["$defs"][size], **fields[size]}
            assert actual["x-solidcraft-visible-when"] == condition
        assert "x-solidcraft-visible-when" not in declared["$defs"]["c_plate_thickness"]
        assert fields["c_plate_thickness"].get("x-solidcraft-visible-when") == (
            {"not": {"field": "sign_id", "eq": ""}} if entry["name"] == "edit-sign" else None)
        section = None
        for key, prop in fields.items():
            resolved = {**declared["$defs"].get(key, {}), **prop}
            section = resolved.get("x-solidcraft-section", section)
            if key.startswith(("c_", "ring_", "stake_")) or key in ("round_diameter", "a_plate_height", "b_plate_width"):
                assert section == "Dimensions & mounting", (entry["name"], key)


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
    for entry in (create, launch_edit, apply_edit):
        for key in declared["$defs"]:
            assert entry["input_schema"]["properties"][key]["$ref"] == "#/$defs/" + key
    assert "x-solidcraft-preview" not in launch_edit["input_schema"]
    assert "x-solidcraft-preview" not in declared["runtime"]["entries"][0]["input_schema"]
    assert "solid.combine" not in declared["runtime"]["commands"]
    assert "plugin.preview" in declared["runtime"]["commands"]
    schema = declared["runtime"]["entries"][0]["input_schema"]
    assert schema["x-solidcraft-field-order"] == "declared"
    keys = [k for k in schema["properties"] if k in declared["$defs"]]
    assert keys == list(declared["$defs"])
    check_sections(declared)
    for field in ("sign_type", "h_backing", "round_layout", "lettering_style",
                  "k_plate_preset", "m_accent_preset"):
        options = declared["$defs"][field]["oneOf"]
        key = "x-solidcraft-swatch" if field.endswith("_preset") else "x-solidcraft-image"
        assert len({option[key] for option in options}) == len(options)
        for option in options:
            if key == "x-solidcraft-swatch":
                assert option[key] == "swatches/" + option["const"].lower().strip("#") + ".png"
    assert "user-storage@0.1" in declared["capabilities"]
    for entry in (create, launch_edit):
        props = entry["input_schema"]["properties"]
        heading = props["favourite" if entry is create else "favourite_action"]
        assert heading["x-solidcraft-section"] == "Favourites"
        assert heading["x-solidcraft-section-open"] is False
    assert keys[:6] == ["sign_type", "h_backing", "i_border", "h_outline_width", "pieces", "h_bridge_width"]
    quality = declared["$defs"]["h_contour_quality"]
    assert quality["enum"] == ["Automatic", "Standard", "Fine", "Smooth"]
    assert quality["default"] == "Automatic"
    assert quality["x-solidcraft-visible-when"] == {"field": "h_backing", "eq": "Contour"}
    options = border_options(declared)
    assert [option["const"] for option in options] == list(styles)
    with ZipFile(archive) as packaged:
        for icon in package_artwork(declared):
            assert packaged.namelist().count(icon) == 1
            assert packaged.read(icon) == (PACKAGE / icon).read_bytes()
    with TemporaryDirectory(dir=ROOT / "dist") as scratch:
        directory = Path(scratch)
        installer, = cli_steps(cli, directory, [
            step("plugin.install", path=str(archive), dry_run=True),
        ])
        permissions = installer["permissions"]
        assert not permissions["command_groups"] and not permissions["files"], permissions
        inspected, = cli_steps(cli, directory, [step("plugin.inspect", path=str(PACKAGE))])
        check_favourites(cli, directory, dict(path=str(PACKAGE), approval=inspected["approval"],
                                               entry="create-sign"))
        check_lettering_styles(cli, directory, dict(path=str(PACKAGE), approval=inspected["approval"],
                                                     entry="create-sign"))
        check_fit_feedback(cli, directory, dict(path=str(PACKAGE), approval=inspected["approval"],
                                                entry="create-sign"))
        check_round_signs(cli, directory, dict(path=str(PACKAGE), approval=inspected["approval"],
                                               entry="create-sign"))
        check_edit_selection(cli, directory, dict(path=str(PACKAGE), approval=inspected["approval"],
                                                  entry="create-sign"))
        check_presets(cli, directory, dict(path=str(PACKAGE), approval=inspected["approval"],
                                           entry="create-sign"))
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
            reply, model, document = cli_steps(cli, directory, [
                step("plugin.run", path=str(PACKAGE), approval=inspected["approval"],
                     entry="create-sign", params=dict(
                         i_border=border, b_plate_width=width, a_plate_height=height, d_wording=wording,
                     )),
                step("inspect.measure"), step("document.inspect", timeline="summary", bodies=False),
            ])
            check_raised_text(model, document)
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
        for style in ["Art Deco", "Dash Frame", "Rivet Frame", "Offset Corners"]:
            params = dict(i_border=style, b_plate_width=165, a_plate_height=68,
                          d_wording="Bi", d_line_2="O8", d_line_3="j!", d_spacing=3,
                          e_font_family="Georgia", e_font_2="Arial Black")
            reply, model, document = cli_steps(cli, directory, [
                step("plugin.run", path=str(PACKAGE), approval=inspected["approval"],
                     entry="create-sign", params=params),
                step("inspect.measure"), step("document.inspect", timeline="summary", bodies=False),
            ])
            check_raised_text(model, document)
            assert model["body_count"] == 2 and reply["result"]["wording"] == "Bi\nO8\nj!"
            assert sum(row["type"] == "ExtrudeFeature" for row in document["timeline"]) == 2
            print(f"Passed three lines with {style} and no timeline warnings")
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
        # Inspect the extrusions themselves, including the cylindrical bores.
        def contour_case(label, fields, count, expect_spline, preview=False):
            positions = (["left", "right"] if count == 2 else
                         ["top-left", "top-right", "bottom-left", "bottom-right"][:count])
            params = dict(h_backing="Contour", b_plate_width=165, a_plate_height=68,
                          c_plate_thickness=3, c_screw_hole_diameter=4,
                          c_screw_hole_count=count, c_screw_hole_placement="outside",
                          **{f"c_screw_hole_{i}": v for i, v in enumerate(positions, 1)}, **fields)
            reply, model, drilling, document = cli_steps(cli, directory, [
                step("plugin.run", path=str(PACKAGE), approval=inspected["approval"],
                     entry="create-sign", params=params, preview=preview),
                step("inspect.measure"), step("inspect.holes"),
                step("document.inspect", timeline="summary", bodies=False),
            ])
            check_raised_text(model, document)
            result = reply["result"]
            assert result["contour_quality"] == fields.get("h_contour_quality", "Automatic")
            assert (result["spline_count"] > 0) == expect_spline, result
            assert all(b["closed"] for b in model["bodies"]), model
            plates = [b for b in model["bodies"] if b["name"].startswith("Plate")]
            assert len(plates) == result["backing_pieces"]
            if fields.get("h_join_backing", True):
                assert len(plates) == 1
            else:
                assert len(plates) > 1
            holes = [h for h in drilling["holes"] if h["body"].startswith("Plate")]
            assert len(holes) == count, holes
            assert all(h["through"] and math.isclose(h["diameter"], 4, abs_tol=1e-5)
                       and math.isclose(h["depth"], 3, abs_tol=1e-5) for h in holes), holes
            print(f"Passed {label}, {result['spline_count']} splines, {count} through holes")
            return result, sorted(h["center"] for h in holes)

        variants = {}
        for mode in quality["enum"]:
            variants[mode] = contour_case(mode, dict(d_wording="Fáilte & Co.",
                h_contour_quality=mode), 2, mode in ("Automatic", "Smooth"))
        assert variants["Fine"][0]["outline_vertices"] > variants["Standard"][0]["outline_vertices"]
        for mode in ("Automatic", "Smooth"):
            assert all(math.dist(a, b) < 1e-4 for a, b in
                       zip(variants["Fine"][1], variants[mode][1]))
        complex_text = dict(d_wording="Makers & Co.", d_line_2="CRAFT", d_line_3="Est. 1987",
                            d_spacing=4)
        final = contour_case("three lines and four tabs", complex_text, 4, True)
        preview = contour_case("three lines and four tabs preview", complex_text, 4, True, True)
        assert final[1] == preview[1]
        contour_case("detached dots", dict(d_wording="i j !", h_join_backing=False,
                                          h_outline_width=0.8), 2, True)
        contour_case("sharp turns", dict(d_wording="WAVY 8@#%", h_outline_width=1.2), 2, True)
        # Many sharp turns exceed the Automatic spline budget. Keep the sketch
        # report within the host's 1 MiB command limit even on SolidCraft 0.76.
        contour_case("automatic fallback", dict(d_wording="WORKSHOP 01234",
                     d_line_2="ABCDEFGHIJKLMNO", d_line_3="01234 Workshop",
                     h_outline_width=1), 0, False)
        if subprocess.check_output([cli, "--version"], text=True).strip() == "solidcraft-cli 0.74.0":
            contour_case("long automatic fallback", dict(d_wording="WORKSHOP 0123456789",
                         d_line_2="ABCDEFGHIJKLMNOPQRSTUVWXYZ", d_line_3="0123456789 Workshop",
                         h_outline_width=1), 0, False)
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
    for entry in manifest["runtime"]["entries"]:
        action = "Create Sign" if entry["name"] == "create-sign" else "Edit Sign"
        expected = f"{action} · v{version}"
        if entry["input_schema"].get("title") != expected:
            parser.error(f"Update the {entry['name']} dialog title to {expected!r}")
    archive = dist / f"sign-maker-{version}.zip"
    with ZipFile(archive, "w", ZIP_DEFLATED) as output:
        for item in (MANIFEST, MODULE):
            output.write(item, item.name)
        for icon in package_artwork(manifest):
            output.write(PACKAGE / icon, icon)
    if args.check_with:
        check(args.check_with, archive)
    print(archive)


if __name__ == "__main__":
    main()
