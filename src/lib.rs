use mod_api::Hooks;

mod runtime;

pub use runtime::{Context, choose, config, interactable_block};

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {}
