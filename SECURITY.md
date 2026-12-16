# Security and review

Sign Maker is an unofficial SolidCraft community plugin, distributed under the MIT licence. This document describes the native plugin, not the historical standalone desktop application.

## Supported version

The current maintained plugin release is [v0.5.0](https://github.com/postmanpat-303/SignMaker-for-SolidCraft/releases/tag/v0.5.0), requiring SolidCraft 0.66.0 or newer. Users of earlier versions are encouraged to update. The older standalone builds are archived and are not covered by this policy.

## Permissions and execution

Sign Maker is a Rust WebAssembly component running under SolidCraft's plugin sandbox. It requests the `commands@0.1` capability with the following explicitly declared commands:

| Command | Purpose |
| --- | --- |
| `plugin.preview`, `view.fit` | Select the lightweight preview path and frame the preview. |
| `sketch.create`, `sketch.rectangle.two_point`, `sketch.rectangle.rounded`, `sketch.line`, `sketch.circle.center`, `sketch.text`, `sketch.inspect`, `sketch.edit_text`, `sketch.finish` | Create and fit lettering, backing and border sketches. |
| `solid.extrude`, `solid.combine` | Generate and group the sign's solid bodies. |
| `appearance.assign` | Set backing and lettering colours. |

The plugin does not request network access, file or directory grants, broad command groups, or external process execution. It does not contain telemetry or send user wording or design data to a remote service. Font selection uses SolidCraft's native text modelling commands; the plugin itself does not read font files.

The declared runtime limits are 1,000,000,000 fuel, 64 MiB memory and a 30-second deadline. SolidCraft enforces sandbox permissions and resource limits. The plugin does create native modelling features in the active design on Create Sign. Use a new design or the intended active component when testing it. Desktop previews run in SolidCraft's temporary preview session.

The exact [plugin manifest at v0.5.0](https://github.com/postmanpat-303/SignMaker-for-SolidCraft/blob/v0.5.0/plugin/sign-maker/plugin.json) and [Workshop manifest](solidcraft-workshop.json) are public.

## Source and dependencies

- [Versioned source tree](https://github.com/postmanpat-303/SignMaker-for-SolidCraft/tree/v0.5.0/plugin)
- [Cargo.toml](https://github.com/postmanpat-303/SignMaker-for-SolidCraft/blob/v0.5.0/plugin/Cargo.toml) and [Cargo.lock](https://github.com/postmanpat-303/SignMaker-for-SolidCraft/blob/v0.5.0/plugin/Cargo.lock) list direct and resolved dependencies.
- Clipper2-Rust 2.0.2 performs planar polygon offset and union for Follow text backing. Its Boost Software License is included under `plugin/licenses/`.
- Serde, Serde JSON and wit-bindgen provide deserialization, JSON command messages and WebAssembly interface bindings. The vendored SolidCraft WIT interface and upstream MIT licence are in `plugin/wit/`.

## Build and verification

From the v0.5.0 tag, with Rust, Python 3.10+, wasm-tools and SolidCraft CLI 0.66.0 installed:

```sh
cd plugin
rustup target add wasm32-unknown-unknown
python build.py --check-with solidcraft-cli
```

The build script uses Cargo's lockfile, compiles the guest to the WebAssembly target, wraps it as a component and packages the manifest, module and border icons. Reviewers can build from source and run the test suite. Identical output bytes across different compiler and tool versions are not guaranteed.

The published `sign-maker-0.5.0.zip` SHA-256 is:

```
8e0a35faf5b794b1b00a636ec30da7e996cb08687359b9500d4e304cf3014708
```

The release passed 32 automated checks using SolidCraft CLI 0.66.0, including native rectangular and contour modelling, solid preview, colour and permission checks. The live preview was also confirmed in SolidCraft on Windows. The Workshop's automated validation passed. These checks are not an independent security audit or an assurance of bug-free software.

## Reporting a vulnerability

Please do not publish exploit details, private designs, credentials or sensitive logs in a public issue.

- If GitHub's private vulnerability reporting option is available, use the repository's [Security tab](https://github.com/postmanpat-303/SignMaker-for-SolidCraft/security) to send a confidential report.
- Otherwise, open a minimal [GitHub issue](https://github.com/postmanpat-303/SignMaker-for-SolidCraft/issues/new) requesting a private contact method, without including sensitive technical details.
- Include the Sign Maker and SolidCraft versions, platform, expected and actual behaviour, and a minimal safe reproduction when possible. Please allow the maintainer a reasonable opportunity to investigate before public disclosure.

Reports about the SolidCraft sandbox or host itself should be directed to the [upstream SolidCraft project](https://github.com/tangency-labs/solidcraft/security).

The plugin is currently listed on the Workshop as Unverified (automatically checked). Community status must be awarded by the SolidCraft team after its own review.
