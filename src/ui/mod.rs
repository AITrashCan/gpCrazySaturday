use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{App, ClickEvent, Div, ElementId, Entity, Rgba, SharedString, Window, div, px, rgb};

use crate::theme;

pub mod dialogs;
pub mod finished;
pub mod fixed_participants;
pub mod game_screen;
pub mod setup;
pub mod sidebar;

/// 顶部深蓝标题栏
pub fn header_bar(title: impl Into<String>) -> Div {
    div()
        .w_full()
        .h(px(56.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .bg(theme::HEADER)
        .child(
            div()
                .text_xl()
                .font_weight(gpui_kit::FontWeight::BOLD)
                .text_color(rgb(0xffffff))
                .child(title.into()),
        )
}

/// 卡片分区标题栏
pub fn section_header(title: impl Into<String>, bg: Rgba) -> Div {
    div()
        .w_full()
        .h(px(34.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .bg(bg)
        .child(
            div()
                .text_sm()
                .font_weight(gpui_kit::FontWeight::BOLD)
                .text_color(rgb(0xffffff))
                .child(title.into()),
        )
}

/// 初始 HP 展示（数字 + 圆点）
pub fn hp_dots(hp: i32) -> String {
    format!("{}  {}", hp, "●".repeat(hp.max(0) as usize))
}

/// 剩余 1 条命标红
pub fn hp_color(current: i32) -> Rgba {
    if current <= 1 {
        theme::RED
    } else {
        theme::TEXT
    }
}

/// 单选风格的小按钮（选中高亮）
pub fn choice_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Button {
    let button = Button::new(id).label(label).small();
    let button = if selected {
        button.primary()
    } else {
        button.outline()
    };
    button.on_click(on_click)
}

/// 表单行：左侧标签 + 右侧输入框
pub fn form_row(label: impl Into<String>, input: &Entity<InputState>) -> Div {
    div()
        .flex()
        .items_center()
        .gap_2()
        .w_full()
        .child(
            div()
                .w(px(96.))
                .flex_none()
                .text_sm()
                .text_color(theme::TEXT)
                .child(label.into()),
        )
        .child(Input::new(input).w_full())
}

/// 空状态占位文字
pub fn empty_row(text: impl Into<String>) -> Div {
    div()
        .w_full()
        .py_4()
        .flex()
        .justify_center()
        .text_sm()
        .text_color(theme::TEXT_MUTED)
        .child(text.into())
}
