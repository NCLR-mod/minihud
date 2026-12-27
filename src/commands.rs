//! Client-side `/minihud` command family.

use mod_api::{ClientHost, Command, RegisterClientCommandsEvent, Text};

use crate::config::{self, INFO_LINES, RENDERERS, STRUCTURES};
use crate::keys;
use crate::menu;

pub fn register(event: &mut RegisterClientCommandsEvent<'_>) {
    for usage in [
        "minihud <mode:word>",
        "minihud set <key:word> <value:word>",
        "minihud seed <seed:long>",
        "minihud hotkey <key:word> <key_name:word>",
    ] {
        event.commands.push(Command::new(usage));
    }
}

fn say(host: &mut dyn ClientHost, line: impl AsRef<str>) {
    let _ = host.chat_line(Text::literal(format!("[MiniHUD] {}", line.as_ref())));
}

pub fn run(host: &mut dyn ClientHost, line: &str) -> bool {
    let Some(rest) = line.trim().strip_prefix('/') else { return false };
    let mut parts = rest.splitn(4, ' ');
    let Some(root) = parts.next() else { return false };
    if !root.eq_ignore_ascii_case("minihud") {
        return false;
    }
    let mode = parts.next().unwrap_or("help").to_ascii_lowercase();
    let arg1 = parts.next().unwrap_or("").trim();
    let arg2 = parts.next().unwrap_or("").trim();
    match mode.as_str() {
        "help" | "" => {
            say(host, "/minihud gui | toggle [on|off] | set <key> <value> | seed <seed|clear> | hotkey <key> <key> | reset | status | list");
        }
        "gui" | "config" | "menu" => {
            let open = config::with_state(|s| s.menu_open);
            if open {
                host.mod_screen_close(config::MOD);
                config::with_state(|s| s.menu_open = false);
            } else if host.mod_screen_open(config::MOD) {
                config::with_state(|s| s.menu_open = true);
            }
        }
        "toggle" => {
            let value = match arg1.to_ascii_lowercase().as_str() {
                "on" | "true" | "1" => true,
                "off" | "false" | "0" => false,
                _ => !config::with_state(|s| s.master_toggle),
            };
            config::with_state(|s| s.master_toggle = value);
            host.set_setting(config::MOD, "master_toggle", &value.to_string());
            say(host, format!("MiniHUD: {}", if value { "ON" } else { "OFF" }));
        }
        "set" => {
            if arg1.is_empty() || arg2.is_empty() {
                say(host, "usage: /minihud set <key> <true|false|number|choice>");
                return true;
            }
            let known = INFO_LINES.iter().any(|l| l.key == arg1)
                || RENDERERS.iter().any(|r| r.key == arg1)
                || STRUCTURES.iter().any(|(k, ..)| format!("structure_{k}") == arg1)
                || crate::config::CONFIG_KEYS.iter().any(|(k, ..)| *k == arg1);
            if !known {
                say(host, format!("unknown setting: {arg1}"));
                return true;
            }
            host.set_setting(config::MOD, arg1, arg2);
            say(host, format!("{arg1} = {arg2}"));
        }
        "seed" => {
            if arg1.eq_ignore_ascii_case("clear") {
                config::with_state(|s| { s.seed = None; s.saved_seed = None; });
                if let Ok(path) = mod_api::ConfigPath::new("minihud/seed.txt") {
                    let _ = host.data_files().delete(&path);
                }
                say(host, "seed binding cleared");
                return true;
            }
            match arg1.parse::<i64>() {
                Ok(seed) => {
                    keys::save_seed(host, seed);
                    say(host, format!("seed bound: {seed}"));
                }
                Err(_) => {
                    let current = config::with_state(|s| s.seed.or(s.saved_seed));
                    say(host, format!("usage: /minihud seed <long|clear> (current: {current:?})"));
                }
            }
        }
        "hotkey" => {
            if arg1.is_empty() || arg2.is_empty() {
                say(host, "usage: /minihud hotkey <option> <key.keyboard.x>");
                return true;
            }
            if keys::bind(host, arg1, arg2) {
                say(host, format!("hotkey {arg1} -> {arg2}"));
            } else {
                say(host, format!("unknown option: {arg1}"));
            }
        }
        "reset" => {
            menu::reset_all(host);
            say(host, "current category reset to defaults");
        }
        "status" => {
            let (enabled, seed, servux, tps) = config::with_state(|s| {
                (s.master_toggle, s.seed.or(s.saved_seed), s.servux_registered, s.servux_tps)
            });
            say(host, format!(
                "enabled={enabled}, seed={seed:?}, servux={servux}, tps={tps:?}, info_lines={}, renderers={}, structures={}",
                INFO_LINES.len(), RENDERERS.len(), STRUCTURES.len()
            ));
        }
        "list" => {
            let names = INFO_LINES.iter().take(16).map(|l| l.key).collect::<Vec<_>>().join(", ");
            say(host, format!("info lines ({}): {names} ...", INFO_LINES.len()));
        }
        _ => say(host, format!("unknown subcommand: {mode} (try /minihud help)")),
    }
    true
}
