"""Build the two native programs and compare their outputs. No CAD host required."""
from pathlib import Path
import math
import os
import random
import subprocess

ROOT = Path(__file__).resolve().parent
BUILD = ROOT / "build"
EXT = ".exe" if os.name == "nt" else ""


def reference():
    source = (ROOT.parent / "plugin/src/lib.rs").read_text(encoding="utf-8")
    wrapper = (ROOT / "reference.rs.in").read_text(encoding="utf-8")
    for marker, start, stop in [
        ("POCKETS", "struct MagnetPockets {", "struct PlateLayout"),
        ("CONSTANTS", "const MAGNET_WALL:", "fn timeline("),
        ("FUNCTIONS", "fn magnet_dimensions(", "fn hole_directions("),
        ("VALIDATION", "for (field, value, min, max) in [", "self.thickness = backing_height"),
        ("BACKING", "self.thickness = backing_height(self.thickness, pockets.pause_height", ";"),
    ]:
        first = source.index(start)
        code = source[first:source.index(stop, first)]
        if marker == "BACKING":
            code = code.replace("self.cut_depth()", "0.0").replace("self.", "sign.") + ";"
        wrapper = wrapper.replace("// " + marker, code)
    path = BUILD / "reference.rs"
    path.write_text(wrapper, encoding="utf-8")
    return path


def cases():
    # Mirror six distinct measured configurations in plugin/build.py.
    for count, size, depth, pause, width, thickness in [
        (1, "6x2", 2, 3.2, 63, 5), (2, "10x3", 3, 0, 63, 0.8),
        (2, "custom", 2.5, 4, 63, 5), (3, "custom", 5, 0, 63, 0.8),
        (6, "6x2", 2, 0, 25, 0.8), (32, "6x2", 2, 0, 105, 0.8),
    ]:
        yield (width, 24, thickness, count, size, 7, depth, pause, 0)
    base = [63, 24, 2, 1, "custom", 6, 2, 0, 2]
    for index, values in enumerate([
        [4.99, 5, 1000, 1001], [4, 5, 1000, 1001], [0.19, 0.2, 100, 101],
        range(34), ["bad", "8x3"], [1.99, 2, 25, 25.01], [0.49, 0.5, 10, 10.1],
        [-1, 2.999, 3, 3.2, 99.2, 99.21],
    ]):
        for value in values:
            row = base.copy()
            row[index] = value
            yield tuple(row)
    yield (*base, 0, 0)
    yield (25, 24, 2, 5, "6x2", 0, 0, 0, 2, -8.5, -8, 8.5, 8)
    for width in [11.999, 12, 12.001]:
        yield (width, 24, 2, 1, "10x3", 0, 0, 0, 0)
    rng = random.Random(303)
    for _ in range(1000):
        w, h = rng.randint(8, 180), rng.randint(8, 80)
        holes = [v for _ in range(rng.randrange(5)) for v in
                 (rng.uniform(-w/2, w/2), rng.uniform(-h/2, h/2))]
        yield (w, h, rng.uniform(0.2, 8), rng.randint(1, 32),
               rng.choice(["custom", "6x2", "8x3", "10x3"]),
               rng.uniform(2, 25), rng.uniform(0.5, 10), 0, 1.5, *holes)


def preset_cases():
    for base, limits in [
        (["keyring", 60, 24, 4, "left"], [(5, 1000), (5, 1000), (3, 8)]),
        (["marker", 60, 24, 10, 90], [(5, 1000), (5, 1000), (6, 24), (30, 200)]),
    ]:
        for i, (low, high) in enumerate(limits, 1):
            for value in (low-.001, low, high, high+.001, "NaN", "inf", "-inf"):
                row = base.copy()
                row[i] = value
                yield tuple(row)
    for delta in (-.001, 0, .001):
        for side in ("left", "right"):
            for diameter in (3, 4.5, 8):
                yield ("keyring", diameter+10.5+delta, diameter+4, diameter, side)
                yield ("keyring", 60, diameter+4+delta, diameter, side)
        for stake in (6, 12, 24):
            yield ("marker", stake+8+delta, 5, stake, 200)
            yield ("marker", 32, 50, stake, 4.5*stake+delta)
    rng = random.Random(507)
    for _ in range(250):
        w, h = rng.uniform(5, 150), rng.uniform(5, 80)
        diameter = rng.uniform(3, 8)
        for side in ("left", "right"):
            yield ("keyring", w, h, diameter, side)
        yield ("marker", w, h, rng.uniform(6, 24), rng.uniform(30, 200))


