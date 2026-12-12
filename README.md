# Dynamic Crosshair for Horizon (local source port)

This local Horizon mod ports the installed `dynamiccrosshair-9.15+26.3-fabric.jar` (Crendgrim, LGPL-3.0). Its native SDK crate contains the policy and sprite masks. One native mixin adapts the existing crosshair HUD layer. `LICENSE` retains the source project’s license.

The port reads `config/dynamiccrosshair.json5` in Horizon’s instance folder when it contains JSON data. It classifies targeted blocks and entities and held items, hides the crosshair according to the configured rules, and draws the original jar’s exact 15×15 alpha masks for the default context styles. It draws Horizon’s attack indicator when the crosshair remains visible.

The 9.15 Java mod has specialized mixins for dozens of blocks, entities and items. This local port currently covers the common interaction families and known interactive block names. It still needs the per-item/per-entity policy details, JSON5 comments/trailing-comma parsing, config UI, custom style/color overrides, third-person crosshair support, and debug-crosshair replacement before it can claim complete 9.15 parity. No visual comparison has been made yet.

The native build and mixins revisions are pinned in `horizon-mod.toml`. With a matching SDK available, run `cargo horizon-mod check` and `cargo test --lib`. Run `cargo horizon-mod build` to package the source, then use the Horizon launcher’s native build to compile the mixin for the pinned game. Use a fresh scratch game with no linked player saves for visual checks.
