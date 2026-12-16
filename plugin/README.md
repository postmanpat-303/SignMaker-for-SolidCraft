# Sign Maker for SolidCraft

A native desktop plugin based on [SignMaker for SolidCraft](https://github.com/postmanpat-303/SignMaker-for-SolidCraft). It adds an editable nameplate to the open design using native sketches, extrusions and appearances. The sign is centred on the XY origin of the active component. Start in a blank design or activate a component intended for the sign.

## Install and use

1. In SolidCraft desktop, open **Preferences → Plugins → Install plugin…** and select `dist/sign-maker-0.5.0.zip`. Confirm replacement if you already have an earlier version installed. The desktop dialog requires a SolidCraft build with the [searchable font field](https://github.com/tangency-labs/solidcraft/pull/19734). Use Sign Maker 0.4.8 on SolidCraft 0.49.1 and earlier.
2. Open **Plugins → Sign Maker → create-sign**. Set Width, Height and Thickness in **Dimensions**, then enter Text under **Lettering**. Open **Font**, type part of an installed family name, then select a match. The default is SolidCraft’s built-in Liberation Sans. **Bold** requires an installed bold face. If SolidCraft reports that the font has no bold face, turn Bold off or choose another font. Set **Font height** to a maximum capital height in millimetres, or leave it at 0 to auto-fit. **Raised depth** sets how far the text and border project above the plate.
3. Expand **Colours** and choose **Backing colour** and **Text colour**. Choose **Custom hex** to show the matching hex field. The text colour also applies to the raised border.
4. Expand **Backing & style**, then open **Border** to see a thumbnail beside each choice (Rectangle shape only). Choose one for the final sign. Click **Create Sign** to add it to the design. Earlier SolidCraft builds label this button **Run**. The plate uses one colour. The raised lettering and any border share the accent colour. The default is a 63 × 15 × 0.8 mm plate with 1 mm raised “Welcome” lettering.

**Compact dialog:** Dimensions and Lettering start expanded; Backing & style and Colours start folded. Click a heading to expand or collapse it. Folded groups retain their values. Custom hex fields are visible only for custom colours. 

**Live 3D preview:** Preview creates separate temporary solids for text, backing and border, simplifies the Follow text backing outline, and skips Boolean joins. Colours are assigned; SolidCraft may tint new preview material according to its graphics preferences. The first successful preview fits the view. Create Sign still creates the full-quality grouped model. Untick Preview if editing complex signs feels slow.

Installation requires no folder path or file access.

| Border | Shape |
| --- | --- |
| None | Plain plate |
| Single Line | One thin rectangular band |
| Double Line | Two thin rectangular bands with a gap |
| Bold Frame | One wide rectangular band |
| Rounded Frame | One thin band with rounded corners |
| Chamfered Frame | One continuous band with clipped corners |
| Capsule Frame | One continuous band with nearly semicircular ends on a wide plate |
| Gallery Corners | Four short, open corner marks |
| Split Frame | Two half-frames with breaks at the top and bottom centre |
| Twin Rails | Two long bars with angled ends |
| Side Brackets | Two upright brackets with short arms |
| Dash Frame | Repeating dashes on all four edges |
| Offset Corners | Four pairs of staggered corner marks |
| Rivet Frame | Two horizontal bars with circular corner accents |
| Art Deco | Two inset bands with pronounced clipped corners |

The plugin sizes the inset, stroke, gap and corner radius from the shorter plate dimension. It measures the SolidCraft text outlines and fits them inside the border opening. Very small signs produce thin strokes, so check your slicer’s preview for your nozzle and print settings.

This first build covers raised signs and two-colour model geometry. Flush inlay, dimension sheets, and the companion app’s slicer-specific 3MF packaging are outside this build.

## Follow text backing (0.5.0)

Choose **Backing & style → Shape → Follow text** to generate a custom backing from the fitted lettering instead of a rectangle. Plate dimensions are the maximum overall size; the contour will normally be smaller. The lettering remains the original SolidCraft text.

- **Outline width:** 0.5–30 mm; controls how far the backing extends from the text.
- **Join pieces:** on by default. Separate letters, words, dots and accents are joined through rounded links only where needed. Turn it off to create individual backing islands.
- **Join width (0 = auto):** 0 automatically makes wider centred connections between words, proportional to their shared height. Dots and accents retain short connections. Set 0.8–20 mm for manual join width. Inspect the result in your slicer; this is not a guarantee of minimum thickness at all intersections.
- Letter counters (e.g. O, B and A) remain visible in the raised text, but are filled on the backing.
- Existing decorative borders apply only to Rectangle; irrelevant controls are hidden automatically. The contour and lettering retain independently assigned colours and heights.

The outline is sampled from SolidCraft's linked line/conic font geometry, offset and united with Clipper2-Rust, then created as native closed sketch polylines and extrusions. Curves on the backing are approximated by short straight segments; the raised lettering uses the native curves. Later manual text changes do not regenerate the backing automatically; generate a new sign instead. One-line text only, as before. Inspect slicer preview and print a test piece before committing to a large sign.

Suggested starting settings: GAMING ROOM, 180 × 45 mm limits, 2.4 mm backing thickness, 1.6 mm raised depth, 2.5 mm outline and automatic join width (0), Navy and Cyan.

v0.5.0 was built and checked with SolidCraft CLI 0.66.0. All 19 rectangular cases, six contour cases, two colour smoke tests and five solid preview cases passed, including a 73 × 40 mm Welcome sign. CLI preview tests measure closed temporary backing and text bodies and confirm the Fit view action. The 180 × 45 mm GAMING ROOM preview took 0.64s versus 1.01s for final creation (including CLI startup and measurement). Simple rectangles showed little speed improvement; desktop responsiveness needs testing. SolidCraft's desktop works on a discarded scratch session, while scripted CLI previews expose their generated bodies for inspection. Live preview rendering was confirmed in the Windows desktop application; physical printing has not been tested.

## Windows custom fonts on older SolidCraft versions

If Windows lists a font but SolidCraft reports it as unknown, it may be installed in your Windows user-font folder. Save your work, quit SolidCraft, then double-click [Start-SolidCraft-with-Windows-fonts.cmd](Start-SolidCraft-with-Windows-fonts.cmd). For a portable installation, drag your `solidcraft.exe` onto the launcher. In Sign Maker 0.4.8, enter the full family name in **Custom Font**. SolidCraft builds that include the font-discovery fix in #19734 also search Windows font registry entries.

Use the launcher when you need those fonts. It adds the Windows user-font directory for that SolidCraft session and preserves any existing font directories. The launcher is separate from the installable plugin ZIP.

## Build and verify

Install Rust, Python 3.10+, and [wasm-tools](https://github.com/bytecodealliance/wasm-tools/releases). Use the [SolidCraft 0.66.0 release](https://github.com/tangency-labs/solidcraft/releases/tag/v0.66.0) for the preview compatibility check.

```sh
rustup target add wasm32-unknown-unknown
python build.py --check-with solidcraft-cli
```

`build.py` builds the guest, wraps it as a WebAssembly component, and packages it with the manifest. `--wasm-tools` accepts a path to a prebuilt tool. `--check-with` validates the ZIP and runs all 15 border options. It also checks contour backing dimensions, closed bodies, joined and disconnected pieces, and that the installer requests no file permissions.

The vendored `wit/plugin.wit` comes from [SolidCraft v0.44.1](https://github.com/tangency-labs/solidcraft/blob/v0.44.1/crates/craft-plugin/wit/plugin.wit) and is covered by the upstream MIT licence in `wit/LICENSE-MIT`. See [Writing a plugin](https://docs.solidcraft.io/dev/plugins.html) for the official authoring workflow.

## Geometry dependency

[Clipper2-Rust](https://github.com/larsbrubaker/clipper2-rust) v2.0.2 (Boost Software License 1.0; see `licenses/clipper2-rust.txt`) provides polygon offset and union. It runs inside the existing WebAssembly sandbox with no new host permissions.

## Author

Sign Maker was created by Del (postmanpat). [GitHub profile](https://github.com/postmanpat-303)
