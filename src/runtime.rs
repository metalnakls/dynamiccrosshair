// Source behavior: Dynamic Crosshair 9.15, adapted from its interaction
// categories. The masks below are exact 15x15 alpha pixels of the installed
// LGPL-3.0 sprites (one bit per pixel, leftmost pixel = bit zero).
#[path = "settings.rs"]
mod settings;

use serde::Deserialize;
use serde_json::Value;
use std::{path::Path, sync::OnceLock};

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub dynamic_crosshair: bool,
    pub disable_debug_crosshair: bool,
    pub color: Value,
    pub crosshair_modifiers: Value,
    pub third_person_crosshair: bool,
    pub hide_with_screen: bool,
    pub hide_with_map: bool,
    pub dynamic_crosshair_style: bool,
    pub crosshair_config: Value,
    pub crosshair_style: Value,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            dynamic_crosshair: true,
            disable_debug_crosshair: false,
            color: Value::Null,
            crosshair_modifiers: Value::Null,
            third_person_crosshair: false,
            hide_with_screen: true,
            hide_with_map: true,
            dynamic_crosshair_style: true,
            crosshair_config: Value::Null,
            crosshair_style: Value::Null,
        }
    }
}
impl Config {
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| settings::parse(&s))
            .unwrap_or_default()
    }
    fn rule(&self, name: &str, default: bool) -> bool {
        self.crosshair_config[name].as_bool().unwrap_or(default)
    }
    fn policy<'a>(&'a self, name: &str, default: &'a str) -> &'a str {
        self.crosshair_config[name].as_str().unwrap_or(default)
    }
    fn style(&self, key: &str, fallback: Style) -> Paint {
        let local = if self.dynamic_crosshair_style {
            &self.crosshair_style[key]
        } else {
            &Value::Null
        };
        let fallback = if self.dynamic_crosshair_style { fallback } else { Style::Crosshair };
        Paint::new(local, &self.color, fallback, 0xffff_ffff, true)
    }

    fn modifier(&self, correct: bool) -> Paint {
        let (key, style, color) = if correct {
            ("modCorrectTool", Style::Dot, 0xff00_ff00)
        } else {
            ("modIncorrectTool", Style::CrossDiagonalSmall, 0xffff_0000)
        };
        Paint::new(&self.crosshair_modifiers[key], &self.color, style, color, false)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Paint {
    pub style: Style,
    pub rgba: [u8; 4],
    pub blend: bool,
}

impl Paint {
    fn new(local: &Value, global: &Value, fallback: Style, default_color: u32, blend: bool) -> Self {
        let style = local["style"].as_str().and_then(Style::from_id).unwrap_or(fallback);
        let source = [local, global].into_iter()
            .find(|color| color["overrideColor"].as_bool() == Some(true));
        let argb = source.and_then(|color| color["customColor"].as_i64())
            .map_or(default_color, |value| value as u32);
        let [a, r, g, b] = argb.to_be_bytes();
        let blend = source.and_then(|color| color["enableBlend"].as_bool()).unwrap_or(blend);
        Self { style, rgba: [r, g, b, a], blend }
    }
}

use std::sync::{Arc, Mutex};
use std::time::{Instant, Duration};

#[derive(Default)]
struct Cache {
    checked: Option<Instant>,
    file: Option<String>,
    base: Config,
    overrides: [Option<bool>; 6],
    active: Arc<Config>,
}
static CONFIG: OnceLock<Mutex<Cache>> = OnceLock::new();
fn cache() -> std::sync::MutexGuard<'static, Cache> {
    CONFIG.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
}
impl Cache {
    fn refresh(&mut self) {
        let mut c = self.base.clone();
        c.dynamic_crosshair = self.overrides[0].unwrap_or(c.dynamic_crosshair);
        c.disable_debug_crosshair = self.overrides[1].unwrap_or(c.disable_debug_crosshair);
        c.third_person_crosshair = self.overrides[2].unwrap_or(c.third_person_crosshair);
        c.hide_with_screen = self.overrides[3].unwrap_or(c.hide_with_screen);
        c.hide_with_map = self.overrides[4].unwrap_or(c.hide_with_map);
        c.dynamic_crosshair_style = self.overrides[5].unwrap_or(c.dynamic_crosshair_style);
        self.active = Arc::new(c);
    }
}
pub fn override_settings(values: [Option<bool>; 6]) {
    let mut state = cache();
    state.overrides = values;
    state.refresh();
}

