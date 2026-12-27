//! MiniHUD 26.4 configuration: 64 info lines, 45 renderer toggles,
//! 23 structure overlays and the adjustable HUD / overlay parameters.

use mod_api::{ClientHost, Registrar, SettingSpec};
use std::sync::{Mutex, OnceLock};

pub const MOD: &str = "minihud";

/// One info line, matching the original `InfoToggle` enum.
pub struct InfoLine {
    pub key: &'static str,
    pub label: &'static str,
    pub en: &'static str,
    pub zh: &'static str,
    pub default: bool,
    pub order: u32,
    pub server_data: bool,
}

macro_rules! info {
    ($order:expr, $key:literal, $en:literal, $zh:literal, $default:expr, $server:expr) => {
        InfoLine {
            key: $key,
            label: concat!("minihud.info.", $key),
            en: $en,
            zh: $zh,
            default: $default,
            order: $order,
            server_data: $server,
        }
    };
}

/// 64 lines aligned with MiniHUD 0.42.2's `InfoToggle`.
pub static INFO_LINES: &[InfoLine] = &[
    info!(0,  "fps", "FPS", "帧率", false, false),
    info!(1,  "memory_usage", "Memory usage", "内存占用", false, false),
    info!(2,  "time_real", "Real time", "现实时间", true, false),
    info!(3,  "time_world", "World time (ticks)", "世界时间（刻）", false, false),
    info!(4,  "time_world_formatted", "Time of day", "一天中的时间", false, false),
    info!(5,  "coordinates", "Coordinates", "坐标", true, false),
    info!(6,  "coordinates_scaled", "Coordinates (scaled)", "坐标（缩放）", false, false),
    info!(7,  "block_pos", "Block position", "方块坐标", false, false),
    info!(8,  "chunk_pos", "Chunk position", "区块坐标", false, false),
    info!(9,  "block_in_chunk", "Block in chunk", "区块内坐标", false, false),
    info!(10, "dimension", "Dimension", "维度", false, false),
    info!(11, "facing", "Facing", "朝向", true, false),
    info!(12, "rotation_yaw", "Rotation yaw", "偏航角", false, false),
    info!(13, "rotation_pitch", "Rotation pitch", "俯仰角", false, false),
    info!(14, "block_break_speed", "Block break speed", "挖掘速度", false, false),
    info!(15, "player_experience", "Player experience", "玩家经验", false, false),
    info!(16, "sneaking", "Sneaking", "潜行", false, false),
    info!(17, "speed", "Speed", "水平速度", false, false),
    info!(18, "speed_axis", "Speed XYZ", "分轴速度", false, false),
    info!(19, "speed_hv", "Speed H/V", "水平/垂直速度", false, false),
    info!(20, "sprinting", "Sprinting", "疾跑", false, false),
    info!(21, "sculk_warning_level", "Sculk warning level", "幽匿警告等级", false, true),
    info!(22, "server_tps", "Server TPS", "服务器 TPS", false, true),
    info!(23, "servux", "Servux status", "Servux 状态", false, true),
    info!(24, "ping", "Ping", "延迟", false, false),
    info!(25, "weather", "Weather", "天气", false, true),
    info!(26, "time_total_modulo", "Total time (modulo)", "总时间（取模）", false, false),
    info!(27, "time_day_modulo", "Day time (modulo)", "日时间（取模）", false, false),
    info!(28, "mob_caps", "Mob caps", "生物上限", false, true),
    info!(29, "particle_count", "Particle count", "粒子数", false, false),
    info!(30, "difficulty", "Difficulty", "难度", false, false),
    info!(31, "entities", "Entities", "实体数", false, false),
    info!(32, "entities_client_world", "Client world entities", "客户端世界实体数", false, false),
    info!(33, "tile_entities", "Tile entities", "方块实体数", false, false),
    info!(34, "light_level", "Light level", "光照等级", false, false),
    info!(35, "biome", "Biome", "生物群系", false, false),
    info!(36, "biome_reg_name", "Biome registry name", "生物群系注册名", false, false),
    info!(37, "distance", "Distance from spawn", "距出生点距离", false, false),
    info!(38, "loaded_chunks_count", "Loaded chunks", "已加载区块", false, false),
    info!(39, "chunk_sections", "Chunk sections", "区块区段", false, false),
    info!(40, "chunk_sections_full", "Full chunk sections", "满区块区段", false, false),
    info!(41, "chunk_updates", "Chunk updates", "区块更新", false, false),
    info!(42, "region_file", "Region file", "区域文件", false, false),
    info!(43, "slime_chunk", "Slime chunk", "史莱姆区块", false, false),
    info!(44, "looking_at_block", "Looking at block", "准星方块", false, false),
    info!(45, "looking_at_block_chunk", "Looking at block chunk", "准星方块区块", false, false),
    info!(46, "block_props", "Block properties", "方块状态属性", false, false),
    info!(47, "bee_count", "Bee count", "蜜蜂数量", false, true),
    info!(48, "comparator_output", "Comparator output", "比较器输出", false, true),
    info!(49, "honey_level", "Honey level", "蜂蜜等级", false, false),
    info!(50, "furnace_xp", "Furnace XP", "熔炉经验", false, true),
    info!(51, "entity_reg_name", "Entity registry name", "实体注册名", false, false),
    info!(52, "looking_at_entity", "Looking at entity", "准星实体", false, false),
    info!(53, "looking_at_effects", "Looking at effects", "准星实体效果", false, false),
    info!(54, "looking_at_player_exp", "Looking at player XP", "准星玩家经验", false, false),
    info!(55, "zombie_conversion", "Zombie conversion", "僵尸转化时间", false, false),
    info!(56, "horse_speed", "Horse speed", "马匹速度", false, false),
    info!(57, "horse_jump", "Horse jump", "马匹跳跃力", false, false),
    info!(58, "horse_max_health", "Horse max health", "马匹最大生命", false, false),
    info!(59, "panda_gene", "Panda gene", "熊猫基因", false, false),
    info!(60, "dolphin_treasure", "Dolphin treasure", "海豚宝藏", false, false),
    info!(61, "entity_variant", "Entity variant", "实体变体", false, false),
    info!(62, "entity_home_pos", "Entity home position", "实体归巢位置", false, false),
    info!(63, "entity_copper_aging", "Copper golem aging", "铜傀儡老化", false, false),
];

