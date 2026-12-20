#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod app;
mod export;
mod fixed_participants;
mod game;
mod theme;
mod ui;

use gpui_kit::component::Theme;
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, Context, IntoElement, Render, TitlebarOptions, Window, WindowBounds,
    WindowOptions, div, linear_color_stop, linear_gradient, px, size,
};

use app::{CrazySaturdayApp, Screen};

impl Render for CrazySaturdayApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = match self.screen {
            Screen::Setup => self.render_setup(cx),
            Screen::Game => self.render_game(cx),
            Screen::Finished => self.render_finished(cx),
            Screen::FixedParticipants => self.render_fixed_participants(cx),
        };

        let root = div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(linear_gradient(
                160.,
                linear_color_stop(theme::BG_TOP, 0.),
                linear_color_stop(theme::BG_BOTTOM, 1.),
            ))
            .text_color(theme::TEXT)
            .font_family(theme::FONT_FAMILY)
            .child(content);

        root.when_some(self.render_dialog(cx), |root, dialog| root.child(dialog))
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(|cx: &mut App| {
            gpui_kit::init(cx);
            Theme::update(cx, |theme| {
                theme.font_family = theme::FONT_FAMILY.into();
                theme.mono_font_family = theme::MONO_FONT_FAMILY.into();
                theme.mono_font_size = px(13.);
                theme.radius = px(8.);
                theme.radius_lg = px(12.);
                theme.shadow = true;

                let colors = &mut theme.colors;
                colors.background = theme::SURFACE.into();
                colors.foreground = theme::TEXT.into();
                colors.border = theme::BORDER_SOFT.into();
                colors.input = theme::INPUT_BORDER.into();
                colors.ring = theme::BLUE.into();
                colors.caret = theme::HEADER.into();
                colors.selection = theme::SELECTION.into();
                colors.link = theme::BLUE.into();
                colors.link_hover = theme::BLUE_HOVER.into();
                colors.link_active = theme::BLUE_ACTIVE.into();
                colors.muted = theme::PANEL_BG.into();
                colors.muted_foreground = theme::TEXT_MUTED.into();
                colors.accent = theme::ROW_HOVER.into();
                colors.accent_foreground = theme::HEADER.into();
                colors.popover = theme::SURFACE.into();
                colors.popover_foreground = theme::TEXT.into();
                colors.overlay = theme::OVERLAY.into();
                colors.scrollbar_thumb = theme::SCROLLBAR_THUMB.into();
                colors.scrollbar_thumb_hover = theme::SCROLLBAR_THUMB_HOVER.into();

                colors.button = theme::PANEL_BG.into();
                colors.button_hover = theme::ROW_HOVER.into();
                colors.button_active = theme::BUTTON_ACTIVE.into();
                colors.button_foreground = theme::TEXT.into();

                colors.primary = theme::HEADER.into();
                colors.primary_hover = theme::PRIMARY_HOVER.into();
                colors.primary_active = theme::PRIMARY_ACTIVE.into();
                colors.primary_foreground = theme::WHITE.into();
                colors.button_primary = colors.primary;
                colors.button_primary_hover = colors.primary_hover;
                colors.button_primary_active = colors.primary_active;
                colors.button_primary_foreground = colors.primary_foreground;

                colors.secondary = theme::PANEL_BG.into();
                colors.secondary_hover = theme::SECONDARY_HOVER.into();
                colors.secondary_active = theme::SECONDARY_ACTIVE.into();
                colors.secondary_foreground = theme::HEADER.into();
                colors.button_secondary = colors.secondary;
                colors.button_secondary_hover = colors.secondary_hover;
                colors.button_secondary_active = colors.secondary_active;
                colors.button_secondary_foreground = colors.secondary_foreground;

                colors.success = theme::GREEN.into();
                colors.success_hover = theme::GREEN_HOVER.into();
                colors.success_active = theme::GREEN_ACTIVE.into();
                colors.success_foreground = theme::WHITE.into();
                colors.button_success = colors.success;
                colors.button_success_hover = colors.success_hover;
                colors.button_success_active = colors.success_active;
                colors.button_success_foreground = colors.success_foreground;

                colors.warning = theme::ORANGE.into();
                colors.warning_hover = theme::ORANGE_HOVER.into();
                colors.warning_active = theme::ORANGE_ACTIVE.into();
                // 暖橙底上用深海军蓝文字，对比度远高于白字
                colors.warning_foreground = theme::HEADER.into();
                colors.button_warning = colors.warning;
                colors.button_warning_hover = colors.warning_hover;
                colors.button_warning_active = colors.warning_active;
                colors.button_warning_foreground = colors.warning_foreground;

                colors.danger = theme::RED.into();
                colors.danger_hover = theme::RED_HOVER.into();
                colors.danger_active = theme::RED_ACTIVE.into();
                colors.danger_foreground = theme::WHITE.into();
                colors.button_danger = colors.danger;
                colors.button_danger_hover = colors.danger_hover;
                colors.button_danger_active = colors.danger_active;
                colors.button_danger_foreground = colors.danger_foreground;

                colors.info = theme::BLUE.into();
                colors.info_hover = theme::BLUE_HOVER.into();
                colors.info_active = theme::BLUE_ACTIVE.into();
                colors.info_foreground = theme::WHITE.into();
                colors.button_info = colors.info;
                colors.button_info_hover = colors.info_hover;
                colors.button_info_active = colors.info_active;
                colors.button_info_foreground = colors.info_foreground;

                colors.group_box = theme::PANEL_BG.into();
                colors.group_box_foreground = theme::TEXT.into();
                colors.progress_bar = theme::BLUE.into();
                colors.skeleton = theme::PANEL_BG.into();
                colors.switch = theme::INPUT_BORDER.into();
                colors.switch_thumb = theme::SURFACE.into();

                colors.list = theme::SURFACE.into();
                colors.list_even = theme::ROW_ALT.into();
                colors.list_head = theme::LIST_HEADER_BG.into();
                colors.list_hover = theme::ROW_HOVER.into();
                colors.list_active = theme::ROW_SELECTED.into();
                colors.list_active_border = theme::BLUE.into();
                colors.list_highlight_foreground = theme::BLUE.into();

                colors.table = theme::SURFACE.into();
                colors.table_even = theme::ROW_ALT.into();
                colors.table_head = theme::LIST_HEADER_BG.into();
                colors.table_head_foreground = theme::TEXT.into();
                colors.table_hover = theme::ROW_HOVER.into();
                colors.table_active = theme::ROW_SELECTED.into();
                colors.table_active_border = theme::BLUE.into();
                colors.table_row_border = theme::ROW_DIVIDER.into();

                colors.tab = theme::SURFACE.into();
                colors.tab_active = theme::SURFACE.into();
                colors.tab_active_foreground = theme::HEADER.into();
                colors.tab_foreground = theme::TEXT_MUTED.into();
                colors.tab_bar = theme::PANEL_BG.into();
                colors.tab_bar_segmented = theme::PANEL_BG.into();

                colors.title_bar = theme::HEADER.into();
                colors.title_bar_border = theme::HEADER.into();
                colors.status_bar = theme::SURFACE.into();
                colors.status_bar_border = theme::BORDER_SOFT.into();
                colors.window_border = theme::BORDER_SOFT.into();

                colors.red = theme::RED.into();
                colors.red_light = theme::RED_HOVER.into();
                colors.green = theme::GREEN.into();
                colors.green_light = theme::GREEN_HOVER.into();
                colors.blue = theme::BLUE.into();
                colors.blue_light = theme::BLUE_HOVER.into();
                colors.yellow = theme::ORANGE.into();
                colors.yellow_light = theme::GOLD_LIGHT.into();
            });

            let bounds = Bounds::centered(None, size(px(1400.), px(860.)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(1180.), px(720.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("疯狂星期六抢1大赛".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };
            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| CrazySaturdayApp::new(window, cx))
            })
            .detach_and_log_err(cx);
        });
}