pub fn config(path: &Path) -> Arc<Config> {
    let mut state = cache();
    if state.checked.is_none_or(|last| last.elapsed() >= Duration::from_secs(1)) {
        state.checked = Some(Instant::now());
        let next = match std::fs::read_to_string(path) {
            Ok(text) => Some(text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(_) => return state.active.clone(),
        };
        if state.file != next {
            let parsed = match &next {
                Some(text) => settings::parse(text),
                None => Some(Config::default()),
            };
            if let Some(base) = parsed {
                state.file = next;
                state.base = base;
                state.refresh();
            }
        }
    }
    state.active.clone()
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Context {
    pub block: bool,
    pub entity: bool,
    pub interactable: bool,
    pub tool: bool,
    pub correct_tool: Option<bool>,
    pub melee: bool,
    pub ranged: bool,
    pub throwable: bool,
    pub shield: bool,
    pub placeable: bool,
    pub offhand_block: bool,
    pub usable: bool,
    pub map: bool,
    pub screen: bool,
    pub third_person: bool,
}
impl Context {
    pub fn held_item(mut self, item: &str, registry_block: bool) -> Self {
        let id = item.rsplit(':').next().unwrap_or(item);
        self.map = id == "filled_map";
        self.shield = id == "shield";
        self.melee = id.ends_with("_sword") || id == "mace" || id == "spear" || id.ends_with("_spear");
        self.tool = id.ends_with("_pickaxe")
            || id.ends_with("_axe")
            || id.ends_with("_shovel")
            || id.ends_with("_hoe")
            || id == "shears";
        self.ranged = matches!(id, "bow" | "crossbow" | "trident");
        self.throwable = matches!(
            id,
            "snowball"
                | "egg"
                | "ender_pearl"
                | "experience_bottle"
                | "splash_potion"
                | "lingering_potion"
                | "fire_charge"
                | "wind_charge"
        );
        self.placeable = registry_block;
        self.usable = matches!(
            id,
            "potion"
                | "milk_bucket"
                | "honey_bottle"
                | "goat_horn"
                | "spyglass"
                | "fishing_rod"
                | "brush"
        ) || id.ends_with("_apple")
            || id.ends_with("_stew")
            || id.ends_with("_soup")
            || id.ends_with("_carrot")
            || id.ends_with("_bread")
            || id.ends_with("_beef")
            || id.ends_with("_porkchop")
            || id.ends_with("_chicken");
        self
    }
}
pub fn interactable_block(name: &str) -> bool {
    let id = name.rsplit(':').next().unwrap_or(name);
    [
        "_door",
        "_trapdoor",
        "_fence_gate",
        "_button",
        "_bed",
        "_sign",
        "_hanging_sign",
        "_shulker_box",
        "_candle",
        "_chest",
        "_furnace",
    ]
    .iter()
    .any(|suffix| id.ends_with(suffix))
        || matches!(
            id,
            "chest"
                | "trapped_chest"
                | "ender_chest"
                | "barrel"
                | "crafting_table"
                | "furnace"
                | "blast_furnace"
                | "smoker"
                | "anvil"
                | "chipped_anvil"
                | "damaged_anvil"
                | "enchanting_table"
                | "grindstone"
                | "stonecutter"
                | "loom"
                | "cartography_table"
                | "smithing_table"
                | "brewing_stand"
                | "lectern"
                | "jukebox"
                | "lever"
                | "composter"
                | "cake"
                | "campfire"
                | "soul_campfire"
                | "decorated_pot"
                | "flower_pot"
                | "vault"
                | "chiseled_bookshelf"
                | "redstone_wire"
                | "copper_golem_statue"
        )
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Crosshair,
    CrossOpen,
    CrossOpenDiagonal,
    Square,
    CircleLarge,
    Diamond,
    Brackets,
    BracketsRound,
    BracketsBottom,
    Dot,
    CrossDiagonalSmall,
}
impl Style {
    fn from_id(id: &str) -> Option<Self> {
        Some(match id.rsplit('/').next()? {
            "crosshair" => Self::Crosshair,
            "cross-open" => Self::CrossOpen,
            "cross-open-diagonal" => Self::CrossOpenDiagonal,
            "square" => Self::Square,
            "circle-large" => Self::CircleLarge,
            "diamond" => Self::Diamond,
            "brackets" => Self::Brackets,
            "brackets-round" => Self::BracketsRound,
            "brackets-bottom" => Self::BracketsBottom,
            "dot" => Self::Dot,
            "cross-diagonal-small" => Self::CrossDiagonalSmall,
            _ => return None,
        })
    }
    pub fn mask(self) -> &'static [u16; 15] {
        match self {
            Self::Crosshair => &[
                0, 0, 0, 0x80, 0x80, 0x80, 0x80, 0xff8, 0x80, 0x80, 0x80, 0x80, 0, 0, 0,
            ],
            Self::CrossOpen => &[
                0, 0, 0, 0x80, 0x80, 0x80, 0, 0xe38, 0, 0x80, 0x80, 0x80, 0, 0, 0,
            ],
            Self::CrossOpenDiagonal => &[
                0, 0, 0, 0x808, 0x410, 0x220, 0, 0, 0, 0x220, 0x410, 0x808, 0, 0, 0,
            ],
            Self::Square => &[
                0, 0, 0, 0xff8, 0x808, 0x808, 0x808, 0x808, 0x808, 0x808, 0x808, 0xff8, 0, 0, 0,
            ],
            Self::CircleLarge => &[
                0x3e0, 0xc18, 0x1004, 0x2002, 0x2002, 0x4001, 0x4001, 0x4001, 0x4001, 0x4001,
                0x2002, 0x2002, 0x1004, 0xc18, 0x3e0,
            ],
            Self::Diamond => &[
                0, 0, 0x80, 0x140, 0x220, 0x410, 0x808, 0x1004, 0x808, 0x410, 0x220, 0x140, 0x80,
                0, 0,
            ],
            Self::Brackets => &[
                0x780f, 0x4001, 0x4001, 0x4001, 0, 0, 0, 0, 0, 0, 0, 0x4001, 0x4001, 0x4001, 0x780f,
            ],
            Self::BracketsRound => &[
                0x180c, 0x2002, 0x4001, 0x4001, 0, 0, 0, 0, 0, 0, 0, 0x4001, 0x4001, 0x2002, 0x180c,
            ],
            Self::BracketsBottom => &[
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x4001, 0x4001, 0x4001, 0x780f,
            ],
            Self::Dot => &[0, 0, 0, 0, 0, 0, 0, 0x80, 0, 0, 0, 0, 0, 0, 0],
            Self::CrossDiagonalSmall => &[
                0, 0, 0, 0, 0, 0x220, 0x140, 0x80, 0x140, 0x220, 0, 0, 0, 0, 0,
            ],
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plan {
    pub primary: Paint,
    pub secondary: Option<Paint>,
    pub modifier: Option<Paint>,
}

pub fn choose(config: &Config, c: Context) -> Option<Plan> {
    if config.hide_with_screen && c.screen
        || config.hide_with_map && c.map
        || c.third_person && !config.third_person_crosshair
    {
        return None;
    }
    let mut primary = if c.entity && config.rule("onEntity", true) {
        Some(config.style("onEntity", Style::CrossOpenDiagonal))
    } else if c.block && config.rule("onBlock", true) {
        Some(config.style("onBlock", Style::CrossOpen))
    } else {
        None
    };
    let mut secondary = if c.interactable && config.rule("onInteractableBlock", true) {
        Some(config.style("interact", Style::Brackets))
    } else {
        None
    };
    let mut modifier = None;
    let item_overrides_entity = !c.entity || config.rule("meleeWeaponOnEntity", false);
    if c.melee && config.rule("holdingMeleeWeapon", true) && item_overrides_entity {
        primary = Some(config.style("holdingMeleeWeapon", Style::CrossOpen));
    } else if c.tool
        && item_overrides_entity
        && (config.policy("holdingTool", "Always") == "Always"
            || c.block && config.policy("holdingTool", "Always") == "IfTargeting")
    {
        primary = Some(config.style("holdingTool", Style::Square));
        if c.block && config.rule("displayCorrectTool", true) {
            modifier = c.correct_tool.map(|correct| config.modifier(correct));
        }
    }
    if c.ranged && config.policy("holdingRangedWeapon", "Always") != "Disabled" {
        secondary = Some(config.style("holdingRangedWeapon", Style::CrossOpenDiagonal));
    } else if c.throwable && config.policy("holdingThrowable", "IfInteractable") != "Disabled" {
        secondary = Some(config.style("holdingThrowable", Style::CircleLarge));
    } else if (c.placeable || c.offhand_block && config.rule("holdingBlockInOffhand", true))
        && config.policy("holdingBlock", "IfInteractable") != "Disabled"
        && (c.block || config.policy("holdingBlock", "IfInteractable") == "Always")
    {
        secondary = Some(config.style("holdingBlock", Style::Diamond));
    } else if c.usable && config.policy("holdingUsableItem", "IfInteractable") != "Disabled" {
        secondary = Some(config.style("useItem", Style::BracketsRound));
    } else if c.shield && config.rule("holdingShield", true) {
        secondary = Some(config.style("shield", Style::BracketsBottom));
    }
    if primary.is_none() && secondary.is_none() {
        if config.dynamic_crosshair {
            return None;
        }
        primary = Some(config.style("regular", Style::Crosshair));
    }
    Some(Plan {
        primary: primary.unwrap_or_else(|| config.style("regular", Style::Crosshair)),
        secondary,
        modifier,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fire_charge_and_spatial_inventory_visibility() {
        let c = Config::default();
        let held = Context::default().held_item("minecraft:fire_charge", false);
        assert!(held.throwable);
        let inventory = Context { screen: true, block: true, ..held };
        assert_eq!(choose(&c, inventory), None);
        let visible = Config { hide_with_screen: false, ..c };
        assert!(choose(&visible, inventory).is_some());
    }

    #[test]
    fn source_default_context_variants() {
        let c = Config::default();
        assert_eq!(choose(&c, Context::default()), None);
        assert_eq!(
            choose(
                &c,
                Context {
                    block: true,
                    ..Default::default()
                }
            )
            .unwrap()
            .primary.style,
            Style::CrossOpen
        );
        assert_eq!(
            choose(
                &c,
                Context {
                    entity: true,
                    ..Default::default()
                }
            )
            .unwrap()
            .primary.style,
            Style::CrossOpenDiagonal
        );
        assert_eq!(
            choose(
                &c,
                Context {
                    block: true,
                    tool: true,
                    correct_tool: Some(true),
                    ..Default::default()
                }
            )
            .unwrap()
            .modifier,
            Some(c.modifier(true))
        );
        assert_eq!(
            choose(
                &c,
                Context {
                    placeable: true,
                    block: true,
                    ..Default::default()
                }
            )
            .unwrap()
            .secondary,
            Some(c.style("holdingBlock", Style::Diamond))
        );
    }
    #[test]
    fn installed_style_ids_are_understood() {
        assert_eq!(
            Style::from_id("dynamiccrosshair:crosshair/brackets"),
            Some(Style::Brackets)
        );
        assert_eq!(Style::Square.mask()[3], 0xff8);
    }
    #[test]
    fn held_item_categories_match_source_interaction_families() {
        assert!(
            Context::default()
                .held_item("minecraft:diamond_pickaxe", false)
                .tool
        );
        assert!(Context::default().held_item("minecraft:bow", false).ranged);
        assert!(
            Context::default()
                .held_item("minecraft:stone", true)
                .placeable
        );
        assert!(
            Context::default()
                .held_item("minecraft:ender_pearl", false)
                .throwable
        );
    }
    #[test]
    fn source_interactable_block_families() {
        assert!(interactable_block("minecraft:oak_door"));
        assert!(interactable_block("minecraft:chest"));
        assert!(!interactable_block("minecraft:stone"));
    }
}

#[cfg(test)]
mod settings_tests {
    use super::*;

    #[test]
    fn comments_and_trailing_commas_preserve_escaped_and_quoted_text() {
        let c = settings::parse(r#"{
            // setting from the Java mod
            "thirdPersonCrosshair": true, /* keep */
            "disableDebugCrosshair": true,
            "crosshairConfig": {"label":"// /* \" */", "list":[1,2,],},
        }"#).unwrap();
        assert_eq!(c.crosshair_config["label"], "// /* \" */");
        assert_eq!(c.crosshair_config["list"][1], 2);
        assert!(c.disable_debug_crosshair);
        assert!(choose(&c, Context { third_person: true, block: true, ..Default::default() }).is_some());
        assert!(settings::parse("{} /*").is_none());
    }

    #[test]
    fn context_colors_override_the_global_color_and_retain_signed_argb_alpha() {
        let c = settings::parse(r#"{
            "color": {"overrideColor":true, "customColor":-65536, "enableBlend":false},
            "crosshairStyle": {"onBlock": {"overrideColor":true, "customColor":-2147418368,
                "enableBlend":true, "style":"dynamiccrosshair:crosshair/dot"}},
            "crosshairModifiers": {"modCorrectTool": {"style":"dynamiccrosshair:crosshair/square"}}
        }"#).unwrap();
        let block = choose(&c, Context { block: true, ..Default::default() }).unwrap();
        assert_eq!(block.primary.rgba, [0, 255, 0, 128]);
        assert!(block.primary.blend);
        assert_eq!(block.primary.style, Style::Dot);
        let entity = choose(&c, Context { entity: true, ..Default::default() }).unwrap();
        assert_eq!(entity.primary.rgba, [255, 0, 0, 255]);
        assert!(!entity.primary.blend);
        assert_eq!(c.modifier(true).style, Style::Square);
    }

    #[test]
    fn offhand_block_obeys_its_own_setting() {
        let c = settings::parse(r#"{"crosshairConfig":{"holdingBlockInOffhand":false}}"#).unwrap();
        let ctx = Context { block: true, offhand_block: true, ..Default::default() };
        assert_eq!(choose(&c, ctx).unwrap().secondary, None);
        let plan = choose(&Config::default(), ctx).unwrap();
        assert_eq!(plan.secondary.unwrap().style, Style::Diamond);
    }
}
