fn dynamic_crosshair_layer(
    game: &crate::game::Game<'_>,
    layer: &str,
    batch: &mut crate::hud::HudBatch,
    canceled: &mut bool,
) {
    if layer != "minecraft:crosshair" || *canceled {
        return;
    }
    let path = game.instance_dir().join("config/dynamiccrosshair.json5");
    let config = mod_dynamiccrosshair::config(&path);
    let hit = game.pick();
    let block = hit.is_some();
    let entity = game.entity_targeted();
    let target = hit.map(|h| {
        game.res
            .facts()
            .get(game.world.block(h.pos[0], h.pos[1], h.pos[2]))
    });
    let held = game.held();
    let item = held.map(|stack| stack.item.as_ref());
    let placeable = item.is_some_and(|id| game.pack.assets.registry.default_state(id).is_some());
    let mut context = mod_dynamiccrosshair::Context {
        block: block && !entity,
        entity,
        interactable: target
            .is_some_and(|facts| mod_dynamiccrosshair::interactable_block(&facts.name)),
        correct_tool: target.map(|facts| {
            game.items()
                .has_correct_tool_for_drops(held, facts.requires_tool, &facts.name)
        }),
        screen: game.screen != crate::game::Screen::Playing,
        third_person: !game.camera_type.is_first_person(),
        ..Default::default()
    };
    if let Some(item) = item {
        context = context.held_item(item, placeable);
    }
    context.map &= game.offhand.is_none();
    let plan = mod_dynamiccrosshair::choose(config, context);
    *canceled = true;
    let Some(plan) = plan else {
        return;
    };
    let x = ((batch.width - 15.0) / 2.0).floor();
    let y = ((batch.height - 15.0) / 2.0).floor();
    let atlas = &game.gui.atlas;
    let start = batch.vertices.len();
    for style in [Some(plan.primary), plan.secondary].into_iter().flatten() {
        for (row, bits) in style.mask().iter().enumerate() {
            let mut col = 0u32;
            while col < 15 {
                if *bits & (1u16 << col) == 0 {
                    col += 1;
                    continue;
                }
                let start_col = col;
                while col < 15 && *bits & (1u16 << col) != 0 {
                    col += 1;
                }
                batch.fill(
                    atlas,
                    x + start_col as f32,
                    y + row as f32,
                    (col - start_col) as f32,
                    1.0,
                    crate::hud::rgba(255, 255, 255, 255),
                );
            }
        }
    }
    batch.invert_since(start);
    if let Some((style, correct)) = plan.modifier {
        let color = if correct {
            crate::hud::rgba(0, 255, 0, 255)
        } else {
            crate::hud::rgba(255, 0, 0, 255)
        };
        for (row, bits) in style.mask().iter().enumerate() {
            for col in 0..15 {
                if *bits & (1u16 << col) != 0 {
                    batch.fill(atlas, x + col as f32, y + row as f32, 1.0, 1.0, color);
                }
            }
        }
    }
    // Keep vanilla's attack indicator, which shares the crosshair layer.
    let indicator = if game.pvp_hides_attack_indicator() {
        0
    } else {
        game.settings.attack_indicator
    };
    let delay = horizon_client::attack_strength::delay(game.main_hand_attack_speed());
    let strength = game.hand_strength.scale(0.0, game.main_hand_attack_speed());
    let attack = (indicator == 1).then_some(strength);
    let full = attack.is_some_and(|value| {
        crate::hud_layout::full_attack_indicator(value, delay, game.crosshair_living())
    });
    let draws = crate::hud_layout::crosshair(batch.width as i32, batch.height as i32, attack, full);
    if draws.len() > 1 {
        crate::hud_layout::paint(batch, atlas, &draws[1..]);
    }
}