/// Renderer toggles aligned with MiniHUD 0.42.2's `RendererToggle`.
pub struct RenderToggleDef {
    pub key: &'static str,
    pub label: &'static str,
    pub en: &'static str,
    pub zh: &'static str,
    pub default: bool,
    pub group: &'static str,
}

macro_rules! rt_def {
    ($key:literal, $en:literal, $zh:literal, $group:literal) => {
        RenderToggleDef {
            key: $key,
            label: concat!("minihud.render.", $key),
            en: $en,
            zh: $zh,
            default: false,
            group: $group,
        }
    };
}

pub static RENDERERS: &[RenderToggleDef] = &[
    rt_def!("overlay_beacon_range", "Beacon range", "信标范围", "overlay"),
    rt_def!("overlay_biome_border", "Biome border", "生物群系边界", "overlay"),
    rt_def!("overlay_block_grid", "Block grid", "方块网格", "overlay"),
    rt_def!("overlay_conduit_range", "Conduit range", "潮涌核心范围", "overlay"),
    rt_def!("overlay_lightning_rod_range", "Lightning rod range", "避雷针范围", "overlay"),
    rt_def!("overlay_light_level", "Light level", "光照等级", "overlay"),
    rt_def!("overlay_random_ticks_fixed", "Random ticks (fixed)", "随机刻（固定）", "overlay"),
    rt_def!("overlay_random_ticks_player", "Random ticks (player)", "随机刻（玩家）", "overlay"),
    rt_def!("overlay_region_file", "Region file border", "区域文件边界", "overlay"),
    rt_def!("overlay_slime_chunks", "Slime chunks", "史莱姆区块", "overlay"),
    rt_def!("overlay_spawnable_column_heights", "Spawnable column heights", "可生成列高度", "overlay"),
    rt_def!("overlay_spawn_chunk_real", "World spawn chunks", "世界出生点区块", "overlay"),
    rt_def!("overlay_spawn_chunk_player", "Player spawn chunks", "玩家出生点区块", "overlay"),
    rt_def!("overlay_structure_main_toggle", "Structure bounding boxes", "结构边界框", "overlay"),
    rt_def!("overlay_villager_info", "Villager info", "村民信息", "overlay"),
    rt_def!("shape_renderer", "Shape renderer", "形状渲染器", "overlay"),
    rt_def!("debug_chunk_border", "Chunk border", "区块边界", "debug"),
    rt_def!("debug_entity_hitboxes", "Entity hitboxes", "实体碰撞箱", "debug"),
    rt_def!("debug_block_outline", "Block outline", "方块轮廓", "debug"),
    rt_def!("debug_water", "Water", "水域", "debug"),
    rt_def!("debug_lava", "Lava", "岩浆", "debug"),
    rt_def!("debug_heightmap", "Heightmap", "高度图", "debug"),
    rt_def!("debug_collision_boxes", "Collision boxes", "碰撞盒", "debug"),
    rt_def!("debug_supporting_block", "Supporting block", "支撑方块", "debug"),
    rt_def!("debug_block_light", "Block light", "方块光", "debug"),
    rt_def!("debug_sky_light", "Sky light", "天空光", "debug"),
    rt_def!("debug_skylight_sections", "Skylight sections", "天空光区段", "debug"),
    rt_def!("debug_chunk_loading", "Chunk loading", "区块加载", "debug"),
    rt_def!("debug_chunk_section_octree", "Chunk section octree", "区块区段八叉树", "debug"),
    rt_def!("debug_chunk_section_paths", "Chunk section paths", "区块区段路径", "debug"),
    rt_def!("debug_chunk_section_visibility", "Chunk section visibility", "区块区段可见性", "debug"),
    rt_def!("debug_data_main_toggle", "Server debug data", "服务端调试数据", "server"),
    rt_def!("debug_pathfinding", "Pathfinding", "寻路", "server"),
    rt_def!("debug_neighbors_update", "Neighbor updates", "邻格更新", "server"),
    rt_def!("debug_redstone_update_order", "Redstone update order", "红石更新顺序", "server"),
    rt_def!("debug_structures", "Structures", "结构", "server"),
    rt_def!("debug_village_sections", "Village sections", "村庄区段", "server"),
    rt_def!("debug_brain", "Brain", "AI 脑", "server"),
    rt_def!("debug_poi", "POI", "兴趣点", "server"),
    rt_def!("debug_beedata", "Bee data", "蜜蜂数据", "server"),
    rt_def!("debug_raid_center", "Raid center", "袭击中心", "server"),
    rt_def!("debug_goal_selector", "Goal selector", "目标选择器", "server"),
    rt_def!("debug_game_event", "Game events", "游戏事件", "server"),
    rt_def!("debug_breeze_jump", "Breeze jump", "旋风人跳跃", "server"),
    rt_def!("debug_entity_block_intersection", "Entity/block intersection", "实体方块相交", "server"),
];

