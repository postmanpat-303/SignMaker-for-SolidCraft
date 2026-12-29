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

The Python driver builds the CLI and a temporary Rust program under ignored `build/`. It extracts the dimension checks, pocket functions, constants and backing adjustment from [the plugin](../plugin/src/lib.rs) into a minimal harness. If function boundaries change, review the extraction markers. No plugin files are modified.

The driver compares rejection fields, disabled state, pocket diameter, depth, floor, ceiling, backing thickness and every ordered centre coordinate within 0.00000001 mm. It feeds both programs the same precomputed screw centres. It does not evaluate screw placement, text, borders, CAD solids, the dialog or printing.

### Results for plugin 0.5.4

All 1,073 cases matched on Windows. The suite includes six distinct configurations from the plugin build tests, boundary cases and 1,000 seeded layouts. The comparison also checks plate walls, pocket separation, screw clearance and cover thickness independently of coordinate agreement.

The five exact fits rejected by 0.5.3 now pass. For example, a 10 mm magnet needs a 10.4 mm pocket and two 0.8 mm walls. Floating-point subtraction can leave a tiny negative span. Both implementations now tolerate roundoff and clamp the span to zero. A width of 11.999 mm still fails.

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
