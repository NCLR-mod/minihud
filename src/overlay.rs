//! World-space overlays: adjustable chunk borders, slime chunks, spawn chunks,
//! structure bounds, area ranges, block grid and light-level labels.

use mod_api::{
    ClientHost, DebugEntry, DebugGroup, DebugRenderer, DebugRendererDrawEvent,
    RegisterDebugEntriesEvent, RegisterDebugRenderersEvent, WorldDepth, WorldLine, WorldQuad,
    WorldText,
};

use crate::config::{self, STRUCTURES};
use crate::hud::is_slime_chunk;

pub const OVERLAY_ID: &str = "minihud:overlays";

pub fn register_entries(event: &mut RegisterDebugEntriesEvent<'_>) {
    event.entries.push(DebugEntry {
        id: OVERLAY_ID.to_owned(),
        group: DebugGroup::Renderer,
    });
}

pub fn register_renderers(event: &mut RegisterDebugRenderersEvent<'_>) {
    event.renderers.push(DebugRenderer {
        id: OVERLAY_ID.to_owned(),
    });
}

pub fn draw(host: &dyn ClientHost, event: &mut DebugRendererDrawEvent<'_>) {
    if event.id != OVERLAY_ID || !config::on(host, "master_toggle", true) {
        return;
    }
    if !config::with_state(|s| s.enabled && s.master_toggle) {
        return;
    }
    let Some(player) = host.local_player() else {
        return;
    };
    let Some(position) = player.entity().position(&*host) else {
        return;
    };
    let level = player.level(host);
    let (px, py, pz) = (position[0].floor(), position[1].floor(), position[2].floor());
    let (cx, cz) = (px as i32 >> 4, pz as i32 >> 4);
    let depth = if config::on(host, "cfg_depth_test", false) {
        WorldDepth::Tested
    } else {
        WorldDepth::ThroughWalls
    };
    let width = config::f64_setting(host, "cfg_line_width", 2.0) as f32;
    let mut lines: Vec<WorldLine> = Vec::new();
    let mut quads: Vec<WorldQuad> = Vec::new();
    let mut texts: Vec<WorldText> = Vec::new();

    let seed = config::with_state(|s| s.seed.or(s.saved_seed))
        .or_else(|| level.and_then(|l| l.seed(host)));

    // 1. Adjustable chunk border grid (radius, height, color, line width).
    if config::on(host, "debug_chunk_border", false) || config::on(host, "overlay_block_grid", false) {
        let radius = config::f64_setting(host, "cfg_chunk_radius", 1.0).clamp(0.0, 8.0) as i32;
        let half_h = config::f64_setting(host, "cfg_chunk_height", 32.0) as f64 / 2.0;
        let current = config::color(host, "cfg_chunk_color", 0xFF_FF_FF_FF);
        let neighbor = config::color(host, "cfg_chunk_neighbor_color", 0x60_FF_FF_FF);
        for dx in -radius..=radius {
            for dz in -radius..=radius {
                let (bx, bz) = (cx + dx, cz + dz);
                let is_current = dx == 0 && dz == 0;
                let slime = config::on(host, "overlay_slime_chunks", false)
                    && seed.is_some_and(|s| is_slime_chunk(s, bx, bz));
                let color = if slime {
                    config::color(host, "cfg_slime_color", 0xFF_00_FF_FF)
                } else if is_current {
                    current
                } else {
                    neighbor
                };
                let x0 = f64::from(bx * 16);
                let z0 = f64::from(bz * 16);
                let x1 = x0 + 16.0;
                let z1 = z0 + 16.0;
                for (ax, az) in [(x0, z0), (x1, z0), (x1, z1), (x0, z1)] {
                    lines.push(WorldLine::new(
                        [ax, py - half_h, az],
                        [ax, py + half_h, az],
                        color,
                        width,
                        depth,
                    ));
                }
                for (from, to) in [
                    ([x0, py, z0], [x1, py, z0]),
                    ([x1, py, z0], [x1, py, z1]),
                    ([x1, py, z1], [x0, py, z1]),
                    ([x0, py, z1], [x0, py, z0]),
                ] {
                    lines.push(WorldLine::new(from, to, color, width, depth));
                }
            }
        }
    }

    // 2. World spawn chunks (real chunk range from the engine).
    if config::on(host, "overlay_spawn_chunk_real", false)
        && let Some(level) = level
        && let Some(range) = level.spawn_chunk_range(host)
    {
        let color = config::color(host, "cfg_spawn_color", 0xFF_00_FF_00);
        let [sx, sz] = range.center;
        let r = range.radius.clamp(0, 16);
        let top = (py + 32.0).min(320.0);
        for dx in -r..=r {
            for dz in -r..=r {
                let x0 = f64::from((sx + dx) * 16);
                let z0 = f64::from((sz + dz) * 16);
                let x1 = x0 + 16.0;
                let z1 = z0 + 16.0;
                lines.push(WorldLine::new([x0, top, z0], [x1, top, z0], color, width, depth));
                lines.push(WorldLine::new([x1, top, z0], [x1, top, z1], color, width, depth));
                lines.push(WorldLine::new([x1, top, z1], [x0, top, z1], color, width, depth));
                lines.push(WorldLine::new([x0, top, z1], [x0, top, z0], color, width, depth));
            }
        }
    }

    // 3. Structure bounding boxes (23 structure toggles + engine's resident chunk starts).
    if config::on(host, "overlay_structure_main_toggle", false)
        && let Some(level) = level
    {
        let color = config::color(host, "cfg_structure_color", 0xFF_00_C8_FF);
        for (short, _en, _zh) in crate::config::STRUCTURES {
            if !config::on(host, &format!("structure_{short}"), false) {
                continue;
            }
            let id = format!("minecraft:{short}");
            if let Some(starts) = level.loaded_structure_bounds(host, &id) {
                for start in starts.iter().take(64) {
                    box_lines(&mut lines, start.bounds, color, width, depth);
                    for piece in start.piece_bounds.iter().take(32) {
                        box_lines(&mut lines, *piece, color, width * 0.5, depth);
                    }
                }
            }
        }
        for (_name, [min_x, min_y, min_z, max_x, max_y, max_z]) in
            config::with_state(|s| s.servux_structures.clone())
        {
            box_lines(&mut lines, [min_x, min_y, min_z, max_x, max_y, max_z], color, width, depth);
        }
    }

    // 4. Servux village boxes.
    if config::on(host, "overlay_villager_info", false) {
        for bounds in config::with_state(|s| s.servux_villages.clone()) {
            box_lines(&mut lines, bounds, 0xFF_FF_80_00, width, depth);
        }
    }

    // 5. Area ranges around the crosshair block (beacon, conduit, lightning rod).
    if let Some(mod_api::CrosshairTarget::Block { pos, .. }) = host.crosshair_target() {
        let b = [f64::from(pos.x) + 0.5, f64::from(pos.y) + 0.5, f64::from(pos.z) + 0.5];
        let beacon_color = config::color(host, "cfg_beacon_color", 0x60_66_FF_FF);
        for (key, radius, color) in [
            ("overlay_beacon_range", 32.0, beacon_color),
            ("overlay_conduit_range", 16.0, 0x60_00_FF_FF),
            ("overlay_lightning_rod_range", 128.0, 0x60_FF_FF_00),
        ] {
            if config::on(host, key, false) {
                square(&mut lines, b, radius, color, width, depth);
            }
        }
    }

    // 6. Light level numbers for nearby blocks.
    if config::on(host, "overlay_light_level", false)
        && let Some(level) = level
    {
        let color = config::color(host, "cfg_light_color", 0xFF_FF_FF_00);
        for dx in -6..=6 {
            for dz in -6..=6 {
                let b = [px as i32 + dx, py as i32, pz as i32 + dz];
                if let Some(light) = level.brightness(host, mod_api::LightLayer::Block, b)
                    .or_else(|| level.brightness(host, mod_api::LightLayer::Sky, b))
                {
                    texts.push(
                        WorldText::new(
                            [b[0] as f64 + 0.5, b[1] as f64 + 1.25, b[2] as f64 + 0.5],
                            light.to_string(),
                            color,
                            depth,
                        )
                        .scale(0.7),
                    );
                }
            }
        }
    }

    // 7. Block grid around the player.
    if config::on(host, "overlay_block_grid", false) {
        let color = config::color(host, "cfg_grid_color", 0x40_FF_FF_FF);
        for dx in -4..=4 {
            for dz in -4..=4 {
                let x0 = (px as i32 + dx) as f64;
                let z0 = (pz as i32 + dz) as f64;
                lines.push(WorldLine::new([x0, py + 0.05, z0], [x0 + 1.0, py + 0.05, z0], color, 1.0, depth));
                lines.push(WorldLine::new([x0 + 1.0, py + 0.05, z0], [x0 + 1.0, py + 0.05, z0 + 1.0], color, 1.0, depth));
                lines.push(WorldLine::new([x0 + 1.0, py + 0.05, z0 + 1.0], [x0, py + 0.05, z0 + 1.0], color, 1.0, depth));
                lines.push(WorldLine::new([x0, py + 0.05, z0 + 1.0], [x0, py + 0.05, z0], color, 1.0, depth));
            }
        }
    }

    if !lines.is_empty() {
        let _ = event.draw.lines(&lines);
    }
    if !quads.is_empty() {
        let _ = event.draw.quads(&quads);
    }
    for text in &texts {
        let _ = event.draw.text(text);
    }
    let _ = STRUCTURES.len();
}