/// 23 structure types aligned with `StructureToggle`.
pub static STRUCTURES: &[(&str, &str, &str)] = &[
    ("abandoned_camp", "Abandoned Camp", "废弃营地"),
    ("ancient_city", "Ancient City", "远古城市"),
    ("bastion_remnant", "Bastion Remnant", "堡垒遗迹"),
    ("buried_treasure", "Buried Treasure", "埋藏的宝藏"),
    ("desert_pyramid", "Desert Pyramid", "沙漠神殿"),
    ("end_city", "End City", "末地城"),
    ("igloo", "Igloo", "雪屋"),
    ("jungle_temple", "Jungle Temple", "丛林神庙"),
    ("mansion", "Woodland Mansion", "林地府邸"),
    ("mineshaft", "Mineshaft", "废弃矿井"),
    ("nether_fortress", "Nether Fortress", "下界要塞"),
    ("nether_fossil", "Nether Fossil", "下界化石"),
    ("ocean_monument", "Ocean Monument", "海底神殿"),
    ("ocean_ruin", "Ocean Ruin", "海底遗迹"),
    ("pillager_outpost", "Pillager Outpost", "掠夺者前哨站"),
    ("ruined_portal", "Ruined Portal", "废弃传送门"),
    ("shipwreck", "Shipwreck", "沉船"),
    ("stronghold", "Stronghold", "要塞"),
    ("swamp_hut", "Swamp Hut", "沼泽小屋"),
    ("trail_ruins", "Trail Ruins", "试炼遗迹"),
    ("trial_chambers", "Trial Chambers", "试炼密室"),
    ("village", "Village", "村庄"),
    ("woodland_mansion", "Woodland Mansion (alt)", "林地府邸（备用）"),
];

