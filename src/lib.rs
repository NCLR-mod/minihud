//! MiniHUD for Horizon: the info lines and the chunk-border renderer.
//!
//! The original is a client mod of many independent overlays. This port keeps
//! two of them: the top-corner info block (each line has its own setting) and
//! a world-space chunk border around the player, switched from the debug
//! options' renderer section like vanilla's own renderers.
//!
//! The server-side overlays (spawn chunks, structure bounding boxes, tile
//! ticks, mob caps) need server data this port does not ask for; the info
//! lines read only what the client already has.

use mod_api::{
    ClientHost, CrosshairTarget, DebugEntry, DebugGroup, DebugRenderer, DebugRendererDrawEvent,
    GuiRenderPostEvent, Hooks, LightLayer, RegisterDebugEntriesEvent,
    RegisterDebugRenderersEvent, Registrar, RegistrationContext, SettingSpec, WorldDepth,
    WorldLine,
};

/// One info line: its setting key, its label, whether it starts on, and the
/// order it is drawn in.
struct Line {
    key: &'static str,
    label: &'static str,
    default: bool,
}

const LINES: &[Line] = &[
    Line { key: "coords", label: "minihud.setting.coords", default: true },
    Line { key: "block_pos", label: "minihud.setting.block_pos", default: false },
    Line { key: "chunk_pos", label: "minihud.setting.chunk_pos", default: false },
    Line { key: "facing", label: "minihud.setting.facing", default: true },
    Line { key: "yaw_pitch", label: "minihud.setting.yaw_pitch", default: false },
    Line { key: "biome", label: "minihud.setting.biome", default: true },
    Line { key: "dimension", label: "minihud.setting.dimension", default: false },
    Line { key: "light", label: "minihud.setting.light", default: false },
    Line { key: "day_time", label: "minihud.setting.day_time", default: true },
    Line { key: "game_time", label: "minihud.setting.game_time", default: false },
    Line { key: "speed", label: "minihud.setting.speed", default: false },
    Line { key: "fps", label: "minihud.setting.fps", default: true },
    Line { key: "ping", label: "minihud.setting.ping", default: false },
    Line { key: "difficulty", label: "minihud.setting.difficulty", default: false },
    Line { key: "looking_at", label: "minihud.setting.looking_at", default: false },
];

const POSITION: &str = "position";
const BACKGROUND: &str = "background";
const CHUNK_BORDERS: &str = "minihud:chunk_borders";

#[derive(Default)]
pub struct MiniHud;

