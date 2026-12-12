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

## MCR pushes

W authorizes automatic fast-forward pushes after each commit and a sync
check at the end of each turn for this project, including all its mods.
This covers metalnakls-owned public and private repositories and forks.
Verify the outgoing commits and the live destination before pushing, then
verify the remote tip. Use the existing named branch on the owned remote.
If HEAD is detached, the destination is unclear, or earlier unpublished
work lacks approval, keep the commits local and report the blocker.
Never push to third-party upstreams or force-push. Branch creation, tags,
PRs, Pages deployments and releases require separate approval.
