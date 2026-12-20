use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, ClickEvent, Div, ElementId, Entity, FontWeight, Pixels, Rgba, SharedString, Window, div,
    linear_color_stop, linear_gradient, px,
};

use crate::app::HP_MAX;
use crate::theme;

pub mod dialogs;
pub mod finished;
pub mod fixed_participants;
pub mod game_screen;
pub mod setup;
pub mod sidebar;
pub mod table_card;

/// 实心爱心（Lucide Heart 路径，填充 currentColor）。assets 目录只有描边款，
/// 这里内嵌一份填充款用于区分「剩余 HP」与「已失去 HP」。
const HEART_FILLED_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="currentColor" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z"/></svg>"#;

/// 顶部渐变标题栏（深蓝 → 墨绿，底部暖金细线）
pub fn header_bar(title: impl Into<SharedString>) -> Div {
    div()
        .w_full()
        .h(px(60.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .gap_2()
        .px_4()
        .bg(linear_gradient(
            90.,
            linear_color_stop(theme::HEADER_START, 0.),
            linear_color_stop(theme::HEADER_END, 1.),
        ))
        .border_b_2()
        .border_color(theme::HEADER_ACCENT)
        .shadow_sm()
        .child(
            div()
                .flex_none()
                .child(icon(IconName::Trophy, px(22.), theme::GOLD)),
        )
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_xl()
                .font_weight(FontWeight::BOLD)
                .text_color(theme::WHITE)
                .child(title.into()),
        )
}

/// 卡片分区标题栏（由传入主色生成渐变）
pub fn section_header(title: impl Into<SharedString>, bg: Rgba) -> Div {
    div()
        .w_full()
        .h(px(38.))
        .flex_none()
        .flex()
        .items_center()
        .px_3()
        .bg(linear_gradient(
            90.,
            linear_color_stop(bg, 0.),
            linear_color_stop(theme::darken(bg, 0.22), 1.),
        ))
        .border_b_1()
        .border_color(theme::darken(bg, 0.32))
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_sm()
                .font_weight(FontWeight::BOLD)
                .text_color(theme::WHITE)
                .child(title.into()),
        )
}

/// 统一卡片容器：白底、柔和边框、圆角与轻微阴影
pub fn card() -> Div {
    div()
        .flex()
        .flex_col()
        .bg(theme::SURFACE)
        .border_1()
        .border_color(theme::BORDER_SOFT)
        .rounded(px(theme::RADIUS_MD))
        .shadow_sm()
        .overflow_hidden()
}

/// 底栏分组用的细分隔线
pub fn soft_divider() -> Div {
    div()
        .w(px(1.))
        .h(px(26.))
        .flex_none()
        .bg(theme::BORDER_SOFT)
}

/// 统一图标封装（图标来自 gpui-kit assets 目录）
pub fn icon(name: IconName, size: Pixels, color: Rgba) -> Icon {
    Icon::new(name).size(size).text_color(color)
}

/// 圆角胶囊标签
pub fn pill_badge(label: impl Into<SharedString>, bg: Rgba, fg: Rgba) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(4.))
        .h(px(22.))
        .px(px(8.))
        .rounded_full()
        .bg(bg)
        .text_xs()
        .font_weight(FontWeight::BOLD)
        .text_color(fg)
        .child(label.into())
}

fn heart_glyph(filled: bool, size: Pixels, color: Rgba) -> Icon {
    if filled {
        Icon::default()
            .data(HEART_FILLED_SVG)
            .size(size)
            .text_color(color)
    } else {
        Icon::new(IconName::Heart).size(size).text_color(color)
    }
}

/// 爱心生命值：前 current 颗为实心红心，其余为空心爱心（empty_color 由调用方按背景选择）
pub fn hp_hearts(current: i32, initial: i32, heart_size: Pixels, empty_color: Rgba) -> Div {
    let total = initial.clamp(0, HP_MAX);
    let remaining = current.clamp(0, total);
    let filled_color = if current <= 1 {
        theme::HEART_LOW
    } else {
        theme::HEART
    };
    let hearts: Vec<Icon> = (0..total)
        .map(|index| {
            if index < remaining {
                heart_glyph(true, heart_size, filled_color)
            } else {
                heart_glyph(false, heart_size, empty_color)
            }
        })
        .collect();
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(1.))
        .children(hearts)
}

