fn debug_crosshair(debug: bool, game: &crate::game::Game<'_>) -> bool {
    debug && !mod_dynamiccrosshair::config(&game.instance_dir().join("config/dynamiccrosshair.json5"))
        .disable_debug_crosshair
}
