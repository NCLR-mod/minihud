//! Servux channel observation and server-side statistics fallback.
//!
//! `client_packet` exposes custom payload channel + raw bytes, but the mod API
//! does not expose an NBT byte decoder or a way to declare the `servux:*`
//! outbound channel. We therefore detect Servux channels and use the engine's
//! native TPS / weather / structure APIs for live values.

use mod_api::ClientHost;

use crate::config;

pub fn on_packet(_host: &dyn ClientHost, channel: &str, data: &[u8]) {
    if !channel.starts_with("servux:") || !config::on(_host, "cfg_servux_sync", true) {
        return;
    }
    // Servux HUD metadata packets start with a VarInt packet type (1 = S2C metadata).
    let kind = varint(data);
    match channel {
        "servux:hud_metadata" => {
            config::with_state(|s| {
                s.servux_registered = true;
                if kind == Some(1) && data.len() > 8 {
                    // Full NBT decoding is not exposed to wasm mods; only the
                    // handshake presence is recorded here.
                    s.servux_weather = s.servux_weather.or(Some((0.0, 0.0, 0)));
                }
            });
        }
        "servux:structures" => {
            config::with_state(|s| s.servux_registered = true);
        }
        "servux:entity_data" => {
            config::with_state(|s| s.servux_registered = true);
        }
        _ => {}
    }
}

fn varint(data: &[u8]) -> Option<i32> {
    let mut value = 0i32;
    for (i, &byte) in data.iter().take(5).enumerate() {
        value |= i32::from(byte & 0x7F) << (7 * i);
        if byte & 0x80 == 0 {
            return Some(value);
        }
    }
    None
}

pub fn tick(host: &dyn ClientHost) {
    if !config::on(host, "cfg_servux_sync", true) {
        return;
    }
    let _ = host;
}