/// 爱心 + `current/initial` 数字；HP≤1 时数字使用 warning_color 警示
pub fn hp_value(
    current: i32,
    initial: i32,
    heart_size: Pixels,
    empty_color: Rgba,
    text_color: Rgba,
    warning_color: Rgba,
) -> Div {
    let number_color = if current <= 1 {
        warning_color
    } else {
        text_color
    };
    div()
        .flex()
        .items_center()
        .gap(px(5.))
        .child(hp_hearts(current, initial, heart_size, empty_color))
        .child(
            div()
                .flex_none()
                .font_family(theme::MONO_FONT_FAMILY)
                .text_xs()
                .font_weight(FontWeight::BOLD)
                .text_color(number_color)
                .child(format!("{current}/{initial}")),
        )
}

/// 表单里的 HP 选择预览：暖金底 + 实心爱心
pub fn hp_preview(hp: i32) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .self_start()
        .h(px(26.))
        .px_2()
        .rounded(px(8.))
        .bg(theme::GOLD_BG)
        .border_1()
        .border_color(theme::GOLD_LIGHT)
        .child(hp_hearts(hp, hp, px(13.), theme::HEART_EMPTY_LIGHT))
}

/// 带 Info 图标的弱化提示行（文本可自动换行）
pub fn hint_row(text: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .items_start()
        .gap_1()
        .w_full()
        .text_xs()
        .text_color(theme::TEXT_MUTED)
        .child(
            div()
                .flex_none()
                .child(icon(IconName::Info, px(13.), theme::TEXT_MUTED)),
        )
        .child(div().flex_1().min_w_0().child(text.into()))
}

/// 剩余 1 条命时的姓名/文字警示色
pub fn hp_color(current: i32) -> Rgba {
    if current <= 1 {
        theme::RED
    } else {
        theme::TEXT
    }
}

/// 分段切换控件容器：内嵌白色圆角条，配合 choice_button 使用
pub fn segmented_control() -> Div {
    div()
        .flex()
        .items_center()
        .gap_1()
        .p(px(3.))
        .rounded(px(8.))
        .bg(theme::SURFACE)
        .border_1()
        .border_color(theme::BORDER_SOFT)
}

/// 单选风格的圆角小按钮（选中高亮）
pub fn choice_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Button {
    let button = Button::new(id).label(label).small().rounded(px(8.));
    let button = if selected {
        button.primary().shadow_xs()
    } else {
        button.outline()
    };
    button.on_click(on_click)
}

/// 表单左侧标签（固定宽度，供 form_row 与自定义表单行复用）
pub fn form_label(label: impl Into<SharedString>) -> Div {
    div()
        .w(px(96.))
        .flex_none()
        .text_sm()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::TEXT)
        .child(label.into())
}

/// 表单行：左侧标签 + 右侧输入框
pub fn form_row(label: impl Into<SharedString>, input: &Entity<InputState>) -> Div {
    div()
        .flex()
        .items_center()
        .gap_2()
        .w_full()
        .child(form_label(label))
        .child(Input::new(input).w_full())
}

/// 空状态占位文字
pub fn empty_row(text: impl Into<SharedString>) -> Div {
    div()
        .w_full()
        .py_6()
        .flex()
        .items_center()
        .justify_center()
        .gap_1()
        .text_sm()
        .text_color(theme::TEXT_MUTED)
        .child(icon(IconName::Info, px(14.), theme::TEXT_MUTED))
        .child(text.into())
}

/// 排行前三名（金 / 银 / 铜）徽章配色，其余名次使用中性色
fn rank_badge_colors(index: usize) -> (Rgba, Rgba) {
    match index {
        0 => (theme::GOLD, theme::HEADER),
        1 => (theme::SILVER, theme::HEADER),
        2 => (theme::BRONZE, theme::WHITE),
        _ => (theme::PANEL_BG, theme::TEXT_MUTED),
    }
}

/// 排名圆形徽章（按名次自动使用金 / 银 / 铜 / 中性配色）
pub fn rank_badge(index: usize, size: Pixels) -> Div {
    let (background, foreground) = rank_badge_colors(index);
    div()
        .size(size)
        .flex_none()
        .rounded_full()
        .bg(background)
        .flex()
        .items_center()
        .justify_center()
        .text_xs()
        .font_weight(FontWeight::BOLD)
        .text_color(foreground)
        .child((index + 1).to_string())
}