/// Adjustable HUD / overlay parameters (Configs).
pub static CONFIG_KEYS: &[(&str, &str, &str)] = &[
    ("text_scale", "Text scale", "文字缩放"),
    ("text_shadow", "Text shadow", "文字阴影"),
    ("background", "Background", "背景"),
    ("sort_by_length", "Sort lines by length", "按行长度排序"),
    ("line_order", "Line order", "行顺序"),
    ("coord_format", "Coordinate format", "坐标格式"),
    ("time_format", "Time format", "时间格式"),
    ("line_width", "Line width", "渲染线宽"),
    ("chunk_radius", "Chunk border radius", "区块边界半径"),
    ("chunk_height", "Chunk border height", "区块边界高度"),
    ("chunk_color", "Chunk border color", "区块边界颜色"),
    ("chunk_neighbor_color", "Neighbor chunk color", "邻区块颜色"),
    ("structure_color", "Structure color", "结构边界颜色"),
    ("spawn_color", "Spawn chunk color", "出生点区块颜色"),
    ("slime_color", "Slime chunk color", "史莱姆区块颜色"),
    ("depth_test", "Depth tested", "遮挡测试"),
    ("beacon_color", "Beacon range color", "信标范围颜色"),
    ("grid_color", "Block grid color", "方块网格颜色"),
    ("light_color", "Light level color", "光照等级颜色"),
    ("tooltip_extensions", "Tooltip extensions", "提示框扩展"),
    ("container_preview", "Container preview", "容器预览"),
    ("servux_sync", "Servux sync", "Servux 同步"),
];

pub const MENU_KEY: &str = "key.keyboard.c";
pub const TOGGLE_KEY: &str = "key.keyboard.h";
pub const DEFAULT_SEED: i64 = 0;

#[derive(Default)]
pub struct State {
    pub enabled: bool,
    pub master_toggle: bool,
    pub menu_open: bool,
    pub category: usize,
    pub search: String,
    pub scroll: usize,
    pub seed: Option<i64>,
    pub seed_from_chat: bool,
    pub servux_registered: bool,
    pub servux_tps: Option<f32>,
    pub servux_mob_caps: Option<Vec<(String, u32, u32)>>,
    pub servux_weather: Option<(f32, f32, i64)>,
    pub servux_structures: Vec<(String, [i32; 6])>,
    pub servux_villagers: Vec<(String, String)>,
    pub servux_villages: Vec<[i32; 6]>,
    pub saved_seed: Option<i64>,
    pub screen_size: [f32; 2],
}

pub fn state() -> &'static Mutex<State> {
    static STATE: OnceLock<Mutex<State>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(State::default()))
}

