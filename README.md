# Dynamic Crosshair for Horizon (local source port)

This local Horizon mod ports the installed `dynamiccrosshair-9.15+26.3-fabric.jar` (Crendgrim, LGPL-3.0). Its native SDK crate contains the policy and sprite masks. Three native mixins adapt Horizon’s existing crosshair layer and its first-person and debug visibility checks. `LICENSE` retains the source project’s license.

The port reads `config/dynamiccrosshair.json5` in Horizon’s instance folder once at startup. JSON settings can include line comments, block comments and trailing commas. The port uses the original jar’s 15×15 masks, applies global and per-style ARGB colors and blend settings, supports tool modifiers, and draws Horizon’s attack indicator when the crosshair remains visible.

The mod checks held items, including tool and consumable components, offhand blocks and common interactive blocks. The Java settings `thirdPersonCrosshair` and `disableDebugCrosshair` control whether the dynamic crosshair can appear outside first person and replace the debug axes. Horizon still controls spectator visibility, overlays and HUD hiding.

The port does not yet cover every item and entity interaction from 9.15, extra category lists, arbitrary user sprites, style coalescing, a config UI or the full JSON5 language. No visual comparison has been made yet.

The native build and mixins revisions are pinned in `horizon-mod.toml`. With a matching SDK available, run `cargo horizon-mod check` and `cargo test --lib`. Run `cargo horizon-mod build` to package the source, then use the Horizon launcher’s native build to compile the mixin for the pinned game. Use a fresh scratch game with no linked player saves for visual checks.

## In-game settings

The six visibility and style switches override their JSON5 fields individually. Other fields including colors, masks and item policies are file-only. Reload checks run once per second and retain the last valid file. Change the third-person option and confirm after reopening.
