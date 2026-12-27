//! The 64 configurable info lines and the configurable HUD painter.

use mod_api::{ClientHost, CrosshairTarget, GuiRenderPostEvent, LightLayer};

use crate::config::{self, INFO_LINES};

pub fn render(host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
    if event.gui_hidden || !config::on(host, "master_toggle", true) {
        return;
    }
    if !config::with_state(|s| s.enabled && s.master_toggle) {
        return;
    }
    let mut lines = info_lines(host);
    if lines.is_empty() {
        return;
    }
    let order = host.setting_choice("cfg_line_order").unwrap_or(0);
    match order {
        1 => lines.reverse(),
        2 | _ if config::on(host, "cfg_sort_by_length", false) => {
            lines.sort_by_key(|l| l.len());
        }
        _ => {}
    }
    let scale = config::f64_setting(host, "cfg_text_scale", 1.0) as f32;
    let shadow = config::on(host, "cfg_text_shadow", true);
    let background = config::on(host, "cfg_background", true);
    let size = event.batch.size();
    let width = lines
        .iter()
        .map(|line| event.batch.text_width(line) * scale)
        .fold(0.0f32, f32::max);
    let height = lines.len() as f32 * 10.0 * scale;
    let right = host.setting_choice("position").unwrap_or(0) == 1;
    let (x, y) = if right {
        (size[0] - width - 8.0, 4.0)
    } else {
        (4.0, 4.0)
    };
    if background {
        event
            .batch
            .fill([x - 4.0, y - 4.0, width + 8.0, height + 8.0], 0xA0_10_10_10);
    }
    for (row, line) in lines.iter().enumerate() {
        event.batch.text_scaled(
            line,
            [x, y + row as f32 * 10.0 * scale],
            0xFF_FF_FF_FF,
            shadow,
            scale,
        );
    }
}

