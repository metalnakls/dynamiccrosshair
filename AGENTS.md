# Dynamic Crosshair local port

Read README.md and horizon-mod.toml before editing. Keep the source bundle
separate from Horizon's build checkout and player data. The exact Horizon and
horizon-mixins pins live in horizon-mod.toml.

Keep context classification and the source sprite masks testable in
src/runtime.rs. The native mixin in src/mixins/layer.rs adapts that policy to
Horizon’s HUD batch and retains the attack indicator. src/settings.rs reads
commented settings. src/mixins/third_person.rs and src/mixins/debug.rs
adjust the two visibility gates before Horizon dispatches that layer.

Format and test the mod, then check its mixin against the pinned game. Use a
fresh scratch game with no linked player saves for visual verification. Record
unsupported Java interaction policies in README.md.
