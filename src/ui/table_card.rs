use gpui_kit::assets::IconName;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, ClickEvent, Context, Div, FontWeight, Pixels, Rgba, div, linear_color_stop,
    linear_gradient, px,
};

use crate::app::CrazySaturdayApp;
use crate::game::player::Player;
use crate::game::table::Table;
use crate::theme;
use crate::ui::{hp_hearts, hp_value, icon};

/// 球桌造型的球台卡片：桌沿、四角袋口、台呢、选手座位与候补席。
pub fn render_table_card(
    app: &CrazySaturdayApp,
    table: &Table,
    cx: &mut Context<CrazySaturdayApp>,
) -> AnyElement {
    let table_id = table.table_id;
    let closing = app.game.tables_to_close.contains(&table_id);
    let host = table.host.and_then(|id| app.game.player(id));
    let challenger = table.challenger.and_then(|id| app.game.player(id));
    let has_match = table.has_match();

    let (rail_from, rail_to, rail_border) = if closing {
        (
            theme::CLOSING_RAIL_LIGHT,
            theme::CLOSING_RAIL_DARK,
            theme::CLOSING_BORDER,
        )
    } else {
        (theme::RAIL_LIGHT, theme::RAIL_DARK, theme::RAIL_DARK)
    };
    let (felt_from, felt_to, felt_border) = if closing {
        (
            theme::CLOSING_FELT_LIGHT,
            theme::CLOSING_FELT_DARK,
            theme::CLOSING_BORDER,
        )
    } else {
        (theme::FELT_LIGHT, theme::FELT_DARK, theme::CUSHION)
    };
    let seat_bg = if closing {
        theme::CLOSING_SEAT
    } else {
        theme::FELT_SEAT
    };

    let header = div()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .h(px(22.))
                .px(px(7.))
                .rounded_full()
                .bg(seat_bg)
                .child(icon(IconName::Table2, px(13.), theme::WHITE))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme::WHITE)
                        .child(format!("{table_id}号球台")),
                ),
        )
        .child(if closing {
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .h(px(22.))
                .px(px(7.))
                .rounded_full()
                .bg(theme::RED)
                .shadow_xs()
                .child(icon(IconName::CircleAlert, px(13.), theme::WHITE))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme::WHITE)
                        .child("已标记撤台"),
                )
                .into_any_element()
        } else {
            Button::new(format!("close-table-{table_id}"))
                .label("撤台")
                .warning()
                .xsmall()
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.request_close_table(table_id, window, cx);
                }))
                .into_any_element()
        });

    let host_action = if has_match {
        let host_id = table.host;
        Some(
            Button::new(format!("eliminate-host-{table_id}"))
                .label("判负")
                .danger()
                .xsmall()
                .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                    if let Some(player_id) = host_id {
                        this.request_eliminate(player_id, table_id, cx);
                    }
                }))
                .into_any_element(),
        )
    } else {
        None
    };
    let challenger_action = if has_match {
        let challenger_id = table.challenger;
        Some(
            Button::new(format!("eliminate-challenger-{table_id}"))
                .label("判负")
                .danger()
                .xsmall()
                .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                    if let Some(player_id) = challenger_id {
                        this.request_eliminate(player_id, table_id, cx);
                    }
                }))
                .into_any_element(),
        )
    } else {
        None
    };

    let host_seat = player_seat(
        "擂主",
        theme::GOLD,
        theme::HEADER,
        host,
        "等待中...",
        seat_bg,
        host_action,
    );
    let challenger_seat = player_seat(
        "挑战者",
        theme::BLUE,
        theme::WHITE,
        challenger,
        "等待中...",
        seat_bg,
        challenger_action,
    );

    let vs_divider = div()
        .flex()
        .items_center()
        .gap_2()
        .child(div().flex_1().h(px(1.)).bg(theme::FELT_LINE))
        .child(
            div()
                .size(px(8.))
                .rounded_full()
                .bg(theme::WHITE)
                .border_1()
                .border_color(theme::FELT_DARK),
        )
        .child(div().flex_1().h(px(1.)).bg(theme::FELT_LINE));

    let mut waiting_chips: Vec<AnyElement> = Vec::new();
    if table.waiting.is_empty() {
        waiting_chips.push(
            div()
                .text_xs()
                .text_color(theme::FELT_TEXT_MUTED)
                .child("暂无候补")
                .into_any_element(),
        );
    } else {
        for &player_id in &table.waiting {
            if let Some(player) = app.game.player(player_id) {
                waiting_chips.push(
                    div()
                        .flex()
                        .items_center()
                        .max_w_full()
                        .min_w_0()
                        .gap(px(3.))
                        .h(px(20.))
                        .px(px(5.))
                        .rounded_full()
                        .bg(theme::FELT_CHIP)
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::WHITE)
                                .child(player.name.clone()),
                        )
                        .child(hp_hearts(
                            player.current_lives,
                            player.initial_lives,
                            px(8.),
                            theme::HEART_EMPTY,
                        ))
                        .into_any_element(),
                );
            }
        }
    }

    let waiting_panel = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .rounded(px(8.))
        .bg(theme::FELT_SEAT_EMPTY)
        .px(px(8.))
        .py(px(4.))
        .child(
            div()
                .flex_none()
                .text_xs()
                .font_weight(FontWeight::BOLD)
                .text_color(theme::FELT_TEXT_MUTED)
                .child("候补席"),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(3.))
                .children(waiting_chips),
        );

    let felt = div()
        .relative()
        .flex()
        .flex_col()
        .gap(px(4.))
        .rounded(px(9.))
        .p(px(6.))
        .bg(linear_gradient(
            180.,
            linear_color_stop(felt_from, 0.),
            linear_color_stop(felt_to, 1.),
        ))
        .border_1()
        .border_color(felt_border)
        .child(header)
        .child(host_seat)
        .child(vs_divider)
        .child(challenger_seat)
        .child(waiting_panel);

    div()
        .relative()
        .w(px(280.))
        .flex_none()
        .rounded(px(theme::RADIUS_LG))
        .p(px(5.))
        .bg(linear_gradient(
            135.,
            linear_color_stop(rail_from, 0.),
            linear_color_stop(rail_to, 1.),
        ))
        .border_1()
        .border_color(rail_border)
        .shadow_md()
        .child(felt)
        .child(corner_pocket(Some(px(2.)), None, Some(px(2.)), None))
        .child(corner_pocket(Some(px(2.)), None, None, Some(px(2.))))
        .child(corner_pocket(None, Some(px(2.)), Some(px(2.)), None))
        .child(corner_pocket(None, Some(px(2.)), None, Some(px(2.))))
        .into_any_element()
}

