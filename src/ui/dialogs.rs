use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::Input;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClickEvent, Context, div, px, rgb};

use crate::app::{
    CrazySaturdayApp, DialogState, DialogSubmitKind, HP_MAX, HP_MIN, parse_table_ids,
};
use crate::theme;
use crate::ui::{choice_button, form_row};

impl CrazySaturdayApp {
    pub fn render_dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let dialog = self.dialog.as_ref()?;

        let (title, body, error, confirm_label, danger, kind): (
            String,
            AnyElement,
            String,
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
                    .label("-")
                    .small()
                    .outline()
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.adjust_start_count(-1, window, cx)
                    }));
                let plus = Button::new("start-count-plus")
                    .label("+")
                    .small()
                    .outline()
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.adjust_start_count(1, window, cx)
                    }));

                let order_text = order.read(cx).value();
                let preview = match parse_table_ids(order_text.trim()) {
                    Ok(ids) => (
                        ids.iter()
                            .map(|id| id.to_string())
                            .collect::<Vec<_>>()
                            .join("→"),
                        theme::BLUE,
                    ),
                    Err(err) => (err.to_string(), theme::RED),
                };

                let body = div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .w_full()
                    .child(form_row("比赛名称：", name))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .w_full()
                            .child(div().w(px(96.)).flex_none().text_sm().child("球桌数量："))
                            .child(minus)
                            .child(
                                div()
                                    .w(px(40.))
                                    .flex()
                                    .justify_center()
                                    .text_lg()
                                    .font_weight(gpui_kit::FontWeight::BOLD)
                                    .child(count.to_string()),
                            )
                            .child(plus)
                            .child(div().text_sm().child("张")),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .w_full()
                            .mt_1()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(gpui_kit::FontWeight::BOLD)
                                    .child("桌号顺序（用逗号分隔，如：2,3,4,5,6）："),
                            )
                            .child(Input::new(order).w_full()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .w_full()
                            .p_2()
                            .bg(rgb(0xf5f7f8))
                            .border_1()
                            .border_color(theme::BORDER)
                            .rounded(px(4.))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(gpui_kit::FontWeight::BOLD)
                                    .text_color(theme::TEXT_MUTED)
                                    .child("桌号预览"),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(gpui_kit::FontWeight::BOLD)
                                    .text_color(preview.1)
                                    .child(preview.0),
                            ),
                    )
                    .into_any_element();

                (
                    "重新开始比赛".to_string(),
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
                    .gap_2()
                    .w_full()
                    .child(form_row("姓名：", name))
                    .child(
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
                                    .child("初始HP："),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_wrap()
                                    .gap_1()
                                    .children(hp_buttons),
                            ),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme::TEXT_MUTED)
                            .child("姓名首字符须为中文或大小写字母，且不可与现有选手重名；修改初始HP会同步重置当前HP。"),
                    )
                    .into_any_element();

                (
                    "编辑选手".to_string(),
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
                    title.to_string(),
                    body,
                    error.clone(),
                    "确认",
                    true,
                    DialogSubmitKind::Confirm,
                )
            }
            DialogState::Destiny { player, hp, error } => {
                let mut player_buttons: Vec<AnyElement> = Vec::new();
                for p in self.game.players.iter().filter(|p| !p.is_eliminated()) {
                    let pid = p.id;
                    player_buttons.push(
                        choice_button(
                            format!("destiny-player-{pid}"),
                            format!("{} ({}/{})", p.name, p.current_lives, p.initial_lives),
                            *player == Some(pid),
                            cx.listener(move |this, _: &ClickEvent, _window, cx| {
                                this.select_destiny_player(pid, cx)
                            }),
                        )
                        .into_any_element(),
                    );
                }

                let selected_player = player.and_then(|id| self.game.player(id));
                let info = match selected_player {
                    Some(p) => format!("当前生命值：{} / {}", p.current_lives, p.initial_lives),
                    None => "请选择选手".to_string(),
                };

                let mut hp_buttons: Vec<AnyElement> = Vec::new();
                if let Some(p) = selected_player {
                    for value in 1..=p.initial_lives {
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
                            .font_weight(gpui_kit::FontWeight::BOLD)
                            .child("选择选手："),
                    )
                    .child(
                        div()
                            .id("destiny-players-scroll")
                            .w_full()
                            .max_h(px(170.))
                            .overflow_y_scrollbar()
                            .p_2()
                            .bg(rgb(0xf5f7f8))
                            .border_1()
                            .border_color(theme::BORDER)
                            .rounded(px(4.))
                            .child(div().flex().flex_wrap().gap_1().children(player_buttons)),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui_kit::FontWeight::BOLD)
                            .text_color(theme::BLUE)
                            .child(info),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui_kit::FontWeight::BOLD)
                            .child("选择新的生命值："),
                    )
                    .child(div().flex().flex_wrap().gap_1().children(hp_buttons))
                    .into_any_element();

                (
                    "逆天改命 - 修改选手生命值".to_string(),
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
                for (pid, name, position) in candidates {
                    buttons.push(
                        choice_button(
                            format!("quit-player-{pid}"),
                            format!("{name}（{position}）"),
                            *player == Some(pid),
                            cx.listener(move |this, _: &ClickEvent, _window, cx| {
                                this.select_quit_player(pid, cx)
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
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme::TEXT_MUTED)
                            .child("弃赛后HP将直接扣为0，移至淘汰区，不可撤销。"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui_kit::FontWeight::BOLD)
                            .child("选择弃赛选手："),
                    )
                    .child(
                        div()
                            .id("quit-players-scroll")
                            .w_full()
                            .max_h(px(240.))
                            .overflow_y_scrollbar()
                            .p_2()
                            .bg(rgb(0xf5f7f8))
                            .border_1()
                            .border_color(theme::BORDER)
                            .rounded(px(4.))
                            .child(div().flex().flex_wrap().gap_1().children(buttons)),
                    )
                    .into_any_element();
                (
                    "选手弃赛".to_string(),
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
                    .gap_2()
                    .w_full()
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme::TEXT_MUTED)
                            .child("新增挑战者将加入场外候补区尾部。"),
                    )
                    .child(form_row("选手姓名：", name))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .w_full()
                            .child(div().w(px(96.)).flex_none().text_sm().child("生命值："))
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_wrap()
                                    .gap_1()
                                    .children(hp_buttons),
                            ),
                    )
                    .into_any_element();
                (
                    "挑战者加入".to_string(),
                    body,
                    error.clone(),
                    "确认加入",
                    false,
                    DialogSubmitKind::Join,
                )
            }
        };

        let mut content = div().flex().flex_col().gap_2().w_full().child(body);
        if !error.is_empty() {
            content = content.child(
                div()
                    .w_full()
                    .text_sm()
                    .font_weight(gpui_kit::FontWeight::BOLD)
                    .text_color(theme::RED)
                    .child(error),
            );
        }

        let confirm_button = {
            let button = Button::new("dialog-confirm").label(confirm_label);
            let button = if danger {
                button.danger()
            } else {
                button.success()
            };
            button.on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                this.submit_dialog(kind, window, cx)
            }))
        };

        let card = div()
            .w(px(560.))
            .flex()
            .flex_col()
            .bg(theme::CARD)
            .border_1()
            .border_color(theme::BORDER)
            .rounded(px(8.))
            .overflow_hidden()
            .child(
                div()
                    .w_full()
                    .h(px(46.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(theme::HEADER)
                    .child(
                        div()
                            .text_lg()
                            .font_weight(gpui_kit::FontWeight::BOLD)
                            .text_color(rgb(0xffffff))
                            .child(title),
                    ),
            )
            .child(div().w_full().p_4().child(content))
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap_2()
                    .px_4()
                    .py_3()
                    .bg(rgb(0xf8f9fa))
                    .border_t_1()
                    .border_color(theme::BORDER)
                    .child(
                        Button::new("dialog-cancel")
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
                .child(card)
                .into_any_element(),
        )
    }
}
