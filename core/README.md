# SignMaker Core

Experimental Blood calculator for rectangular signs. The SolidCraft plugin still runs entirely in Rust and WebAssembly. Installing the plugin requires none of these developer tools.

## Run the comparison

From this directory with Blood 0.0.25, Python 3.10+ and rustc (2021 edition support) on PATH, run the following commands. Native compilation also requires a working linker.

```sh
blood test
blood check
blood lint
python compare.py
```

The Python driver builds the CLI and two temporary Rust programs under ignored `build/`. It extracts the dimension checks, pocket functions, constants and backing adjustment from [the plugin](../plugin/src/lib.rs) into a minimal harness. If function boundaries change, review the extraction markers. No plugin files are modified.

The driver compares rejection fields, disabled state, pocket diameter, depth, floor, ceiling, backing thickness and every ordered centre coordinate within 0.00000001 mm. It feeds both programs the same precomputed screw centres. It does not evaluate screw placement, text, borders, CAD solids, the dialog or printing.

### Results for plugin 0.5.3 at cdd093d

On Windows, 1,068 of 1,073 cases matched directly. The suite includes six distinct configurations from the plugin build tests, boundary cases and 1,000 seeded layouts. Five cases were exact fits. All 1,073 matched a second Rust build with only the negative-span rejection threshold changed from zero to −0.00000001 mm.

For example, a 10 mm magnet needs a 10.4 mm pocket and two 0.8 mm walls. In binary floating point, subtracting those from 12 mm leaves about −4.44 × 10⁻¹⁶ mm. Rust rejects that span. Blood tolerates roundoff and clamps the span to zero. A width of 11.999 mm still fails. The driver reports unexpected differences with a nonzero exit code.

## Calculate a layout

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