fn info_lines(host: &dyn ClientHost) -> Vec<String> {
    let Some(player) = host.local_player() else {
        return Vec::new();
    };
    let position = player.entity().position(&*host);
    let rotation = player.entity().rotation(&*host);
    let velocity = player.entity().velocity(&*host);
    let dimension = player.dimension(host).map(|id| id.to_string());
    let level = player.level(host);
    let block = position.map(|p| [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32]);
    let seed = config::with_state(|s| s.seed.or(s.saved_seed))
        .or_else(|| level.and_then(|l| l.seed(host)));
    let mut out = Vec::new();
    for line in INFO_LINES {
        if !config::on(host, line.key, line.default) {
            continue;
        }
        let text = match line.key {
            "fps" => host
                .client_session()
                .client_frame_stats()
                .map(|stats| format!("FPS: {:.0}", stats.fps)),
            "memory_usage" => None,
            "time_real" => {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .ok()
                    .map(|d| d.as_secs());
                now.map(|s| {
                    let hours = (s / 3600 + 8) % 24;
                    format!("IRL time: {:02}:{:02}:{:02}", hours, (s / 60) % 60, s % 60)
                })
            }
            "time_world" => level.and_then(|l| l.day_time(host)).map(|t| format!("World time: {t}")),
            "time_world_formatted" => level.and_then(|l| l.day_time(host)).map(|t| clock(host, t)),
            "coordinates" => position.map(|p| match host.setting_choice("cfg_coord_format").unwrap_or(0) {
                1 => format!("{:.1} / {:.1} / {:.1}", p[0], p[1], p[2]),
                _ => format!("x: {:.1} y: {:.1} z: {:.1}", p[0], p[1], p[2]),
            }),
            "coordinates_scaled" => position.map(|p| {
                format!("x: {:.1} y: {:.1} z: {:.1} (x8)", p[0] * 8.0, p[1] * 8.0, p[2] * 8.0)
            }),
            "block_pos" => block.map(|b| format!("Block: {} {} {}", b[0], b[1], b[2])),
            "chunk_pos" => block.map(|b| format!("Chunk: {} {}", b[0] >> 4, b[2] >> 4)),
            "block_in_chunk" => block.map(|b| {
                format!("In chunk: {} {} {}", b[0].rem_euclid(16), b[1], b[2].rem_euclid(16))
            }),
            "dimension" => dimension.as_ref().map(|id| format!("Dimension: {id}")),
            "facing" => rotation.map(|r| format!("Facing: {}", facing(r[0]))),
            "rotation_yaw" => rotation.map(|r| format!("Yaw: {:.1}", r[0])),
            "rotation_pitch" => rotation.map(|r| format!("Pitch: {:.1}", r[1])),
            "speed" => velocity.map(|v| format!("Speed: {:.2} b/s", (v[0] * v[0] + v[2] * v[2]).sqrt() * 20.0)),
            "speed_axis" => velocity.map(|v| {
                format!("Speed XYZ: {:.2} / {:.2} / {:.2}", v[0] * 20.0, v[1] * 20.0, v[2] * 20.0)
            }),
            "speed_hv" => velocity.map(|v| {
                format!(
                    "Speed H/V: {:.2} / {:.2}",
                    (v[0] * v[0] + v[2] * v[2]).sqrt() * 20.0,
                    v[1] * 20.0
                )
            }),
            "ping" => host.client_session().client_latency().map(|ms| format!("Ping: {ms} ms")),
            "server_tps" => {
                let live = config::with_state(|s| s.servux_tps);
                live.map(|tps| format!("TPS: {tps:.1}"))
            }
            "servux" => Some(format!(
                "Servux: {}",
                if config::with_state(|s| s.servux_registered) { "connected" } else { "offline" }
            )),
            "weather" => {
                let servux = config::with_state(|s| s.servux_weather);
                servux
                    .map(|(rain, thunder, _)| format!("Weather: rain {rain:.2}, thunder {thunder:.2}"))
                    .or_else(|| level.and_then(|l| l.weather(host)).map(|(rain, thunder)| {
                        format!("Weather: rain {rain:.2}, thunder {thunder:.2}")
                    }))
            }
            "time_total_modulo" => level
                .and_then(|l| l.game_time(host))
                .map(|t| format!("Total time: {}", t.rem_euclid(24000))),
            "time_day_modulo" => level
                .and_then(|l| l.day_time(host))
                .map(|t| format!("Day time: {}", t.rem_euclid(24000))),
            "difficulty" => level.and_then(|l| l.difficulty(host)).map(|d| format!("Difficulty: {d}")),
            "light_level" => match (level, block) {
                (Some(level), Some(b)) => {
                    let block_light = level.brightness(host, LightLayer::Block, b);
                    let sky_light = level.brightness(host, LightLayer::Sky, b);
                    match (block_light, sky_light) {
                        (Some(block_light), Some(sky_light)) => Some(format!(
                            "Light: {} (block {block_light}, sky {sky_light})",
                            block_light.max(sky_light)
                        )),
                        _ => None,
                    }
                }
                _ => None,
            },
            "biome" => match (level, block) {
                (Some(level), Some(b)) => level.biome_at(host, b).map(|biome| format!("Biome: {biome}")),
                _ => None,
            },
            "biome_reg_name" => match (level, block) {
                (Some(level), Some(b)) => level.biome_at(host, b).map(|biome| format!("Biome ID: {biome}")),
                _ => None,
            },
            "distance" => match (position, level.and_then(|l| l.spawn_chunk_range(host))) {
                (Some(p), Some(range)) => {
                    let dx = p[0] - f64::from(range.spawn[0] * 16 + 8);
                    let dz = p[2] - f64::from(range.spawn[2] * 16 + 8);
                    Some(format!("Distance from spawn: {:.1}", (dx * dx + dz * dz).sqrt()))
                }
                _ => None,
            },
            "region_file" => block.map(|b| {
                format!("Region: r.{}.{}", b[0] >> 9, b[2] >> 9)
            }),
            "slime_chunk" => match (block, seed) {
                (Some(b), Some(seed)) => Some(format!("Slime chunk: {}", is_slime_chunk(seed, b[0] >> 4, b[2] >> 4))),
                _ => None,
            },
            "looking_at_block" => match host.crosshair_target() {
                Some(CrosshairTarget::Block { state, .. }) => {
                    Some(format!("Looking at: {}", state.block().id(host)))
                }
                _ => None,
            },
            "looking_at_block_chunk" => match host.crosshair_target() {
                Some(CrosshairTarget::Block { pos, .. }) => {
                    Some(format!("Looking at chunk: {} {}", pos.x >> 4, pos.z >> 4))
                }
                _ => None,
            },
            "block_props" => match host.crosshair_target() {
                Some(CrosshairTarget::Block { state, .. }) => {
                    Some(format!("Block state: {}", state.block().id(host)))
                }
                _ => None,
            },
            "mob_caps" => config::with_state(|s| s.servux_mob_caps.clone()).map(|caps| {
                let list = caps
                    .iter()
                    .take(4)
                    .map(|(k, cur, max)| format!("{k} {cur}/{max}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("Mob caps: {list}")
            }),
            "looking_at_entity" => match host.crosshair_target() {
                Some(CrosshairTarget::Entity { entity, .. }) => {
                    Some(format!("Looking at entity #{}", entity.id()))
                }
                _ => None,
            },
            _ => servux_line(host, line.key),
        };
        if let Some(text) = text {
            out.push(text);
        }
    }
    out
}

/// Servux-backed lines and server-dependent fallbacks.
fn servux_line(_host: &dyn ClientHost, key: &str) -> Option<String> {
    match key {
        "sculk_warning_level" => config::with_state(|s| s.servux_registered)
            .then(|| "Sculk warning: — (Servux)".to_owned()),
        "bee_count" | "comparator_output" | "furnace_xp" => {
            config::with_state(|s| s.servux_registered).then(|| format!("{key}: — (Servux)"))
        }
        _ => None,
    }
}

/// Java's slime-chunk predicate: `new Random(seed + x*4988651 + z*9831550053408669767).nextInt(10) == 0`.
pub fn is_slime_chunk(seed: i64, cx: i32, cz: i32) -> bool {
    let mut s = seed
        .wrapping_add(i64::from(cx).wrapping_mul(4988651))
        .wrapping_add(i64::from(cz).wrapping_mul(9831550053408669767u64 as i64))
        ^ 0x5DEECE66D_u64 as i64;
    // nextInt(10): reject values >= 2^31 - (2^31 % 10).
    loop {
        s = s
            .wrapping_mul(0x5DEECE66D_u64 as i64)
            .wrapping_add(0xB)
            & ((1i64 << 48) - 1);
        let bits = ((s >> 16) as i32) & 0x7FFF_FFFF;
        if bits < 2_147_483_591 {
            return bits % 10 == 0;
        }
    }
}

fn facing(yaw: f32) -> &'static str {
    const NAMES: [&str; 4] = ["south", "west", "north", "east"];
    let index = ((yaw / 90.0).round() as i32).rem_euclid(4) as usize;
    NAMES[index]
}

fn clock(host: &dyn ClientHost, day_time: i64) -> String {
    match host.setting_choice("cfg_time_format").unwrap_or(0) {
        1 => format!("Time: {} ({})", day_time.rem_euclid(24000), day_time.rem_euclid(24000)),
        _ => {
            let ticks = day_time.rem_euclid(24000);
            let hours = (ticks / 1000 + 6) % 24;
            let minutes = (ticks % 1000) * 60 / 1000;
            format!("Time: {hours:02}:{minutes:02}")
        }
    }
}
