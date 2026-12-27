//! Key mappings (H master toggle, H+C config, per-line/per-renderer hotkeys),
//! tick polling and the `minihud-seed` chat command.

use mod_api::{ClientHost, ClientTickPreEvent, ConfigPath};

use crate::config::{self, CONFIG_KEYS, INFO_LINES, RENDERERS, STRUCTURES};

const SEED_FILE: &str = "minihud/seed.txt";

pub fn tick(host: &mut dyn ClientHost, _event: &mut ClientTickPreEvent) {
    if host.consume_click(config::MOD, "toggle") {
        config::with_state(|s| s.master_toggle = !s.master_toggle);
    }
    let config_pressed = host.consume_click(config::MOD, "config");
    if config_pressed && host.is_down(config::MOD, "toggle") {
        let open = config::with_state(|s| s.menu_open);
        if open {
            host.mod_screen_close(config::MOD);
            config::with_state(|s| s.menu_open = false);
        } else if host.mod_screen_open(config::MOD) {
            config::with_state(|s| s.menu_open = true);
        }
    }
    config::with_state(|s| s.menu_open = host.mod_screen() == Some(config::MOD));

    // Per-option hotkeys: default unbound, assignable in Options > Controls or /minihud hotkey.
    for line in INFO_LINES {
        if host.consume_click(config::MOD, line.key) {
            let value = !config::on(host, line.key, line.default);
            host.set_setting(config::MOD, line.key, &value.to_string());
        }
    }
    for toggle in RENDERERS {
        if host.consume_click(config::MOD, toggle.key) {
            let value = !config::on(host, toggle.key, toggle.default);
            host.set_setting(config::MOD, toggle.key, &value.to_string());
        }
    }
    for (key, ..) in STRUCTURES {
        let setting = format!("structure_{key}");
        if host.consume_click(config::MOD, key) {
            let value = !config::on(host, &setting, false);
            host.set_setting(config::MOD, &setting, &value.to_string());
        }
    }
    for (key, ..) in CONFIG_KEYS {
        let _ = key;
    }
}

pub fn chat(host: &mut dyn ClientHost, message: &str) -> bool {
    let Some(rest) = message
        .strip_prefix("minihud-seed ")
        .or_else(|| message.strip_prefix("/minihud-seed "))
    else {
        return false;
    };
    if let Ok(seed) = rest.trim().parse::<i64>() {
        save_seed(host, seed);
        return true;
    }
    false
}

pub fn save_seed(host: &dyn ClientHost, seed: i64) {
    config::with_state(|s| {
        s.seed = Some(seed);
        s.saved_seed = Some(seed);
    });
    if let Ok(path) = ConfigPath::new(SEED_FILE) {
        let _ = host.data_files().write(&path, seed.to_string().as_bytes());
    }
}

pub fn load_seed(host: &dyn ClientHost) -> Option<i64> {
    let path = ConfigPath::new(SEED_FILE).ok()?;
    let bytes = host.data_files().read(&path).ok()?;
    std::str::from_utf8(&bytes).ok()?.trim().parse::<i64>().ok()
}

pub fn bind(host: &mut dyn ClientHost, key: &str, key_name: &str) -> bool {
    let valid = INFO_LINES.iter().any(|l| l.key == key)
        || RENDERERS.iter().any(|r| r.key == key)
        || STRUCTURES.iter().any(|(k, ..)| *k == key)
        || matches!(key, "toggle" | "config");
    if !valid {
        return false;
    }
    host.set_keybind(config::MOD, key, key_name, 0)
}
