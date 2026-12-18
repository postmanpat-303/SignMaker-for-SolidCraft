# Sign Maker for SolidCraft

Create editable two-colour signs directly in SolidCraft. Choose your wording, font, backing, border, dimensions and colours.

**[View on SolidCraft Workshop](https://workshop.solidcraft.io/plugin/mrgreen/sign-maker)** · **[Download Sign Maker v0.5.1](https://github.com/postmanpat-303/SignMaker-for-SolidCraft/releases/download/v0.5.1/sign-maker-0.5.1.zip)** · [Latest release and notes](https://github.com/postmanpat-303/SignMaker-for-SolidCraft/releases/latest)

[![Sign Maker v0.5.0 — illustrative Follow text and bordered print renders](docs/sign-maker-v0.5.0-cover.jpg)](https://workshop.solidcraft.io/plugin/mrgreen/sign-maker)

## New in v0.5.1

Add up to four screw holes with a shared diameter and individual positions. Rectangle signs support holes inside the plate or on external mounting tabs. Follow Text signs use tabs attached to the shaped backing. **Backing & style** opens at the top of the dialog, with **Border style** visible for rectangular signs.

![Follow Text sign with external screw tabs in SolidCraft](https://github.com/postmanpat-303/SignMaker-for-SolidCraft/releases/download/v0.5.1/sign-maker-v0.5.1-mounting-tabs.png)

## Follow text backing

Instead of a rectangular plate, make the backing follow the shape of the letters. Adjust the outline width, join separate letters and words automatically, or leave them as separate pieces.

- **Shape:** choose Follow text or Rectangle.
- **Outline width:** control the margin around the lettering.
- **Join pieces:** join letters, words, dots and accents; join width 0 selects automatic sizing.
- **Live preview:** see the 3D shape before creating it. The preview uses simplified geometry and SolidCraft's preview tint.
- **Compact controls:** collapsible Dimensions, Lettering, Backing & style and Colours groups.

### Examples

| Gaming room | Workshop | Fáilte |
| --- | --- | --- |
| ![Navy and cyan](docs/follow-text-gaming-room.jpg) | ![Charcoal and amber](docs/follow-text-workshop.jpg) | ![Forest green and ivory](docs/follow-text-failte.jpg) |

The three gallery examples above are rendered from actual SolidCraft models generated with the released plugin. The main cover is an illustrative print render, not a photograph of physical prints.

## Install or update

1. Download the plugin ZIP above and leave it zipped.
2. In SolidCraft, open **Preferences → Plugins → Install plugin…** and select the ZIP. Confirm replacement if updating.
3. Open **Sign Maker**. Enter the wording and dimensions, choose a shape and colours, and click **Create Sign**.

Requires SolidCraft 0.66.0 or newer. No file or network permissions are requested. For the original rectangular-only plugin, see [v0.4.11](https://github.com/postmanpat-303/SignMaker-for-SolidCraft/releases/tag/v0.4.11). For v0.49.1 or earlier see [v0.4.8](https://github.com/postmanpat-303/SignMaker-for-SolidCraft/releases/tag/plugin-v0.4.8).

## Source and build

The native Rust/WebAssembly plugin source and instructions are in [plugin/](plugin/README.md). All 39 automated cases passed in SolidCraft 0.66.0. The external tabs, backing switch and live preview were also tested in the Windows desktop app.

## Legacy standalone app

The standalone desktop app has been superseded by the SolidCraft plugin. Existing users can still access the [standalone v1.1.7 installers](https://github.com/postmanpat-303/SignMaker-for-SolidCraft/releases/tag/v1.1.7) and the [original standalone documentation](https://github.com/postmanpat-303/SignMaker-for-SolidCraft/blob/v1.1.7/README.md).

## Licence and credit

Sign Maker is an unofficial community plugin by **Del (postmanpat)**, released under the [MIT licence](LICENSE). The backing geometry uses [Clipper2-Rust](https://github.com/larsbrubaker/clipper2-rust) under the Boost Software License.
