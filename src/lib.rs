//! MiniHUD 26.4 for Horizon: 64 info lines, 45 renderer toggles, 23 structures,
//! MaLiLib-style configuration screen, per-option hotkeys, `/minihud` commands,
//! tooltip extensions, container previews and Servux-aware overlays.

mod commands;
mod config;
mod hud;
mod keys;
mod menu;
mod overlay;
mod servux;
mod tooltip;

use mod_api::{
    ClientChatEvent, ClientHost, ClientPacketEvent, ClientSetupEvent, ClientTickPreEvent,
    CommandEvent, DebugRendererDrawEvent, Flow,
    GuiRenderPostEvent, Hooks, ItemTooltipEvent, RegisterClientCommandsEvent,
    RegisterDebugEntriesEvent, RegisterDebugRenderersEvent, Registrar,
    RegistrationContext, RenderTooltipPreEvent, ScreenCharTypedPreEvent,
    ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent,
    ScreenMouseScrolledPreEvent, ScreenRenderPostEvent, Text,
};

#[derive(Default)]
pub struct MiniHud;

#[mod_api::horizon_mod]
impl Hooks for MiniHud {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        config::register_settings(r);
    }

    fn client_setup(&self, host: &mut dyn ClientHost, _event: &mut ClientSetupEvent) {
        let _ = host.set_translations("en_us", &config::translations(false));
        let _ = host.set_translations("zh_cn", &config::translations(true));
        let seed = keys::load_seed(host);
        config::with_state(|s| {
            s.enabled = true;
            s.master_toggle = host.setting_bool("master_toggle").unwrap_or(true);
            s.saved_seed = seed;
            s.seed = seed;
        });
    }

    fn register_debug_entries(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterDebugEntriesEvent<'_>,
    ) {
        overlay::register_entries(event);
    }

    fn register_debug_renderers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterDebugRenderersEvent<'_>,
    ) {
        overlay::register_renderers(event);
    }

    fn register_client_commands(
        &self,
        _host: &mut dyn ClientHost,
        event: &mut RegisterClientCommandsEvent<'_>,
    ) {
        commands::register(event);
    }

    fn command(&self, host: &mut dyn ClientHost, event: &mut CommandEvent<'_>) -> Flow {
        if commands::run(host, event.command) {
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, event: &mut ClientTickPreEvent) {
        keys::tick(host, event);
        servux::tick(host);
    }

    fn gui_render_post(&self, host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
        hud::render(host, event);
        tooltip::inventory_overlay(host, event.batch);
    }

    fn debug_renderer_draw(&self, host: &dyn ClientHost, event: &mut DebugRendererDrawEvent<'_>) {
        overlay::draw(host, event);
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        tooltip::tooltip(host, event);
    }

    fn render_tooltip_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut RenderTooltipPreEvent<'_>,
    ) -> Flow {
        tooltip::render_tooltip_pre(host, event);
        Flow::Continue
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        menu::render(host, event);
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        menu::mouse(host, event)
    }

    fn screen_mouse_scrolled_pre(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        menu::scroll(event)
    }

    fn screen_key_pressed_pre(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        menu::key(event)
    }

    fn screen_char_typed_pre(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        menu::character(event)
    }

    fn client_chat(&self, host: &mut dyn ClientHost, event: &mut ClientChatEvent<'_>) -> Flow {
        if keys::chat(host, event.message) {
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn client_packet(&self, host: &mut dyn ClientHost, event: &mut ClientPacketEvent<'_>) {
        if let Some(payload) = &event.packet.custom_payload {
            servux::on_packet(host, &payload.channel, &payload.data);
        }
    }
}