fn square(lines: &mut Vec<WorldLine>, center: [f64; 3], radius: f64, color: u32, width: f32, depth: WorldDepth) {
    let (x, y, z) = (center[0], center[1] + 0.2, center[2]);
    for (from, to) in [
        ([x - radius, y, z - radius], [x + radius, y, z - radius]),
        ([x + radius, y, z - radius], [x + radius, y, z + radius]),
        ([x + radius, y, z + radius], [x - radius, y, z + radius]),
        ([x - radius, y, z + radius], [x - radius, y, z - radius]),
    ] {
        lines.push(WorldLine::new(from, to, color, width, depth));
    }
}

fn box_lines(lines: &mut Vec<WorldLine>, b: [i32; 6], color: u32, width: f32, depth: WorldDepth) {
    let (x0, y0, z0) = (f64::from(b[0]), f64::from(b[1]), f64::from(b[2]));
    let (x1, y1, z1) = (f64::from(b[3]) + 1.0, f64::from(b[4]) + 1.0, f64::from(b[5]) + 1.0);
    let corners = [
        [x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1],
        [x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1],
    ];
    for (a, c) in [
        (0, 1), (1, 2), (2, 3), (3, 0),
        (4, 5), (5, 6), (6, 7), (7, 4),
        (0, 4), (1, 5), (2, 6), (3, 7),
    ] {
        lines.push(WorldLine::new(corners[a], corners[c], color, width, depth));
    }
}