pub fn with_state<R>(f: impl FnOnce(&mut State) -> R) -> R {
    let mut guard = state().lock().unwrap_or_else(|e| e.into_inner());
    f(&mut guard)
}

pub fn on(host: &dyn ClientHost, key: &str, default: bool) -> bool {
    host.setting_bool(key).unwrap_or(default)
}

pub fn f64_setting(host: &dyn ClientHost, key: &str, default: f64) -> f64 {
    host.setting_f64(key).unwrap_or(default)
}

pub fn color(host: &dyn ClientHost, key: &str, default: u32) -> u32 {
    host.setting_color(key).unwrap_or(default)
}

pub fn translations(zh: bool) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in INFO_LINES {
        out.push((line.label.into(), if zh { line.zh } else { line.en }.into()));
    }
    for toggle in RENDERERS {
        out.push((toggle.label.into(), if zh { toggle.zh } else { toggle.en }.into()));
    }
    for (key, en, zh_name) in STRUCTURES {
        out.push((format!("minihud.structure.{key}"), if zh { *zh_name } else { *en }.into()));
    }
    for (key, en, zh_name) in CONFIG_KEYS {
        out.push((format!("minihud.cfg.{key}"), if zh { *zh_name } else { *en }.into()));
    }
    out.push(("minihud.cfg.order.default".into(), "Default".into()));
    out.push(("minihud.cfg.order.reverse".into(), "Reverse".into()));
    out.push(("minihud.cfg.order.length".into(), "By length".into()));
    out.push(("minihud.cfg.format.classic".into(), "x: %.1f y: %.1f z: %.1f".into()));
    out.push(("minihud.cfg.format.compact".into(), "%.1f / %.1f / %.1f".into()));
    out.push(("minihud.cfg.format.24h".into(), "HH:MM".into()));
    out.push(("minihud.cfg.format.ticks".into(), "Ticks".into()));
    out.push(("minihud.key.toggle".into(), "Toggle MiniHUD".into()));
    out.push(("minihud.key.config".into(), "Open MiniHUD config (H+C)".into()));
    out.push(("minihud.cfg.master_toggle".into(), "MiniHUD enabled".into()));
    out.push(("minihud.cat.info".into(), "Info lines".into()));
    out.push(("minihud.cat.render".into(), "Renderers".into()));
    out.push(("minihud.cat.structures".into(), "Structures".into()));
    out
}

