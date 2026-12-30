# Sign Maker for SolidCraft

A native desktop plugin based on [SignMaker for SolidCraft](https://github.com/postmanpat-303/SignMaker-for-SolidCraft). It adds an editable nameplate to the open design using native sketches, extrusions and appearances. The sign is centred on the XY origin of the active component. Start in a blank design or activate a component intended for the sign.

## Install and use

Sign Maker v0.5.14 requires SolidCraft 0.74.0 or newer for single-body extrusion.

Open **Backing & style** for illustrated sign types, shapes and round lettering layouts. Open **Lettering** to compare the four lettering styles. Scroll inside the menu to see **Mirrored stamp**. Under **Colours**, choose a named swatch for the backing or text, or select the striped **Custom hex** tile to enter a colour. The illustrations are examples. Preview shows your actual sign.

All six sections default to folded. SolidCraft can remember expanded sections when you reopen the dialog. Click a heading to fold it again.

The **Create Sign** and **Edit Sign** titles show the installed version. With **Check at start and once a day** enabled, SolidCraft checks the [GitHub releases](https://github.com/postmanpat-303/SignMaker-for-SolidCraft/releases) for updates. Open **Preferences → Plugins → Sign Maker** and choose **Update to…** when a newer stable release is available. Review the package and confirm **Update**. SolidCraft handles the download and checksum verification. Sign Maker itself has no network access. You can also compare the version on [SolidCraft Workshop](https://workshop.solidcraft.io/plugin/mrgreen/sign-maker).

1. In SolidCraft desktop, open **Preferences → Plugins → Install plugin…** and select `dist/sign-maker-0.5.14.zip`. Confirm replacement if you already have an earlier version installed. The desktop dialog requires a SolidCraft build with the [searchable font field](https://github.com/tangency-labs/solidcraft/pull/19734). Use Sign Maker 0.4.8 on SolidCraft 0.49.1 and earlier.
2. Click **Create Sign** on the Model ribbon. Choose **Sign type** under **Backing & style**. With **Sign**, choose **Rectangle**, **Round** or **Follow text**.
3. Set the plate size under **Dimensions & mounting**. For signs with fasteners, set **Screw holes** to 1–4, enter the finished hole diameter, and choose a position for each hole. For **Rectangle**, choose **Inside plate** or **Outside on mounting tabs**. **Follow text** puts holes on tabs attached to the outline. Inside holes reserve space for the lettering. External tabs extend the finished dimensions beyond the backing and join it through rounded shoulders.
4. Enter your wording under **Lettering** and pick a font. Open **Colours** to set the backing and text colours. Check the preview and click **Create Sign**.

**Live 3D preview:** Preview uses the same direct extrusion as Create Sign. Raised and mirrored letters share a Text body with any decorative border. Engraving and inlay keep a raised border separate. This avoids the Combine Join warning for disconnected pieces. Standard can simplify unmounted contours in preview. SolidCraft may tint new preview material according to its graphics preferences. The first successful preview fits the view. Create Sign still creates the full-quality grouped model. Untick Preview if editing complex signs feels slow.

Installation requires no folder path or file access.

Very long or detailed lettering can exceed SolidCraft’s 1 MiB sketch report limit. If SolidCraft 0.76 reports a command result size error for `sketch.inspect`, shorten the wording or try a simpler font.

## Favourites

Open **Favourites** at the top of Create Sign or below the sign selector in Edit Sign. It starts folded.

1. Set up a sign, keyring or garden marker. Under **Favourites**, choose **On create → Save new** or **On apply → Save new**, enter a name and finish creating or editing the sign.
2. In any design, open **Create Sign → Favourites → Use preset** before editing other fields. Select a favourite, then change the wording or any other setting. To pick a different preset, cancel and reopen Create Sign.
3. Leave **On create** at **No change** to keep the original favourite. To update an existing favourite, select **Replace** and choose its name. **Delete** removes the chosen favourite when you finish the sign. Both actions still create or edit the sign.

For example, save a garden marker named *Herbs* with the wording *Basil*. Load *Herbs* on the next sign and change *Basil* to *Mint*. Each sign remains independently editable.

Favourites include the wording, font names, colours, dimensions, lettering style and relevant mounting options. SolidCraft stores them in Sign Maker’s local user settings across designs. A shared design contains the sign settings only. Preview, Cancel and failed submissions leave the library unchanged. Undo affects the sign only. SolidCraft allows 64 KiB of settings per plugin. Delete unused favourites if you reach the limit.

## Sign types

| Type | Starting plate (width × height × thickness) | Controls |
| --- | --- | --- |
| Sign | 63 × 15 × 0.8 mm | Rectangle with borders and optional magnets, Round or Follow text. All three support mounting holes. |
| Keyring | 55 × 20 × 3 mm | Choose Left or Right and a 3–8 mm ring hole. The default is 5 mm on the left. |
| Garden marker | 80 × 26 × 3 mm | Set stake length (30–200 mm) and width (6–24 mm). The default 90 × 10 mm stake gives 116 mm overall height. |

The default relief adds 1 mm to each backing. Changing type updates untouched dimensions. Check any sizes you entered manually as the dialog keeps custom values. Older designs default to Sign. Edit Sign can change the type of a selected sign.

**Keyring.** The plate has 3 mm corner radii. The hole has a 2 mm outer wall and the lettering stays at least 1.5 mm clear of its inner edge. Height must accommodate the diameter plus 4 mm. Width needs the diameter plus 10.5 mm to leave a 5 mm text area. Check your split ring against the wall and backing thickness.

**Garden marker.** Height refers to the label only. The centred stake and label form one plate with sloping shoulders and a 1 mm flat tip. Make the label at least 8 mm wider than the stake. The lettering stays on the label. Try a plant name on line 1 and variety on line 2.

Extra font selectors appear after entering the corresponding line. Line spacing appears when a second or third line is in use. All six settings sections start folded in Create Sign and Edit Sign. Open Lettering to change the wording or style.

**Editing dimensions in SolidCraft 0.77** — Type a value and press **Tab** or click another field to preview it. **Enter** submits the whole sign and may scroll to the error at the bottom if a line does not fit. During preview, a message on the plate identifies the oversized line. Widen the plate or reduce the line size to see the lettering again.

## Lettering styles

Open **Lettering → Lettering style** in Create Sign or Edit Sign. **Lettering depth** sets the height above the backing or the depth below its surface, in millimetres.

| Style | Result |
| --- | --- |
| Raised | Letters project above the surface. This is the default for new signs and older saved designs. |
| Engraved | Letters are cut into the backing. The recesses take the backing colour. |
| Flush inlay | A single Text body fills the recesses up to the face. Assign it a different filament in your slicer. |
| Mirrored stamp | Type normally. The raised lettering reads backwards on screen so its impression reads forwards. Mounting holes stay where you placed them. |

For a flat two-colour plaque, choose **Flush inlay** with a 0.6 mm depth and no border. The pocket and letters use identical profiles for co-printing. There is no assembly gap for a removable insert. Decorative borders remain raised by the selected depth even with recessed lettering.

Thickness is a minimum. Sign Maker increases it if necessary to leave 0.8 mm below the cut, measured from the magnet pocket ceiling when pockets are present. For example, a 0.6 mm recess over a pocket ending at Z = 3.2 mm requires a 4.6 mm backing. The 100 mm backing limit still applies.

## Round signs

Choose **Sign** and set **Shape** to **Round**. The diameter starts at 100 mm and accepts 20 to 1,000 mm. The thickness and lettering depth controls still apply. The circle has no external tabs, decorative borders or magnet pockets.

- **Curved** places line 1 along the top arc, line 2 along the bottom arc and line 3 straight across the centre. Leave line 2 blank for just a top arc and centre message. Both arcs read left to right. Letters follow native construction arcs. Manual sizing leaves at least 1 mm between the centre lettering and each arc.
- **Straight** fits the usual one to three lines inside the disc. Use the existing alignment and line gap controls.
- **Screw holes** accepts up to four distinct compass positions. Each hole has 2 mm of material to the rim. The lettering stays at least 1.5 mm inside the innermost hole edge. If a pair of holes leaves less than 1.5 mm between them or the usable radius drops below 6 mm, choose smaller holes or a larger disc.

For a café sign try a 110 mm disc with 5 mm left and right holes, Georgia on the two arcs and Arial Black on the centre line. Check small features in your slicer. **Bold** uses installed Arial Bold for the built-in Liberation Sans selection, including lines that inherit it. If Arial is unavailable, choose an installed family with a bold face. Other selected families keep their own typeface.

For programmatic edits, pass `h_backing="Round"` together with `round_diameter` or `round_layout` so SolidCraft includes these conditional fields.

## Fit up to three lines

Under **Lettering**, enter Line 1 and optionally Lines 2 and 3. Empty lines are skipped. Each accepts up to 80 printable characters. Pick a font for each line or leave either optional font blank to use the first font. The **Weight** menu applies Regular or Bold to every line.

**Font sizing** defaults to **Auto fit**. Straight lines scale together and curved lines fit independently. **Max font height** caps automatic sizing across all lines. Leave it at 0 to use all available space. Existing signs keep their previous automatic settings.

Choose **Font sizing → Manual** to reveal **Line 1 size**, **Line 2 size** and **Line 3 size** under each populated line’s font. Each starts at 6 mm. These values set SolidCraft’s font height. Visible outlines vary by font and character. Preview checks the requested sizes without shrinking them. If a line cannot fit, reduce its size, shorten the text, increase the sign dimensions or choose Auto fit.

For straight lettering, choose **Left**, **Centre** or **Right** and set the gap between outlines in millimetres. Skipping line 2 keeps line 3’s size and adds just one gap.

**While resizing**, if lettering is too wide or tall, look for a short warning in place of the lettering on the viewport preview. The normal preview returns when the text fits. Create and Apply still reject the invalid dimensions and explain what to change. Other SolidCraft errors can still appear above the form.

The **Font sizing**, **Weight** and **Backing pieces** menus open from the full field, away from the scrollbar. SolidCraft controls the **Preview** checkbox. If the bar covers it, collapse an unused section or move the pointer off the scrollbar until it narrows.

For command-line edits send `auto_fit=false` together with the text and size of each used line (`d_wording` and `line_1_size`, `d_line_2` and `line_2_size`, `d_line_3` and `line_3_size`). The host filters conditional controls before restoring saved values.

## Edit a saved sign

1. Activate the component containing the sign. Finish any sketch and move the timeline marker to the end.
2. On the Model ribbon choose **Edit Sign**. If the component contains one editable sign, it opens automatically. Otherwise choose a sign by its first line, type and feature number. The selection locks while you edit. Cancel and reopen to choose another sign.
3. **Preview** starts on. Check the lettering and colours, then click **Apply Changes**. **Cancel** leaves the sign untouched. **Undo** restores the previous sign after applying.

> **Seeing a red ghost of the old sign?** In SolidCraft 0.76, go to **Preferences → Graphics** and uncheck **Show removed material in red**. Leave **Preview** on in Edit Sign. This preference also hides the red removal tint in other CAD previews. Turn it back on whenever you need that feedback.

SolidCraft shows removed material as a translucent overlay while previewing a replacement. It disappears when you apply or cancel. If you still see a second solid sign afterwards, check whether you have two signs at the same origin before making further changes.

The plugin replaces only the selected sign and appends its new features to the timeline. Its number changes after each edit. The sign's generated features must still be together. If replacement would remove other features or break dependent operations or joints, use the native SolidCraft features instead.

The design stores settings for up to 256 signs. In designs from v0.5.3 through v0.5.7 only the most recent saved sign has settings to recover. Creating or editing a sign upgrades the settings format when the design is saved. Keep a copy of the original file if you need to use an older plugin. Editing artwork from the experimental SVG build is unsupported.

## Border styles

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

Dimension sheets and slicer-specific 3MF packaging remain outside the plugin.

## Follow text backing

Choose **Backing & style → Shape → Follow text** to generate a custom backing from the fitted lettering instead of a rectangle. Plate dimensions are the maximum overall size; the contour will normally be smaller. The lettering remains the original SolidCraft text.

- **Outline width:** 0.5–30 mm; controls how far the backing extends from the text.
- **Backing pieces** defaults to **Joined**. Separate letters, words, dots and accents are joined through rounded links only where needed. Choose **Separate** for individual backing islands.
- **Join width (0 = auto):** 0 automatically makes wider centred connections between words, proportional to their shared height. Dots and accents retain short connections. Set 0.8–20 mm for manual join width. Inspect the result in your slicer; this is not a guarantee of minimum thickness at all intersections.
- Letter counters (e.g. O, B and A) remain visible in the raised text, but are filled on the backing.
- Existing decorative borders apply only to Rectangle; irrelevant controls are hidden automatically. The contour and lettering retain independently assigned colours and heights.

### Contour quality

Choose a setting in Create Sign or Edit Sign. Rectangle signs ignore this control. Opening older settings without a quality selection uses Automatic. Select Standard to reproduce the earlier contour algorithm.

| Setting | How the backing is drawn |
| --- | --- |
| Automatic (default) | Fits native splines where practical. Complex paths use Fine segments. If the fine outline cannot be built locally, the plugin retries Standard before drawing. |
| Standard | Uses the original 0.035 mm sampling tolerance and a lighter preview for unmounted signs. |
| Fine | Samples at 0.006 mm and keeps the outline as straight segments. |
| Smooth | Allows more spline spans than Automatic and asks SolidCraft to reduce dense samples to a fitted curve. |

The plugin traces SolidCraft font outlines, expands and joins them with Clipper2-Rust, and adds any tab shoulders before fitting curves. It separates sharp turns and uses a 0.012 mm fit tolerance at the sampled points. This is not a bound on the finished part size. Screw bores remain circles and lettering keeps its original curves.

If the host rejects a spline, the transaction is cancelled. Choose Fine and try again. For unusually long wording, use Standard or split it into shorter lines. Inspect the preview after changing the quality of an existing mounted sign, as the sampled outline can shift tab positions slightly.

Suggested starting settings: GAMING ROOM, 180 × 45 mm limits, 2.4 mm backing thickness, 1.6 mm raised depth, 2.5 mm outline and automatic join width (0), Navy and Cyan.

v0.5.0 was built and checked with SolidCraft CLI 0.66.0. All 19 rectangular cases, six contour cases, two colour smoke tests and five solid preview cases passed, including a 73 × 40 mm Welcome sign. CLI preview tests measure closed temporary backing and text bodies and confirm the Fit view action. The 180 × 45 mm GAMING ROOM preview took 0.64s versus 1.01s for final creation (including CLI startup and measurement). Simple rectangles showed little speed improvement; desktop responsiveness needs testing. SolidCraft's desktop works on a discarded scratch session, while scripted CLI previews expose their generated bodies for inspection. Live preview rendering was confirmed in the Windows desktop application; physical printing has not been tested.

## Embedded disc magnets

Under **Embedded magnets** on a rectangular sign, choose how many pockets you want. Sign Maker supports up to 32 pockets. It tries mirrored rows along the longer axis first. Five pockets typically give four corners and a centre. Tight spaces and screw holes can require a different grid, so inspect the preview when changing a previous design. The plugin checks the sign dimensions and screw-hole clearance, and asks for a smaller count or diameter if it cannot fit them. Enter a custom diameter and thickness if your magnets differ from the presets. Pockets add 0.4 mm to the diameter and 0.2 mm to the depth for clearance.

| Disc diameter × thickness | Slicer pause height from base | Minimum plate thickness at that height |
| --- | --- | --- |
| 6 × 2 mm | 3.2 mm | 4.0 mm |
| 8 × 3 mm | 4.2 mm | 5.0 mm |
| 10 × 3 mm | 4.2 mm | 5.0 mm |

Leave **Slicer pause height** at 0 to calculate it from the magnet thickness. The dialog shows the pocket ceiling and finished backing thickness. The backing automatically thickens to leave at least 0.8 mm above the pockets. A manually entered pause height must also leave at least 0.8 mm below the pockets.

Slice the sign flat with its backing on the bed at Z = 0. In the sliced layer preview, find the first layer that bridges over the open pockets and insert your slicer's pause so the printer stops **before** it prints that layer. Insert the magnets fully into the pockets and resume. Check the layers in the sliced preview because the displayed layer Z depends on your layer settings. Sign Maker supplies the model and height for this manual step. A SolidCraft timeline warning about a closed cavity is expected for a magnet pocket.

## Windows custom fonts on older SolidCraft versions

If Windows lists a font but SolidCraft reports it as unknown, it may be installed in your Windows user-font folder. Save your work, quit SolidCraft, then double-click [Start-SolidCraft-with-Windows-fonts.cmd](Start-SolidCraft-with-Windows-fonts.cmd). For a portable installation, drag your `solidcraft.exe` onto the launcher. In Sign Maker 0.4.8, enter the full family name in **Custom Font**. SolidCraft builds that include the font-discovery fix in #19734 also search Windows font registry entries.

Use the launcher when you need those fonts. It adds the Windows user-font directory for that SolidCraft session and preserves any existing font directories. The launcher is separate from the installable plugin ZIP.

## Build and verify

Install Rust, Python 3.10+, and [wasm-tools](https://github.com/bytecodealliance/wasm-tools/releases). Use the [SolidCraft 0.74.0 release](https://github.com/tangency-labs/solidcraft/releases/tag/v0.74.0) for the preview compatibility check.

```sh
rustup target add wasm32-unknown-unknown
python build.py --check-with solidcraft-cli
```

`build.py` builds the guest, wraps it as a WebAssembly component, and packages it with the manifest. `--wasm-tools` accepts a path to a prebuilt tool. `--check-with` validates the ZIP and runs all 15 border options. It also checks contour backing dimensions, closed bodies, joined and disconnected pieces, and that the installer requests no file permissions.

The vendored `wit/plugin.wit` comes from [SolidCraft](https://github.com/tangency-labs/solidcraft/blob/2b3eb602120/crates/craft-plugin/wit/plugin.wit) and is covered by the upstream MIT licence in `wit/LICENSE-MIT`. See [Writing a plugin](https://docs.solidcraft.io/dev/plugins.html) for the official authoring workflow.

## Geometry dependency

[Clipper2-Rust](https://github.com/larsbrubaker/clipper2-rust) v2.0.2 (Boost Software License 1.0; see `licenses/clipper2-rust.txt`) provides polygon offset and union. It runs inside the existing WebAssembly sandbox with no new host permissions.

## Author

Sign Maker was created by Del (postmanpat). [GitHub profile](https://github.com/postmanpat-303)
