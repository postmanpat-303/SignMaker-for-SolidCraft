# What’s planned for Sign Maker

[Back to Sign Maker](README.md) · [Using the presets](plugin/README.md#sign-types)

## Available in v0.5.14

Backing and text colours have matching swatches. Sign type, shape, round lettering layout and lettering style now have illustrated choices. All sections still default to folded.

## Saved favourites in v0.5.14

[Saved favourites](plugin/README.md#favourites) reuse named sign, keyring and garden marker settings across designs. Save from Create or Edit and start a new sign from a favourite. The section starts folded.

## Available in v0.5.12

[Lettering styles](plugin/README.md#lettering-styles) adds raised, engraved, flush inlay and mirrored stamp options. All settings sections start collapsed. The inlay is intended for co-printing. A removable insert still needs fit testing.

## Available in v0.5.11

Each line can have its own manual font size. Automatic fitting remains the default.

## Available in v0.5.9

Round signs support upper and lower arcs, a centre line, straight lettering and up to four internal mounting holes. Choose Round under Shape in the existing sign dialog.

## Available in v0.5.7

**Sign** keeps the original Rectangle and Follow text workflow. **Keyring** makes a rounded tag with a left or right hole. **Garden marker** adds a tapered stake to the label. All three share the same lettering, colours, preview and Edit Sign commands.

## Where new controls belong

Start with the object, then show the settings that change it. A user making a plant label should be able to type “Basil”, adjust the stake and print without passing through magnet, contour or screw settings.

| Decision | Home in the dialog | Example |
| --- | --- | --- |
| What physical object am I making? | Sign type | A keyring has a ring hole and a garden marker has a stake. |
| What shape should the face have? | Backing & style | A circular backing could serve coasters and badges. |
| How does it attach? | Dimensions & mounting | A hanging sign is a sign with two top holes. |
| How should the letters print? | Lettering | Show cut depth only for engraving and fit clearance only for inserts. |
| Am I making a set? | A separate batch command | Leave the single-sign dialog unchanged. |

Keep familiar names and field order between Create and Edit. Preserve custom dimensions when changing presets. Hide irrelevant fields, fold occasional settings and keep a usable default on every path. Before adding a preset, check whether a saved combination of existing controls would do the job.

## Candidates for upcoming releases

These are working priorities. Versions and scope may change after print tests and feedback.

| Candidate | First useful version | What to check |
| --- | --- | --- |
| Future · Removable inlays | Separate inserts with adjustable clearance | Print fit coupons before choosing defaults. |
| Future · Batch labels | Paste one label per line for drawer organisers, filament bins or magnetic word tiles | Preview the footprint and count. Start with a small limit and edit a batch as one unit. |
| v0.7.0 · Replaceable signs | Slide-in inserts for door plaques and freestanding desk nameplates | Print a short rail sample before choosing the default clearance. |

## Other ideas to explore

- **SVG logos (deferred)**. Revisit when SolidCraft supports a native file picker in command plugins. Keep SVG controls out of Create Sign and Edit Sign until then.
- **Stencils** with bridges that keep the centres of O, A and 8 attached.
- **QR plaques** for a website or guest Wi-Fi. Generate locally, preserve a clear margin and scan a printed sample.
- **LED lightboxes** with a removable translucent face and a cable exit. Consider a separate command if the enclosure needs its own workflow.

## Before expanding the dialog

Try a plain sign, a two-line keyring and a plant marker on a small desktop window. Check switching types, restoring defaults, preview, Edit Sign on an older design and undo. Compare placement maths in Blood, measure the generated SolidCraft bodies and physically check ring fit or stake strength before making durability claims.
