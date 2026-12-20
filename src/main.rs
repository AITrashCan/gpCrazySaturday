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
    WindowOptions, div, px, size,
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

        let mut root = div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme::BG)
            .text_color(theme::TEXT)
            .font_family("Microsoft YaHei")
            .child(content);

        if let Some(dialog) = self.render_dialog(cx) {
            root = root.child(dialog);
        }
        root
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx: &mut App| {
            gpui_kit::init(cx);
            Theme::global_mut(cx).font_family = "Microsoft YaHei".into();

            let bounds = Bounds::centered(None, size(px(1400.), px(860.)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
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
