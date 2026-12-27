//! MiniHUD tooltip extensions and Shift container / inventory overlay previews.

use mod_api::{
    ClientHost, DrawContext, ItemStack, ItemTooltipEvent, RenderTooltipPreEvent, Tag, Text,
};

use crate::config;

pub fn tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    if !config::on(host, "cfg_tooltip_extensions", true) {
        return;
    }
    let id = event.stack.item().id(host);
    let patch = event.stack.components().map(|c| c.as_nbt().clone());
    let get = |key: &str| -> Option<mod_api::Tag> {
        patch.as_ref().and_then(|c| c.get(&key.into()).cloned())
            .or_else(|| host.item_default_component(event.stack.item(), key))
    };
    let mut extra: Vec<String> = Vec::new();
    if id.contains("axolotl")
        && let Some(variant) = get("minecraft:axolotl_variant")
    {
        extra.push(format!("Axolotl: {}", compact(&variant)));
    }
    if id.contains("salmon") {
        if let Some(size) = get("minecraft:fish_size") {
            extra.push(format!("Salmon size: {}", compact(&size)));
        }
    }
    if (id.contains("bee_nest") || id.contains("beehive"))
        && let Some(count) = get("minecraft:bee_count")
    {
        extra.push(format!("Bees: {}", compact(&count)));
    }
    if id.contains("bundle") {
        if let Some(contents) = get("minecraft:bundle_contents") {
            extra.push(format!("Bundle contents: {}", compact(&contents)));
        }
    }
    if (id.contains("honey") || id.contains("beehive"))
        && let Some(level) = get("minecraft:honey_level")
    {
        extra.push(format!("Honey level: {}", compact(&level)));
    }
    if id.contains("lodestone")
        && let Some(tracker) = get("minecraft:lodestone_tracker")
    {
        extra.push(format!("Lodestone: {}", compact(&tracker)));
    }
    if let Some(model) = get("minecraft:item_model") {
        extra.push(format!("Item model: {}", compact(&model)));
    }
    if let Some(Tag::Compound(food)) = host.item_default_component(event.stack.item(), "minecraft:food") {
        let nutrition = food.get(&"nutrition".into()).and_then(tag_i32);
        let saturation = food.get(&"saturation".into()).and_then(tag_f32);
        if let (Some(n), Some(s)) = (nutrition, saturation) {
            extra.push(format!("Nutrition: {n}, Saturation: {s:.1}"));
        }
    }
    for line in extra {
        event.lines.push((Text::literal(line), 0xFF_AA_DD_FF));
    }
}

pub fn render_tooltip_pre(host: &dyn ClientHost, event: &mut RenderTooltipPreEvent<'_>) {
    if !config::on(host, "cfg_container_preview", true) {
        return;
    }
    // Shift (GLFW modifier bit 1) reveals an item's bundled contents next to the tooltip.
    if host.modifiers().bits & 1 == 0 {
        return;
    }
    let Some(stack) = event.stack else {
        return;
    };
    let id = stack.item().id(host);
    if !id.contains("bundle") && !id.contains("shulker") && !id.contains("map") {
        return;
    }
    let patch = stack.components().map(|c| c.as_nbt().clone());
    if let Some(Tag::List(items)) = patch.as_ref().and_then(|c| c.get(&"minecraft:bundle_contents".into())) {
        let label = format!("Bundle: {} item(s)", items.len());
        event.draw.text(&label, [event.place.x as f32 + 12.0, event.place.y as f32 + 12.0], 0xFF_FF_DD_88, true);
    } else if id.contains("shulker") || id.contains("map") {
        event.draw.text("Shift preview", [event.place.x as f32 + 12.0, event.place.y as f32 + 12.0], 0xFF_AA_DD_FF, true);
    }
}

fn compact(tag: &Tag) -> String {
    match tag {
        Tag::String(s) => s.to_string_lossy(),
        Tag::Byte(v) => v.to_string(),
        Tag::Short(v) => v.to_string(),
        Tag::Int(v) => v.to_string(),
        Tag::Long(v) => v.to_string(),
        Tag::Float(v) => format!("{:.1}", f32::from_bits(*v)),
        Tag::Double(v) => format!("{:.1}", f64::from_bits(*v)),
        Tag::Compound(c) => c
            .iter()
            .take(4)
            .map(|(k, v)| format!("{}={}", k.to_string_lossy(), compact(v)))
            .collect::<Vec<_>>()
            .join(", "),
        Tag::List(list) => format!("{} item(s)", list.len()),
        _ => "…".into(),
    }
}

fn tag_i32(tag: &Tag) -> Option<i32> {
    match tag {
        Tag::Int(v) => Some(*v),
        Tag::Short(v) => Some(i32::from(*v)),
        Tag::Byte(v) => Some(i32::from(*v)),
        Tag::Float(v) => Some(f32::from_bits(*v) as i32),
        Tag::Double(v) => Some(f64::from_bits(*v) as i32),
        _ => None,
    }
}

fn tag_f32(tag: &Tag) -> Option<f32> {
    match tag {
        Tag::Float(v) => Some(f32::from_bits(*v)),
        Tag::Double(v) => Some(f64::from_bits(*v) as f32),
        Tag::Int(v) => Some(*v as f32),
        _ => None,
    }
}

pub fn inventory_overlay(_host: &dyn ClientHost, _draw: &mut dyn DrawContext) {
    // Container slot reads are server-only in the mod API; Shift previews are
    // drawn in `render_tooltip_pre` from the held stack's own components.
}