pub fn register_settings(r: &mut dyn Registrar) {
    for line in INFO_LINES {
        let _ = r.register_setting(SettingSpec::toggle(line.key, line.label, line.default));
    }
    for toggle in RENDERERS {
        let _ = r.register_setting(SettingSpec::toggle(toggle.key, toggle.label, toggle.default));
    }
    for (key, _en, _zh) in STRUCTURES {
        let full = format!("minihud.structure.{key}");
        let _ = r.register_setting(SettingSpec::toggle(
            format!("structure_{key}"),
            full,
            false,
        ));
    }
    for (key, _en, _zh) in CONFIG_KEYS {
        let spec = match *key {
            "text_scale" => SettingSpec::range("cfg_text_scale", "minihud.cfg.text_scale", 0.5, 2.0, 0.1, 1.0),
            "line_width" => SettingSpec::range("cfg_line_width", "minihud.cfg.line_width", 0.5, 10.0, 0.5, 2.0),
            "chunk_radius" => SettingSpec::range("cfg_chunk_radius", "minihud.cfg.chunk_radius", 0.0, 8.0, 1.0, 1.0),
            "chunk_height" => SettingSpec::range("cfg_chunk_height", "minihud.cfg.chunk_height", 8.0, 256.0, 8.0, 32.0),
            "line_order" => SettingSpec::choice("cfg_line_order", "minihud.cfg.line_order", ["minihud.cfg.order.default", "minihud.cfg.order.reverse", "minihud.cfg.order.length"], 0),
            "coord_format" => SettingSpec::choice("cfg_coord_format", "minihud.cfg.coord_format", ["minihud.cfg.format.classic", "minihud.cfg.format.compact"], 0),
            "time_format" => SettingSpec::choice("cfg_time_format", "minihud.cfg.time_format", ["minihud.cfg.format.24h", "minihud.cfg.format.ticks"], 0),
            "chunk_color" => SettingSpec::color("cfg_chunk_color", "minihud.cfg.chunk_color", 0xFF_FF_FF_FF),
            "chunk_neighbor_color" => SettingSpec::color("cfg_chunk_neighbor_color", "minihud.cfg.chunk_neighbor_color", 0x60_FF_FF_FF),
            "structure_color" => SettingSpec::color("cfg_structure_color", "minihud.cfg.structure_color", 0xFF_00_C8_FF),
            "spawn_color" => SettingSpec::color("cfg_spawn_color", "minihud.cfg.spawn_color", 0xFF_00_FF_00),
            "slime_color" => SettingSpec::color("cfg_slime_color", "minihud.cfg.slime_color", 0xFF_00_FF_FF),
            "beacon_color" => SettingSpec::color("cfg_beacon_color", "minihud.cfg.beacon_color", 0x60_66_FF_FF),
            "grid_color" => SettingSpec::color("cfg_grid_color", "minihud.cfg.grid_color", 0x40_FF_FF_FF),
            "light_color" => SettingSpec::color("cfg_light_color", "minihud.cfg.light_color", 0xFF_FF_FF_00),
            "text_shadow" => SettingSpec::toggle("cfg_text_shadow", "minihud.cfg.text_shadow", true),
            "background" => SettingSpec::toggle("cfg_background", "minihud.cfg.background", true),
            "sort_by_length" => SettingSpec::toggle("cfg_sort_by_length", "minihud.cfg.sort_by_length", false),
            "depth_test" => SettingSpec::toggle("cfg_depth_test", "minihud.cfg.depth_test", false),
            "tooltip_extensions" => SettingSpec::toggle("cfg_tooltip_extensions", "minihud.cfg.tooltip_extensions", true),
            "container_preview" => SettingSpec::toggle("cfg_container_preview", "minihud.cfg.container_preview", true),
            "servux_sync" => SettingSpec::toggle("cfg_servux_sync", "minihud.cfg.servux_sync", true),
            _ => continue,
        };
        let _ = r.register_setting(spec);
    }
    // H master toggle; H+C opens the config screen (C is only acted on while H is held).
    let _ = r.register_key_mapping(
        mod_api::KeyRegistration::new("toggle", TOGGLE_KEY)
            .label("minihud.key.toggle"),
    );
    let _ = r.register_key_mapping(
        mod_api::KeyRegistration::new("config", MENU_KEY)
            .label("minihud.key.config"),
    );
    // Per-line / per-renderer / per-structure hotkeys, unbound by default and
    // assignable under Options > Controls or via /minihud hotkey.
    for line in INFO_LINES {
        let _ = r.register_key_mapping(
            mod_api::KeyRegistration::new(line.key, "key.keyboard.unknown")
                .label(line.label)
                .category("minihud.cat.info"),
        );
    }
    for toggle in RENDERERS {
        let _ = r.register_key_mapping(
            mod_api::KeyRegistration::new(toggle.key, "key.keyboard.unknown")
                .label(toggle.label)
                .category("minihud.cat.render"),
        );
    }
    for (key, ..) in STRUCTURES {
        let _ = r.register_key_mapping(
            mod_api::KeyRegistration::new(*key, "key.keyboard.unknown")
                .label(Box::leak(format!("minihud.structure.{key}").into_boxed_str()))
                .category("minihud.cat.structures"),
        );
    }
    let _ = r.register_setting(SettingSpec::toggle(
        "master_toggle",
        "minihud.cfg.master_toggle",
        true,
    ));
}
