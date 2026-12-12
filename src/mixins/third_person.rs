fn third_person(first: bool, game: &crate::game::Game<'_>) -> bool {
    first || mod_dynamiccrosshair::config(&game.instance_dir().join("config/dynamiccrosshair.json5"))
        .third_person_crosshair
}
