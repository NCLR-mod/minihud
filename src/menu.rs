//! MaLiLib-style in-game config screen: category tabs, search, per-option
//! toggles, adjustable values and a reset button.

use mod_api::{
    ClientHost, Flow, ScreenCharTypedPreEvent, ScreenKeyPressedPreEvent,
    ScreenMouseButtonPressedPreEvent, ScreenMouseScrolledPreEvent, ScreenRenderPostEvent,
};

use crate::config::{self, CONFIG_KEYS, INFO_LINES, RENDERERS, STRUCTURES};

const CATEGORIES: [&str; 5] = ["Info", "Renderer", "Structures", "Configs", "About"];
const TOP: f32 = 48.0;
const ROW: f32 = 16.0;
const VIEW_H: f32 = 240.0;

struct Entry {
    key: String,
    label: String,
    kind: EntryKind,
    default: String,
}

enum EntryKind {
    Toggle,
    Choice,
    Range { min: f64, max: f64, step: f64 },
    Color,
}

fn entries(category: usize) -> Vec<Entry> {
    match category {
        0 => INFO_LINES
            .iter()
            .map(|l| Entry {
                key: l.key.into(),
                label: l.en.into(),
                kind: EntryKind::Toggle,
                default: l.default.to_string(),
            })
            .collect(),
        1 => RENDERERS
            .iter()
            .map(|r| Entry {
                key: r.key.into(),
                label: r.en.into(),
                kind: EntryKind::Toggle,
                default: r.default.to_string(),
            })
            .collect(),
        2 => STRUCTURES
            .iter()
            .map(|(key, en, _)| Entry {
                key: format!("structure_{key}"),
                label: (*en).into(),
                kind: EntryKind::Toggle,
                default: "false".into(),
            })
            .collect(),
        3 => CONFIG_KEYS
            .iter()
            .filter_map(|(key, en, _)| {
                let (setting_key, kind, default) = match *key {
                    "text_scale" => ("cfg_text_scale", EntryKind::Range { min: 0.5, max: 2.0, step: 0.1 }, "1.0"),
                    "line_width" => ("cfg_line_width", EntryKind::Range { min: 0.5, max: 10.0, step: 0.5 }, "2.0"),
                    "chunk_radius" => ("cfg_chunk_radius", EntryKind::Range { min: 0.0, max: 8.0, step: 1.0 }, "1.0"),
                    "chunk_height" => ("cfg_chunk_height", EntryKind::Range { min: 8.0, max: 256.0, step: 8.0 }, "32.0"),
                    "line_order" => ("cfg_line_order", EntryKind::Choice, "0"),
                    "coord_format" => ("cfg_coord_format", EntryKind::Choice, "0"),
                    "time_format" => ("cfg_time_format", EntryKind::Choice, "0"),
                    "chunk_color" => ("cfg_chunk_color", EntryKind::Color, "4294967295"),
                    "chunk_neighbor_color" => ("cfg_chunk_neighbor_color", EntryKind::Color, "1610612735"),
                    "structure_color" => ("cfg_structure_color", EntryKind::Color, "4278255615"),
                    "spawn_color" => ("cfg_spawn_color", EntryKind::Color, "4278190080"),
                    "slime_color" => ("cfg_slime_color", EntryKind::Color, "4278255615"),
                    "beacon_color" => ("cfg_beacon_color", EntryKind::Color, "1613949951"),
                    "grid_color" => ("cfg_grid_color", EntryKind::Color, "1073741823"),
                    "light_color" => ("cfg_light_color", EntryKind::Color, "4278190335"),
                    "text_shadow" => ("cfg_text_shadow", EntryKind::Toggle, "true"),
                    "background" => ("cfg_background", EntryKind::Toggle, "true"),
                    "sort_by_length" => ("cfg_sort_by_length", EntryKind::Toggle, "false"),
                    "depth_test" => ("cfg_depth_test", EntryKind::Toggle, "false"),
                    "tooltip_extensions" => ("cfg_tooltip_extensions", EntryKind::Toggle, "true"),
                    "container_preview" => ("cfg_container_preview", EntryKind::Toggle, "true"),
                    "servux_sync" => ("cfg_servux_sync", EntryKind::Toggle, "true"),
                    _ => return None,
                };
                Some(Entry { key: setting_key.into(), label: (*en).into(), kind, default: default.into() })
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn filtered() -> Vec<Entry> {
    let (cat, query) = config::with_state(|s| (s.category, s.search.to_ascii_lowercase()));
    entries(cat)
        .into_iter()
        .filter(|e| query.is_empty() || e.key.contains(&query) || e.label.to_ascii_lowercase().contains(&query))
        .collect()
}

fn current_value(host: &dyn ClientHost, entry: &Entry) -> String {
    match entry.kind {
        EntryKind::Toggle => host.setting_bool(&entry.key).unwrap_or(entry.default == "true").to_string(),
        EntryKind::Choice => host.setting_choice(&entry.key).unwrap_or(0).to_string(),
        EntryKind::Range { .. } => format!("{:.2}", host.setting_f64(&entry.key).unwrap_or(entry.default.parse().unwrap_or(0.0))),
        EntryKind::Color => format!("#{:08X}", host.setting_color(&entry.key).unwrap_or(entry.default.parse().unwrap_or(0))),
    }
}

fn advance(host: &dyn ClientHost, entry: &Entry, dir: i32) {
    let _ = match entry.kind {
        EntryKind::Toggle => {
            let value = !host.setting_bool(&entry.key).unwrap_or(entry.default == "true");
            host.set_setting(config::MOD, &entry.key, &value.to_string())
        }
        EntryKind::Choice => {
            let max = match entry.key.as_str() {
                "cfg_line_order" => 2,
                _ => 1,
            };
            let value = (host.setting_choice(&entry.key).unwrap_or(0) as i32 + dir).rem_euclid(max + 1);
            host.set_setting(config::MOD, &entry.key, &value.to_string())
        }
        EntryKind::Range { min, max, step } => {
            let current = host.setting_f64(&entry.key).unwrap_or(entry.default.parse().unwrap_or(min));
            let value = (current + f64::from(dir) * step).clamp(min, max);
            host.set_setting(config::MOD, &entry.key, &format!("{value:.3}"))
        }
        EntryKind::Color => {
            let current = host.setting_color(&entry.key).unwrap_or(entry.default.parse().unwrap_or(0));
            let value = current ^ 0x00_30_30_30;
            host.set_setting(config::MOD, &entry.key, &format!("{value}"))
        }
    };
}

pub fn reset_all(host: &dyn ClientHost) {
    for entry in filtered() {
        host.set_setting(config::MOD, &entry.key, &entry.default);
    }
}

pub fn render(host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    if event.screen.id != config::MOD {
        return;
    }
    let size = event.draw.size();
    config::with_state(|st| st.screen_size = size);
    let (x, y, w, h) = (size[0] * 0.1, size[1] * 0.08, size[0] * 0.8, size[1] * 0.84);
    event.draw.fill([x, y, w, h], 0xF0_20_20_24);
    event.draw.text("MiniHUD 0.42.2 configuration", [x + 12.0, y + 8.0], 0xFF_FF_FF_FF, true);
    let mut tab_x = x + 12.0;
    let (cat, search, scroll) = config::with_state(|s| (s.category, s.search.clone(), s.scroll));
    for (i, name) in CATEGORIES.iter().enumerate() {
        let selected = i == cat;
        event.draw.fill([tab_x, y + 28.0, 78.0, 16.0], if selected { 0xFF_40_60_90 } else { 0xFF_30_30_34 });
        event.draw.text(name, [tab_x + 6.0, y + 31.0], 0xFF_FF_FF_FF, true);
        tab_x += 82.0;
    }
    let search_text = if search.is_empty() { "Search...".to_owned() } else { format!("Search: {search}") };
    event.draw.fill([x + w - 180.0, y + 28.0, 168.0, 16.0], 0xFF_12_12_16);
    event.draw.text(&search_text, [x + w - 174.0, y + 31.0], 0xFF_CC_CC_CC, true);

    let list = filtered();
    let max_rows = ((h - 96.0) / ROW) as usize;
    let start = scroll.min(list.len().saturating_sub(max_rows));
    for (row, entry) in list.iter().skip(start).take(max_rows).enumerate() {
        let ry = TOP + y - 8.0 + row as f32 * ROW;
        if row % 2 == 0 {
            event.draw.fill([x + 12.0, ry, w - 24.0, ROW - 1.0], 0x40_FF_FF_FF);
        }
        event.draw.text(&entry.label, [x + 18.0, ry + 3.0], 0xFF_FF_FF_FF, true);
        let value = format!("[{}]", current_value(host, entry));
        event.draw.text(&value, [x + w - 130.0, ry + 3.0], 0xFF_FF_DD_88, true);
    }
    event.draw.fill([x + 12.0, y + h - 28.0, 84.0, 18.0], 0xFF_60_30_30);
    event.draw.text("Reset", [x + 34.0, y + h - 24.0], 0xFF_FF_FF_FF, true);
    event.draw.fill([x + 104.0, y + h - 28.0, 84.0, 18.0], 0xFF_30_60_30);
    event.draw.text("Close", [x + 126.0, y + h - 24.0], 0xFF_FF_FF_FF, true);
    let servux = config::with_state(|s| s.servux_registered);
    event.draw.text(
        &format!("Servux: {}  |  seed: {:?}",
            if servux { "connected" } else { "offline" },
            config::with_state(|s| s.seed.or(s.saved_seed))),
        [x + 204.0, y + h - 24.0], 0xFF_AA_AA_AA, true,
    );
}

pub fn mouse(host: &dyn ClientHost, event: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
    if event.screen.id != config::MOD || event.button != 0 {
        return Flow::Continue;
    }
    let size = config::with_state(|s| s.screen_size);
    let [cursor_x, cursor_y] = host.cursor();
    let (x, y, w, h) = (size[0] * 0.1, size[1] * 0.08, size[0] * 0.8, size[1] * 0.84);
    let mut tab_x = x + 12.0;
    for i in 0..CATEGORIES.len() {
        if cursor_x >= tab_x && cursor_x <= tab_x + 78.0 && cursor_y >= y + 28.0 && cursor_y <= y + 44.0 {
            config::with_state(|s| { s.category = i; s.scroll = 0; });
            return Flow::Cancel;
        }
        tab_x += 82.0;
    }
    if cursor_x >= x + 12.0 && cursor_x <= x + 96.0 && cursor_y >= y + h - 28.0 && cursor_y <= y + h - 10.0 {
        reset_all(host);
        return Flow::Cancel;
    }
    if cursor_x >= x + 104.0 && cursor_x <= x + 188.0 && cursor_y >= y + h - 28.0 && cursor_y <= y + h - 10.0 {
        config::with_state(|s| s.menu_open = false);
        return Flow::Cancel;
    }
    let max_rows = ((h - 96.0) / ROW) as usize;
    let list = filtered();
    let start = config::with_state(|s| s.scroll).min(list.len().saturating_sub(max_rows));
    let row = ((cursor_y - (TOP + y - 8.0)) / ROW) as i32;
    if row >= 0 && (row as usize) < max_rows {
        if let Some(entry) = list.get(start + row as usize) {
            advance(host, entry, 1);
        }
    }
    Flow::Cancel
}

pub fn scroll(event: &mut ScreenMouseScrolledPreEvent<'_>) -> Flow {
    if event.screen.id != config::MOD {
        return Flow::Continue;
    }
    config::with_state(|s| {
        s.scroll = s.scroll.saturating_sub(event.scroll[1].signum() as usize);
    });
    Flow::Cancel
}

pub fn key(event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
    if event.screen.id != config::MOD {
        return Flow::Continue;
    }
    if event.key == "key.keyboard.backspace" {
        config::with_state(|s| { s.search.pop(); s.scroll = 0; });
        return Flow::Cancel;
    }
    if event.key == "key.keyboard.escape" {
        config::with_state(|s| s.menu_open = false);
        return Flow::Continue;
    }
    Flow::Continue
}

pub fn character(event: &mut ScreenCharTypedPreEvent<'_>) -> Flow {
    if event.screen.id != config::MOD {
        return Flow::Continue;
    }
    if event.c.is_ascii_alphanumeric() || event.c == '_' || event.c == ' ' {
        config::with_state(|s| {
            if s.search.len() < 48 {
                s.search.push(event.c);
            }
            s.scroll = 0;
        });
        return Flow::Cancel;
    }
    Flow::Continue
}