#[mod_api::horizon_mod]
impl Hooks for MiniHud {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        for line in LINES {
            let _ = registrar.register_setting(SettingSpec::toggle(
                line.key,
                line.label,
                line.default,
            ));
        }
        let _ = registrar.register_setting(SettingSpec::choice(
            POSITION,
            "minihud.setting.position",
            ["minihud.setting.position.left", "minihud.setting.position.right"],
            0,
        ));
        let _ = registrar.register_setting(SettingSpec::toggle(
            BACKGROUND,
            "minihud.setting.background",
            true,
        ));
    }

    fn register_debug_entries(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterDebugEntriesEvent<'_>,
    ) {
        event.entries.push(DebugEntry {
            id: CHUNK_BORDERS.to_owned(),
            group: DebugGroup::Renderer,
        });
    }

    fn register_debug_renderers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterDebugRenderersEvent<'_>,
    ) {
        event.renderers.push(DebugRenderer {
            id: CHUNK_BORDERS.to_owned(),
        });
    }

    fn debug_renderer_draw(&self, host: &dyn ClientHost, event: &mut DebugRendererDrawEvent<'_>) {
        if event.id != CHUNK_BORDERS {
            return;
        }
        let Some(player) = host.local_player() else {
            return;
        };
        let Some(position) = player.entity().position(&*host) else {
            return;
        };
        let (x, y, z) = (position[0].floor(), position[1].floor(), position[2].floor());
        let chunk = [(x as i32) >> 4, (z as i32) >> 4];
        let (y0, y1) = (y - 32.0, y + 32.0);
        let mut lines = Vec::with_capacity(16);
        // The current chunk in bright white, the eight around it in grey. Each
        // is its four vertical edges and the square at the player's feet.
        for dx in -1..=1 {
            for dz in -1..=1 {
                let current = dx == 0 && dz == 0;
                let color = if current { 0xFF_FF_FF_FF } else { 0x60_FF_FF_FF };
                let x0 = f64::from((chunk[0] + dx) * 16);
                let z0 = f64::from((chunk[1] + dz) * 16);
                let x1 = x0 + 16.0;
                let z1 = z0 + 16.0;
                for (ax, az) in [(x0, z0), (x1, z0), (x1, z1), (x0, z1)] {
                    lines.push(WorldLine::new(
                        [ax, y0, az],
                        [ax, y1, az],
                        color,
                        2.0,
                        WorldDepth::ThroughWalls,
                    ));
                }
                for (from, to) in [
                    ([x0, y, z0], [x1, y, z0]),
                    ([x1, y, z0], [x1, y, z1]),
                    ([x1, y, z1], [x0, y, z1]),
                    ([x0, y, z1], [x0, y, z0]),
                ] {
                    lines.push(WorldLine::new(
                        from,
                        to,
                        color,
                        2.0,
                        WorldDepth::ThroughWalls,
                    ));
                }
            }
        }
        let _ = event.draw.lines(&lines);
    }

    fn gui_render_post(&self, host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
        if event.gui_hidden {
            return;
        }
        let lines = info_lines(host);
        if lines.is_empty() {
            return;
        }
        let size = event.batch.size();
        let width = lines
            .iter()
            .map(|line| event.batch.text_width(line))
            .fold(0.0f32, f32::max);
        let height = lines.len() as f32 * 10.0;
        let right = host.setting_choice(POSITION) == Some(1);
        let (x, y) = if right {
            (size[0] - width - 8.0, 4.0)
        } else {
            (4.0, 4.0)
        };
        if host.setting_bool(BACKGROUND).unwrap_or(true) {
            event
                .batch
                .fill([x - 4.0, y - 4.0, width + 8.0, height + 8.0], 0xA0_10_10_10);
        }
        for (row, line) in lines.iter().enumerate() {
            event
                .batch
                .text(line, [x, y + row as f32 * 10.0], 0xFF_FF_FF_FF, true);
        }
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
    let mut out = Vec::new();
    for line in LINES {
        if !host.setting_bool(line.key).unwrap_or(line.default) {
            continue;
        }
        let text = match line.key {
            "coords" => position.map(|p| {
                format!("XYZ: {:.2} / {:.2} / {:.2}", p[0], p[1], p[2])
            }),
            "block_pos" => block.map(|b| format!("Block: {} {} {}", b[0], b[1], b[2])),
            "chunk_pos" => block.map(|b| {
                format!(
                    "Chunk: {} {} (in chunk {} {})",
                    b[0] >> 4,
                    b[2] >> 4,
                    b[0].rem_euclid(16),
                    b[2].rem_euclid(16)
                )
            }),
            "facing" => rotation.map(|r| format!("Facing: {}", facing(r[0]))),
            "yaw_pitch" => rotation.map(|r| format!("Yaw: {:.1}  Pitch: {:.1}", r[0], r[1])),
            "biome" => match (level, block) {
                (Some(level), Some(b)) => level
                    .biome_at(host, b)
                    .map(|biome| format!("Biome: {biome}")),
                _ => None,
            },
            "dimension" => dimension.as_ref().map(|id| format!("Dimension: {id}")),
            "light" => match (level, block) {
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
            "day_time" => level
                .and_then(|level| level.day_time(host))
                .map(|ticks| format!("Time: {} ({})", clock(ticks), ticks.rem_euclid(24000))),
            "game_time" => level
                .and_then(|level| level.game_time(host))
                .map(|ticks| format!("Game time: {ticks}")),
            "speed" => velocity.map(|v| {
                format!("Speed: {:.2} b/s", (v[0] * v[0] + v[2] * v[2]).sqrt() * 20.0)
            }),
            "fps" => host
                .client_session()
                .client_frame_stats()
                .map(|stats| format!("FPS: {:.0}", stats.fps)),
            "ping" => host
                .client_session()
                .client_latency()
                .map(|ms| format!("Ping: {ms} ms")),
            "difficulty" => level
                .and_then(|level| level.difficulty(host))
                .map(|difficulty| format!("Difficulty: {difficulty}")),
            "looking_at" => looking_at(host),
            _ => None,
        };
        if let Some(text) = text {
            out.push(text);
        }
    }
    out
}

/// The crosshair's block, by id.
fn looking_at(host: &dyn ClientHost) -> Option<String> {
    match host.crosshair_target()? {
        CrosshairTarget::Block { state, .. } => Some(format!("Looking at: {}", state.block().id(host))),
        _ => None,
    }
}

/// `Direction.fromYRot`: 0 is south, 90 west, 180 north, 270 east.
fn facing(yaw: f32) -> &'static str {
    const NAMES: [&str; 4] = ["south", "west", "north", "east"];
    let index = ((yaw / 90.0).round() as i32).rem_euclid(4) as usize;
    NAMES[index]
}

/// The world clock: 0 ticks is 06:00, 1000 ticks an hour.
fn clock(day_time: i64) -> String {
    let ticks = day_time.rem_euclid(24000);
    let hours = (ticks / 1000 + 6) % 24;
    let minutes = (ticks % 1000) * 60 / 1000;
    format!("{hours:02}:{minutes:02}")
}