def check_preset(row, result):
    kind, w, h, size, last = row
    valid = 5 <= float(w) <= 1000 and 5 <= float(h) <= 1000
    if kind == "keyring":
        valid = valid and 3 <= float(size) <= 8 and w >= size+10.5 and h >= size+4
    else:
        valid = valid and 6 <= float(size) <= 24 and 30 <= float(last) <= 200 and w >= size+8
    if not valid:
        assert result == "error,input", (row, result)
        return
    assert result.startswith("ok,"), (row, result)
    values = list(map(float, result.split(",")[1:]))
    if kind == "keyring":
        x, y, left, bottom, right, top = values
        assert y == 0 and (x > 0) == (last == "right")
        assert abs(w/2 - abs(x) - size/2 - 2) < 1e-8
        gap = x-right if x > 0 else left-x
        assert abs(gap - size/2 - 1.5) < 1e-8 and right-left >= 5-1e-8
        assert abs(top + bottom) < 1e-8 and abs(h/2 - top - 2) < 1e-8
    else:
        left, right, bottom, start, end, inset = values
        assert abs(left+right) < 1e-8 and abs(right-left-size) < 1e-8
        assert abs(bottom+h/2) < 1e-8 and abs(bottom-end-last) < 1e-8
        assert abs(start-end-min(last/3, 1.5*size)) < 1e-8
        assert abs(10*inset-min(w, h)) < 1e-8


def equal(a, b):
    if a == b:
        return True
    x, y = a.split(","), b.split(",")
    return (x[0] == y[0] == "ok" and len(x) == len(y)
            and all(math.isclose(float(i), float(j), rel_tol=0, abs_tol=1e-8)
                    for i, j in zip(x[1:], y[1:])))


def round_cases():
    rng = random.Random(590)
    directions = [(1,0), (1,1), (0,1), (-1,1), (-1,0), (-1,-1), (0,-1), (1,-1)]
    for d in [19.99, 20, 28.99, 29, 100, 1000, 1000.01]:
        for bore in [0.99, 1, 5, 50, 50.01]:
            yield ("disc", d, bore, 4, 1, 0, 0, 1)
    for _ in range(1000):
        points = rng.choices(directions, k=rng.randrange(6))
        yield ("disc", rng.uniform(20, 240), rng.uniform(1, 35), rng.uniform(0.25, 45),
               rng.randrange(2), rng.choice([0, 6, 12]), *(v for p in points for v in p))


def check_round(row, result):
    if not result.startswith("ok,"):
        return
    _, d, bore, aspect, centre, cap, *directions = row
    safe, guide, height, *xy = map(float, result.split(",")[1:])
    assert len(xy) == len(directions) <= 8 and safe >= 6
    assert height*aspect <= guide*(2 if centre else 2.55) + 1e-8
    assert 0 < height <= (cap or d)
    points = list(zip(xy[::2],xy[1::2]))
    for i,(x,y) in enumerate(points):
        assert d/2 - math.hypot(x,y) - bore/2 >= 2-1e-8
        assert math.hypot(x,y) - safe - bore/2 >= 1.5-1e-8
        assert all(math.dist((x,y),p) >= bore+1.5-1e-8 for p in points[:i])


def main():
    BUILD.mkdir(exist_ok=True)
    rust, blood = (BUILD / (name + EXT) for name in ("reference", "core"))
    original = reference()
    subprocess.run(["rustc", "--edition=2021", original, "-o", rust], check=True)
    subprocess.run(["blood", "build", "-o", blood], cwd=ROOT, check=True)
    rows = list(cases())
    magnets = len(rows)
    rows.extend(preset_cases())
    presets = len(rows)-magnets
    rows.extend(round_cases())
    data = "".join(",".join(map(str, row)) + "\n" for row in rows)

    def run(program):
        result = subprocess.run([program], input=data, text=True, stdout=subprocess.PIPE, check=True)
        return result.stdout.splitlines()

    errors = 0
    for row, a, b in zip(rows, run(rust), run(blood), strict=True):
        if not equal(a, b):
            errors += 1
            if errors <= 5:
                print("Unexpected:", row, a, b)
        if row[0] == "disc":
            check_round(row, b)
        elif row[0] in ("keyring", "marker"):
            check_preset(row, b)
        elif b.startswith("ok,"):
            diameter, depth, floor, pause, backing, *coords = map(float, b.split(",")[1:])
            radius = diameter / 2
            assert len(coords) == 2 * row[3]
            assert min(floor, backing - pause) >= 0.8 - 1e-8
            points = list(zip(coords[::2], coords[1::2]))
            for i, (x, y) in enumerate(points):
                assert abs(x) + radius + 0.8 <= row[0]/2 + 1e-8
                assert abs(y) + radius + 0.8 <= row[1]/2 + 1e-8
                assert all(math.hypot(x-u,y-v) >= diameter + 0.8 - 1e-8 for u,v in points[:i])
                assert all(math.hypot(x-u,y-v) >= radius + row[8] + 0.8 - 1e-8
                           for u,v in zip(row[9::2],row[10::2]))
            if row[:4] == (12, 24, 2, 1):
                assert points == [(0, 0)]
    print(f"{magnets} magnet, {presets} preset and {len(rows)-magnets-presets} round cases: "
          f"{len(rows)-errors} matches, {errors} unexpected")
    return int(errors != 0)


if __name__ == "__main__":
    raise SystemExit(main())
