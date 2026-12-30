# Sign Maker Plugin for SolidCraft

Design editable two-colour signs, keyrings and garden markers in the SolidCraft desktop app. Choose a lettering style, a rectangular, circular or text-shaped backing, screw tabs and embedded magnet pockets.

**[View on SolidCraft Workshop](https://workshop.solidcraft.io/plugin/mrgreen/sign-maker)** · **[Download Sign Maker v0.5.14](https://github.com/postmanpat-303/SignMaker-for-SolidCraft/releases/download/v0.5.14/sign-maker-0.5.14.zip)** · [Latest release and notes](https://github.com/postmanpat-303/SignMaker-for-SolidCraft/releases/latest)

[![Sign Maker, a round North Shore plaque, a Studio sign, a keyring, a stamp and a garden marker](docs/sign-maker-v0.5.14-cover.png)](https://workshop.solidcraft.io/plugin/mrgreen/sign-maker)

*AI-generated cover illustration. The screenshots below show Sign Maker running in SolidCraft 0.78.*

## New in v0.5.14

**Choose by picture.** Open **Backing & style** to compare signs, keyrings and garden markers. Choose a shape, then try straight or curved lettering on a round sign.

![Sign type previews in Create Sign](docs/sign-maker-v0.5.14-types.png)

**Pick two colours.** Open **Colours** and choose from 15 named swatches for the backing and text. Scroll for more colours or choose **Custom hex** to enter your own. Try Navy with Gold as shown here.

![Gold lettering on a navy backing with the text colour grid open](docs/sign-maker-v0.5.14-colours.png)

**Compare lettering styles.** Open **Lettering → Lettering style** to see raised, engraved, flush inlay and mirrored stamp examples.

![Four illustrated lettering options beside the live preview](docs/sign-maker-v0.5.14-styles.png)

**Reuse a favourite.** Under **Favourites**, choose **On create → Save new**, name your preset and finish creating the sign. In a new design, choose **Use preset** before changing the wording. Favourites stay in your local SolidCraft settings. [Using favourites](plugin/README.md#favourites)

![Favourites menu with Save new, Replace and Delete](docs/sign-maker-v0.5.14-favourites.png)

All six settings sections default to collapsed. SolidCraft can remember expanded sections.

## Lettering styles

Open **Lettering → Lettering style** in Create Sign or Edit Sign.

- **Raised** keeps the familiar raised text and remains the default.
- **Engraved** cuts the letters into the backing.
- **Flush inlay** fills the recesses with a separate Text body. Assign it a second filament in your slicer for a flat two-colour finish. The parts fit edge to edge for co-printing, with no gap for removable inserts.
- **Mirrored stamp** reverses the raised letters so the impression reads normally.

## New in v0.5.11

Choose **Lettering → Font sizing → Manual** to set a separate height in millimetres for each line, including curved lettering on round signs. **Auto fit** remains the default.

- When manual text is too large, the preview shows which line needs attention directly on the sign. Enlarge the sign or reduce that line’s size before creating it.
- Choose **Weight → Bold** to use Arial Bold for the built-in Liberation Sans selection. If Arial is unavailable, choose an installed font with a bold face.
- The Create and Edit dialogs show the plugin version. Dimensions and mounting controls now collapse together.

**Tip** After typing a width or height, press **Tab** to preview it. SolidCraft treats **Enter** as submitting the whole sign.

## New in v0.5.10

Look for the hanging **S** sign on the Model ribbon to create a sign. The matching sign with a pencil opens **Edit Sign**. Both icons follow your SolidCraft theme.

## New in v0.5.9

Choose **Sign → Shape → Round** to make a circular plaque, coaster or badge. Choose **Curved** to wrap the first line along the top and the second along the bottom. A third line fits straight across the centre. Each line can use its own font. Choose **Straight** for a conventional text block.

| Two mounting holes | Four diagonal holes |
| --- | --- |
| ![Green café plaque with curved lettering and OPEN in the centre](docs/round-cafe.png) | ![Round plaque with three fonts and accented lettering](docs/round-complex.png) |

[Diameter, mounting clearances and layout](plugin/README.md#round-signs) · [Blood verification](core/README.md#round-signs)

Choose **Edit Sign**. A single sign opens automatically. If there are several, choose one from the dropdown. Preview starts on. Change the lettering or dimensions and click **Apply Changes**. Earlier versions saved only the last sign. [Editing and compatibility](plugin/README.md#edit-a-saved-sign)

> **Seeing a red ghost of the old sign?** In SolidCraft 0.76, go to **Preferences → Graphics** and uncheck **Show removed material in red**. Leave **Preview** on in Edit Sign. This preference also hides the red removal tint in other CAD previews. Turn it back on whenever you need that feedback.

## New in v0.5.7

Open **Create Sign → Backing & style → Sign type**. Keep **Sign** for the usual rectangular and Follow text options, or choose a preset below. Only the relevant mounting controls appear. Extra font selectors appear when you enter another line, and Embedded magnets starts folded.

| Keyring | Garden marker |
| --- | --- |
| ![Alex Studio keyring with a left ring hole](docs/sign-maker-v0.5.7-keyring.png) | ![Basil Genovese label on a tapered stake](docs/sign-maker-v0.5.7-marker.png) |
| Choose a left or right hole. Text fits around the reserved space. | Adjust stake length and width independently of the label. |

[Preset dimensions and clearances](plugin/README.md#sign-types) · [Blood verification](core/README.md) · [What’s planned](WHATS-PLANNED.md)

## Single-body lettering in v0.5.6

Sign Maker extrudes all lines of lettering and any decorative border together as one **Text** body. The backing stays separate for two-colour printing. This removes the **Combine Join** warning about separate pieces without adding connections between letters.

Existing designs keep their original timeline until rebuilt. If your sign is eligible for **Edit Sign**, open it, check the preview and click **Apply Changes** to rebuild it with the new extrusion.

## Smoother Follow Text contours

Choose **Backing & style → Follow Text → Contour quality** in Create Sign or Edit Sign. **Automatic** fits native SolidCraft splines to curved stretches, keeps sharp turns separate and switches to straight segments for complex outlines. **Standard** uses the original segmented backing, **Fine** uses shorter segments and **Smooth** gives splines more room on detailed lettering.

![Three-line Makers and Co. sign with smooth Follow Text backing and four mounting tabs](docs/sign-maker-v0.5.5-tabs.png)

The sign above uses Automatic with Georgia and Arial Black. SolidCraft measured four 4 mm through-holes in the 3 mm backing. The screw holes remain circular in every mode. See the [contour settings](plugin/README.md#follow-text-backing).

### Contour quality comparison

The same letter O, viewed at the same magnification in SolidCraft. Look at the dark teal side wall. The black lines mark CAD face boundaries. Automatic and Smooth both produced one continuous curved side face on this example.

| Standard · 99 flat side faces | Fine · 208 flat side faces | Automatic and Smooth · one curved side face |
| --- | --- | --- |
| ![Standard contour](docs/contour-standard.png) | ![Fine contour](docs/contour-fine.png) | ![Automatic and Smooth contour](docs/contour-automatic.png) |

## Features added in v0.5.4

- Fit up to three lines on Rectangle and Follow Text signs. Pick a different font for each line, choose left, centre or right alignment and set the gap in millimetres.
- Arrange magnets in mirrored rows when space allows. Five pockets typically give four corners and a centre.
- Fit a 10 mm magnet on a 12 mm wide plate without a false clearance warning.

See the [lettering controls](plugin/README.md#fit-up-to-three-lines) and [Blood verification results](core/README.md).

### Made in SolidCraft with v0.5.4

[![Three-line Maker Studio plaque in Georgia and Arial Black with an Art Deco border and curved screw tabs](docs/sign-maker-v0.5.4-studio.png)](https://workshop.solidcraft.io/plugin/mrgreen/sign-maker)

The 150 × 82 mm Maker Studio plaque above uses Georgia for the first and third lines and Arial Black for the middle line. The curved screw tabs extend beyond the plate.

| Two fonts on a Follow Text backing | Five magnet pockets in section |
| --- | --- |
| ![Coffee Club in Georgia and Arial Black with a teal outline](docs/sign-maker-v0.5.4-coffee.png) | ![Section through a 68 by 36 mm plate showing four corner pockets and one central pocket](docs/sign-maker-v0.5.4-pockets.png) |

The blue section cuts through the plate at Z 2.5 mm to show the enclosed pockets for five 10 × 3 mm magnets.

## Features added in v0.5.3

- **Embedded disc magnets.** Choose preset or custom sizes and up to 32 pockets on rectangular signs. Sign Maker checks the available space and screw-hole clearance, thickens the backing as needed, and shows the pocket ceiling height for your slicer.
- **Rounded screw tabs.** External tabs flow into the sign through wider, curved shoulders on Rectangle and Follow Text signs where the outline has room. You can still add up to four screw holes with individual positions.
- **Edit Sign.** Select a saved sign by its lettering, type and feature number. Its generated features must still be together. Changes can be undone in one step.

To embed magnets, pause your sliced print **before the first layer that bridges across the pockets**, insert the magnets, and resume. With a 6 × 2 mm disc and automatic height, the pocket ceiling is **Z 3.2 mm** above the bottom and the backing thickens to at least **4.0 mm**. See the [printing and editing instructions](plugin/README.md).

### Model views

| Rounded tab shoulders | Six-pocket section |
| --- | --- |
| ![WORKSHOP sign with curved mounting tabs](https://github.com/postmanpat-303/SignMaker-for-SolidCraft/releases/download/v0.5.3/sign-maker-v0.5.3-rounded-tab-example.png) | ![SolidCraft section through six enclosed pockets](https://github.com/postmanpat-303/SignMaker-for-SolidCraft/releases/download/v0.5.3/sign-maker-v0.5.3-magnet-pocket-section.png) |

## Follow text backing

Instead of a rectangular plate, make the backing follow the shape of the letters. Adjust the outline width, join separate letters and words automatically, or leave them as separate pieces.

- **Shape:** choose Round, Follow text or Rectangle.
- **Outline width:** control the margin around the lettering.
- **Join pieces:** join letters, words, dots and accents; join width 0 selects automatic sizing.
- **Live preview:** see the 3D shape before creating it. The preview uses simplified geometry and SolidCraft's preview tint.
- **Compact controls:** collapsible Dimensions, Lettering, Backing & style and Colours groups.

### Examples

| Gaming room | Workshop | Fáilte |
| --- | --- | --- |
| ![Navy and cyan](docs/follow-text-gaming-room.jpg) | ![Charcoal and amber](docs/follow-text-workshop.jpg) | ![Forest green and ivory](docs/follow-text-failte.jpg) |

The three gallery examples above are rendered from SolidCraft models generated with the released plugin. The Makers and Co. sign and the v0.5.4 views are direct SolidCraft snapshots.

## Install or update the SolidCraft plugin

1. Download the plugin ZIP above and leave it zipped.
2. In SolidCraft, open **Preferences → Plugins → Install plugin…** and select the ZIP. Confirm replacement if updating.
3. Open **Sign Maker**. Enter the wording and dimensions, choose a shape and colours, and click **Create Sign**.

Sign Maker v0.5.14 requires SolidCraft 0.74.0 or newer for single-body extrusion. For older hosts, see [v0.5.5](https://github.com/postmanpat-303/SignMaker-for-SolidCraft/releases/tag/v0.5.5). No file or network permissions are requested. For the original rectangular-only plugin, see [v0.4.11](https://github.com/postmanpat-303/SignMaker-for-SolidCraft/releases/tag/v0.4.11). For v0.49.1 or earlier see [v0.4.8](https://github.com/postmanpat-303/SignMaker-for-SolidCraft/releases/tag/plugin-v0.4.8).

## Source and build

The native Rust/WebAssembly plugin source and instructions are in [plugin/](plugin/README.md). The test suite covers borders, Follow Text, screw tabs and measured pockets up to 32. The v0.5.6 lettering, decorative borders, contour modes and Edit Sign were checked with SolidCraft CLI 0.74.0 and 0.76.0. The six-pocket example was also sliced in OrcaSlicer.

## Legacy standalone app

The standalone desktop app has been superseded by the SolidCraft plugin. Existing users can still access the [standalone v1.1.7 installers](https://github.com/postmanpat-303/SignMaker-for-SolidCraft/releases/tag/v1.1.7) and the [original standalone documentation](https://github.com/postmanpat-303/SignMaker-for-SolidCraft/blob/v1.1.7/README.md).

## Licence and credit

Sign Maker is an unofficial community plugin by **Del (postmanpat)**, released under the [MIT licence](LICENSE). The backing geometry uses [Clipper2-Rust](https://github.com/larsbrubaker/clipper2-rust) under the Boost Software License.