fn player_seat(
    role_label: &'static str,
    role_bg: Rgba,
    role_fg: Rgba,
    player: Option<&Player>,
    empty_text: &'static str,
    seat_bg: Rgba,
    action: Option<AnyElement>,
) -> Div {
    match player {
        Some(player) => div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .rounded(px(8.))
            .bg(seat_bg)
            .px(px(8.))
            .py(px(5.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .h(px(16.))
                            .px(px(5.))
                            .rounded_full()
                            .bg(role_bg)
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(role_fg)
                            .child(role_label),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme::WHITE)
                            .child(player.name.clone()),
                    )
                    .when_some(action, |seat_row, button| seat_row.child(button)),
            )
            .child(hp_value(
                player.current_lives,
                player.initial_lives,
                px(11.),
                theme::HEART_EMPTY,
                theme::WHITE,
                theme::GOLD_LIGHT,
            )),
        None => div()
            .flex()
            .items_center()
            .gap_1()
            .h(px(46.))
            .rounded(px(8.))
            .bg(theme::FELT_SEAT_EMPTY)
            .px(px(8.))
            .child(icon(IconName::CircleUser, px(15.), theme::FELT_TEXT_MUTED))
            .child(
                div()
                    .text_sm()
                    .text_color(theme::FELT_TEXT_MUTED)
                    .child(empty_text),
            ),
    }
}

fn corner_pocket(
    top: Option<Pixels>,
    bottom: Option<Pixels>,
    left: Option<Pixels>,
    right: Option<Pixels>,
) -> Div {
    let mut pocket = div()
        .absolute()
        .size(px(11.))
        .rounded_full()
        .bg(theme::POCKET)
        .border_1()
        .border_color(theme::CUSHION);
    if let Some(value) = top {
        pocket = pocket.top(value);
    }
    if let Some(value) = bottom {
        pocket = pocket.bottom(value);
    }
    if let Some(value) = left {
        pocket = pocket.left(value);
    }
    if let Some(value) = right {
        pocket = pocket.right(value);
    }
    pocket
}
