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
        ("VALIDATION", "for (field, value, min, max) in [", "let wording = self.wording"),
        ("BACKING", "self.thickness = self.thickness.max(pockets.pause_height", ";"),
    ]:
        first = source.index(start)
        code = source[first:source.index(stop, first)]
        if marker == "BACKING":
            code = code.replace("self.", "sign.") + ";"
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


def equal(a, b):
    if a == b:
        return True
    x, y = a.split(","), b.split(",")
    return (x[0] == y[0] == "ok" and len(x) == len(y)
            and all(math.isclose(float(i), float(j), rel_tol=0, abs_tol=1e-8)
                    for i, j in zip(x[1:], y[1:])))


def main():
    BUILD.mkdir(exist_ok=True)
    rust, blood = (BUILD / (name + EXT) for name in ("reference", "core"))
    original = reference()
    subprocess.run(["rustc", "--edition=2021", original, "-o", rust], check=True)
    subprocess.run(["blood", "build", "-o", blood], cwd=ROOT, check=True)
    rows = list(cases())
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
        if b.startswith("ok,"):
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
    print(f"{len(rows)} cases: {len(rows)-errors} matches, {errors} unexpected")
    return int(errors != 0)


if __name__ == "__main__":
    raise SystemExit(main())
