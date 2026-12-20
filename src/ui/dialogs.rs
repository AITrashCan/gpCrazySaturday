use gpui_kit::assets::IconName;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::Input;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, ClickEvent, Context, FontWeight, SharedString, div, linear_color_stop,
    linear_gradient, px,
};

use crate::app::{
    CrazySaturdayApp, DialogState, DialogSubmitKind, HP_MAX, HP_MIN, parse_table_ids,
};
use crate::theme;
use crate::ui::{
    choice_button, form_label, form_row, hint_row, hp_color, hp_hearts, hp_preview, icon,
    pill_badge,
};

impl CrazySaturdayApp {
    pub fn render_dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let dialog = self.dialog.as_ref()?;

        let (title, body, error, confirm_label, danger, kind): (
            &'static str,
            AnyElement,
            SharedString,
            &'static str,
            bool,
            DialogSubmitKind,
        ) = match dialog {
            DialogState::Start {
                name,
                order,
                count,
                error,
            } => {
                let minus = Button::new("start-count-minus")
                    .icon(IconName::Minus)
                    .small()
                    .outline()
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.adjust_start_count(-1, window, cx)
                    }));
                let plus = Button::new("start-count-plus")
                    .icon(IconName::Plus)
                    .small()
                    .outline()
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.adjust_start_count(1, window, cx)
                    }));

                let order_text = order.read(cx).value();
                let preview_text = order_text.trim();
                let order_preview: AnyElement = match parse_table_ids(preview_text) {
                    Ok(table_ids) => {
                        let mut chips: Vec<AnyElement> = Vec::new();
                        for (index, table_id) in table_ids.iter().enumerate() {
                            if index > 0 {
                                chips.push(
                                    div()
                                        .text_xs()
                                        .text_color(theme::TEXT_MUTED)
                                        .child("→")
                                        .into_any_element(),
                                );
                            }
                            chips.push(
                                pill_badge(table_id.to_string(), theme::BLUE, theme::WHITE)
                                    .into_any_element(),
                            );
                        }
                        div()
                            .flex()
                            .items_center()
                            .flex_wrap()
                            .gap_1()
                            .children(chips)
                            .into_any_element()
                    }
                    Err(error) => div()
                        .text_sm()
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme::RED)
                        .child(error)
                        .into_any_element(),
                };

                let body = div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .w_full()
                    .child(form_row("比赛名称：", name))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .w_full()
                            .child(form_label("球桌数量："))
                            .child(minus)
                            .child(
                                div()
                                    .w(px(44.))
                                    .h(px(30.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(8.))
                                    .bg(theme::PANEL_BG)
                                    .border_1()
                                    .border_color(theme::BORDER_SOFT)
                                    .text_lg()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(theme::HEADER)
                                    .child(count.to_string()),
                            )
                            .child(plus)
                            .child(div().text_sm().text_color(theme::TEXT_MUTED).child("张")),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .w_full()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::TEXT)
                                    .child("桌号顺序（用逗号分隔，如：2,3,4,5,6）："),
                            )
                            .child(Input::new(order).w_full()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .w_full()
                            .p_3()
                            .bg(theme::PANEL_BG)
                            .border_1()
                            .border_color(theme::BORDER_SOFT)
                            .rounded(px(8.))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(theme::TEXT_MUTED)
                                    .child("桌号预览"),
                            )
                            .child(order_preview),
                    )
                    .into_any_element();

                (
                    "重新开始比赛",
                    body,
                    error.clone(),
                    "确认",
                    false,
                    DialogSubmitKind::Start,
                )
            }
            DialogState::EditPlayer {
                player: _,
                name,
                hp,
                error,
            } => {
                let mut hp_buttons: Vec<AnyElement> = Vec::new();
                for value in HP_MIN..=HP_MAX {
                    hp_buttons.push(
                        choice_button(
                            format!("edit-hp-{value}"),
                            value.to_string(),
                            *hp == value,
                            cx.listener(move |this, _: &ClickEvent, _window, cx| {
                                this.set_edit_hp(value, cx)
                            }),
                        )
                        .into_any_element(),
                    );
                }
                let body = div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .w_full()
                    .child(form_row("姓名：", name))
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .gap_2()
                            .w_full()
                            .child(form_label("初始HP：").pt_1())
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(
                                        div()
                                            .flex()
                                            .flex_wrap()
                                            .gap_1()
                                            .children(hp_buttons),
                                    )
                                    .child(hp_preview(*hp)),
                            ),
                    )
                    .child(hint_row(
                        "姓名首字符须为中文或大小写字母，且不可与现有选手重名；修改初始HP会同步重置当前HP。",
                    ))
                    .into_any_element();

                (
                    "编辑选手",
                    body,
                    error.clone(),
                    "保存",
                    false,
                    DialogSubmitKind::EditPlayer,
                )
            }
            DialogState::Confirm {
                title,
                message,
                action: _,
                error,
            } => {
                let body = div()
                    .w_full()
                    .text_sm()
                    .text_color(theme::TEXT)
                    .child(message.clone())
                    .into_any_element();
                (
                    *title,
                    body,
                    error.clone(),
                    "确认",
                    true,
                    DialogSubmitKind::Confirm,
                )
            }
            DialogState::Destiny { player, hp, error } => {
                let mut player_buttons: Vec<AnyElement> = Vec::new();
                for candidate in self
                    .game
                    .players
                    .iter()
                    .filter(|player| !player.is_eliminated())
                {
                    let player_id = candidate.id;
                    player_buttons.push(
                        choice_button(
                            format!("destiny-player-{player_id}"),
                            format!(
                                "{} ({}/{})",
                                candidate.name, candidate.current_lives, candidate.initial_lives
                            ),
                            *player == Some(player_id),
                            cx.listener(move |this, _: &ClickEvent, _window, cx| {
                                this.select_destiny_player(player_id, cx)
                            }),
                        )
                        .into_any_element(),
                    );
                }

                let selected_player = player.and_then(|id| self.game.player(id));
                let info: AnyElement = match selected_player {
                    Some(selected) => div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::TEXT)
                                .child("当前生命值："),
                        )
                        .child(hp_hearts(
                            selected.current_lives,
                            selected.initial_lives,
                            px(14.),
                            theme::HEART_EMPTY_LIGHT,
                        ))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::BOLD)
                                .text_color(hp_color(selected.current_lives))
                                .child(format!(
                                    "{} / {}",
                                    selected.current_lives, selected.initial_lives
                                )),
                        )
                        .into_any_element(),
                    None => div()
                        .text_sm()
                        .text_color(theme::TEXT_MUTED)
                        .child("请选择选手")
                        .into_any_element(),
                };

                let mut hp_buttons: Vec<AnyElement> = Vec::new();
                if let Some(selected) = selected_player {
                    for value in 1..=selected.initial_lives {
                        hp_buttons.push(
                            choice_button(
                                format!("destiny-hp-{value}"),
                                value.to_string(),
                                *hp == value,
                                cx.listener(move |this, _: &ClickEvent, _window, cx| {
                                    this.set_destiny_hp(value, cx)
                                }),
                            )
                            .into_any_element(),
                        );
                    }
                }

                let body = div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .w_full()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::TEXT)
                            .child("选择选手："),
                    )
                    .child(
                        div()
                            .id("destiny-players-scroll")
                            .w_full()
                            .max_h(px(170.))
                            .overflow_y_scrollbar()
                            .p_2()
                            .bg(theme::PANEL_BG)
                            .border_1()
                            .border_color(theme::BORDER_SOFT)
                            .rounded(px(8.))
                            .child(div().flex().flex_wrap().gap_1().children(player_buttons)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .h(px(32.))
                            .px_3()
                            .rounded(px(8.))
                            .bg(theme::PANEL_BG)
                            .child(info),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::TEXT)
                            .child("选择新的生命值："),
                    )
                    .child(div().flex().flex_wrap().gap_1().children(hp_buttons))
                    .into_any_element();

                (
                    "逆天改命 - 修改选手生命值",
                    body,
                    error.clone(),
                    "确认改命",
                    false,
                    DialogSubmitKind::Destiny,
                )
            }
            DialogState::Quit { player, error } => {
                let candidates = self.quit_candidates();
                let mut buttons: Vec<AnyElement> = Vec::new();
                for (player_id, name, position) in candidates {
                    buttons.push(
                        choice_button(
                            format!("quit-player-{player_id}"),
                            format!("{name}（{position}）"),
                            *player == Some(player_id),
                            cx.listener(move |this, _: &ClickEvent, _window, cx| {
                                this.select_quit_player(player_id, cx)
                            }),
                        )
                        .into_any_element(),
                    );
                }
                let body = div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .w_full()
                    .child(hint_row("弃赛后HP将直接扣为0，移至淘汰区，不可撤销。"))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::TEXT)
                            .child("选择弃赛选手："),
                    )
                    .child(
                        div()
                            .id("quit-players-scroll")
                            .w_full()
                            .max_h(px(240.))
                            .overflow_y_scrollbar()
                            .p_2()
                            .bg(theme::PANEL_BG)
                            .border_1()
                            .border_color(theme::BORDER_SOFT)
                            .rounded(px(8.))
                            .child(div().flex().flex_wrap().gap_1().children(buttons)),
                    )
                    .into_any_element();
                (
                    "选手弃赛",
                    body,
                    error.clone(),
                    "确认弃赛",
                    true,
                    DialogSubmitKind::Quit,
                )
            }
            DialogState::Join { name, hp, error } => {
                let mut hp_buttons: Vec<AnyElement> = Vec::new();
                for value in HP_MIN..=HP_MAX {
                    hp_buttons.push(
                        choice_button(
                            format!("join-hp-{value}"),
                            value.to_string(),
                            *hp == value,
                            cx.listener(move |this, _: &ClickEvent, _window, cx| {
                                this.set_join_hp(value, cx)
                            }),
                        )
                        .into_any_element(),
                    );
                }
                let body = div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .w_full()
                    .child(hint_row("新增挑战者将加入场外候补区尾部。"))
                    .child(form_row("选手姓名：", name))
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .gap_2()
                            .w_full()
                            .child(form_label("生命值：").pt_1())
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(div().flex().flex_wrap().gap_1().children(hp_buttons))
                                    .child(hp_preview(*hp)),
                            ),
                    )
                    .into_any_element();
                (
                    "挑战者加入",
                    body,
                    error.clone(),
                    "确认加入",
                    false,
                    DialogSubmitKind::Join,
                )
            }
        };

        let content = div().flex().flex_col().gap_2().w_full().child(body).when(
            !error.is_empty(),
            |content| {
                content.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .w_full()
                        .px_3()
                        .py_2()
                        .rounded(px(8.))
                        .bg(theme::CLOSING_BG)
                        .border_1()
                        .border_color(theme::CLOSING_BORDER)
                        .child(icon(IconName::CircleAlert, px(16.), theme::RED))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_sm()
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme::RED_DARK)
                                .child(error),
                        ),
                )
            },
        );

        let confirm_button = {
            let button = Button::new("dialog-confirm")
                .icon(IconName::Check)
                .label(confirm_label);
            let button = if danger {
                button.danger()
            } else {
                button.success()
            };
            button.on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                this.submit_dialog(kind, window, cx)
            }))
        };

        let dialog_card = div()
            .w(px(560.))
            .flex()
            .flex_col()
            .bg(theme::CARD)
            .border_1()
            .border_color(theme::BORDER_SOFT)
            .rounded(px(theme::RADIUS_LG))
            .shadow_lg()
            .overflow_hidden()
            .child(
                div()
                    .w_full()
                    .h(px(50.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(linear_gradient(
                        90.,
                        linear_color_stop(theme::HEADER_START, 0.),
                        linear_color_stop(theme::HEADER_END, 1.),
                    ))
                    .border_b_1()
                    .border_color(theme::HEADER_ACCENT)
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme::WHITE)
                            .child(title),
                    ),
            )
            .child(div().w_full().p_5().child(content))
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap_2()
                    .px_5()
                    .py_3()
                    .bg(theme::CARD_ALT)
                    .border_t_1()
                    .border_color(theme::BORDER_SOFT)
                    .child(
                        Button::new("dialog-cancel")
                            .icon(IconName::X)
                            .label("取消")
                            .secondary()
                            .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                                this.close_dialog(cx)
                            })),
                    )
                    .child(confirm_button),
            );

        Some(
            div()
                .id("dialog-overlay")
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(theme::OVERLAY)
                .occlude()
                .child(dialog_card)
                .into_any_element(),
        )
    }
}
