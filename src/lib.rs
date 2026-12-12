use mod_api::Hooks;

mod runtime;

pub use runtime::{Context, choose, config, interactable_block};

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn client_tick_post(&self, host: &mut dyn mod_api::ClientHost, _: &mut mod_api::ClientTickPostEvent) {
        if !LOADED.load(std::sync::atomic::Ordering::Relaxed) {
            read_settings(host);
        }
    }

    fn setting_changed(&self, host: &mut dyn mod_api::ClientHost, _: &mut mod_api::SettingChangedEvent<'_>) {
        read_settings(host);
    }

    fn register(&self, r: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
        r.register_setting(mod_api::SettingSpec::toggle("dynamic_crosshair", "dynamiccrosshair.setting.dynamic_crosshair", true)).expect("dynamic_crosshair");
        r.register_setting(mod_api::SettingSpec::toggle("disable_debug_crosshair", "dynamiccrosshair.setting.disable_debug_crosshair", false)).expect("disable_debug_crosshair");
        r.register_setting(mod_api::SettingSpec::toggle("third_person_crosshair", "dynamiccrosshair.setting.third_person_crosshair", false)).expect("third_person_crosshair");
        r.register_setting(mod_api::SettingSpec::toggle("hide_with_screen", "dynamiccrosshair.setting.hide_with_screen", true)).expect("hide_with_screen");
        r.register_setting(mod_api::SettingSpec::toggle("hide_with_map", "dynamiccrosshair.setting.hide_with_map", true)).expect("hide_with_map");
        r.register_setting(mod_api::SettingSpec::toggle("dynamic_crosshair_style", "dynamiccrosshair.setting.dynamic_crosshair_style", true)).expect("dynamic_crosshair_style");
    }

}

static LOADED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn read_settings(host: &dyn mod_api::ClientHost) {
    use std::sync::atomic::Ordering::Relaxed;
    let keys = [
        "dynamic_crosshair",
        "disable_debug_crosshair",
        "third_person_crosshair",
        "hide_with_screen",
        "hide_with_map",
        "dynamic_crosshair_style",
    ];
    runtime::override_settings(keys.map(|key| host.setting("dynamiccrosshair", key)
        .and_then(|v| v.trim().parse().ok())));
    LOADED.store(true, Relaxed);
}
