# SignMaker Core

Experimental Blood calculator for rectangular sign magnets, keyring holes and labels, plant marker stakes and round sign layouts. The SolidCraft plugin still runs entirely in Rust and WebAssembly. Installing the plugin requires none of these developer tools.

## Run the comparison

From this directory with Blood 0.0.25, Python 3.10+ and rustc (2021 edition support) on PATH, run the following commands. Native compilation also requires a working linker.

```sh
blood test
blood check
blood lint
python compare.py
```

The Python driver builds the CLI and a temporary Rust program under ignored `build/`. It extracts the dimension checks, pocket functions, constants and backing adjustment from [the plugin](../plugin/src/lib.rs) into a minimal harness. If function boundaries change, review the extraction markers. No plugin files are modified.

The driver compares rejection fields, disabled state, pocket diameter, depth, floor, ceiling, backing thickness and every ordered centre coordinate within 0.00000001 mm. It feeds both programs the same precomputed screw centres. For keyrings and markers the harness imports [the Rust placement module](../plugin/src/presets.rs) directly and compares all six output dimensions. The checks cover label bounds and margins but leave screw placement, glyphs, borders, CAD solids, the dialog and printing to other tests.

### Round signs

For v0.5.12, run `python verify_round.py` after building the plugin and running `python compare.py`. It checks all four styles with automatic and manual sizes. The Blood `depth` check compares the requested depth and backing to measured horizontal faces, including the roof above a 6 × 2 mm magnet pocket in a rectangular sign. Engraved and flush styles must leave at least 0.8 mm of material. The separate `outline` check uses a radial bound that remains unchanged by the stamp reflection.

For v0.5.11, `verify_round.py` runs the three-font, four-hole example with automatic fitting and with 5, 6 and 9 mm manual sizes. It reads native sketch text heights and sends each linked control point to Blood. The `outline` check measures the radial envelope, confirms that the centre line is centred, checks the gap to each arc and reports a lower bound for the distance to the hole edges. The clearance bound assumes mounted discs with holes inset 2 mm from the rim.

For v0.5.9 all 2,961 Rust and Blood cases matched, including 1,035 round cases. The round tests exercise disc diameter, hole counts, compass directions, edge distances, duplicate positions, initial arc height, font caps and guide radius. The two programs use the same supplied width-to-height ratio. SolidCraft measures the selected font and the plugin reduces the height if the transformed outline extends beyond its band.

After `python compare.py`, run `python verify_round.py` with the built plugin and SolidCraft CLI available. This compares the measured centres of four through holes and both native construction arcs against Blood. It checks all linked outline points against the radius calculated by Blood. The 110 mm example used a 35.34 mm guide radius and a 46.5 mm safe radius.

### Results for plugin 0.5.7

All 1,926 cases matched on Windows. The 1,073 magnet cases are joined by 557 keyring and 296 marker cases. These cover nonfinite inputs, dimension limits, exact fits, both hole positions, both taper limits and seeded fractional dimensions.

### Keyrings and plant markers

After running the comparison, try these examples in PowerShell. All dimensions are in millimetres relative to the plate centre.

```powershell
'keyring,60,24,4,left' | ./build/core.exe
'marker,60,24,10,90' | ./build/core.exe
```

* `keyring,width,height,diameter,left` also accepts `right`. The output is `ok,hole_x,hole_y,text_left,text_bottom,text_right,text_top`.
* `marker,width,height,stake_width,length` returns `ok,stem_left,stem_right,plate_bottom,tip_start_y,tip_end_y,text_inset`. Length runs from the bottom of the plate to the end of the point.

Both formats return `error,input` for invalid dimensions.

### Results for plugin 0.5.4

All 1,073 cases matched on Windows. The suite includes six distinct configurations from the plugin build tests, boundary cases and 1,000 seeded layouts. The comparison also checks plate walls, pocket separation, screw clearance and cover thickness independently of coordinate agreement.

The five exact fits rejected by 0.5.3 now pass. For example, a 10 mm magnet needs a 10.4 mm pocket and two 0.8 mm walls. Floating-point subtraction can leave a tiny negative span. Both implementations now tolerate roundoff and clamp the span to zero. A width of 11.999 mm still fails.

## Calculate a magnet layout

After running the comparison, try this in PowerShell.

```powershell
'25,24,0.8,6,6x2,0,0,0,0' | ./build/core.exe
```

Each input line contains comma-separated numbers and a size token in this order. All distances are millimetres.

```text
width,height,backing,count,size,custom_diameter,custom_thickness,pause,screw_radius[,x,y]...
```

Use 6x2, 8x3, 10x3 or custom. A zero pause selects automatic height. Supply already validated screw positions relative to the plate centre. The CLI reads a batch of up to 16 MiB from standard input until EOF.

Each line returns `off`, `error,field`, or `ok,diameter,depth,floor,ceiling,backing` followed by x,y pairs. The example creates two rows of three pockets with a 3.2 mm ceiling and 4 mm finished backing.
