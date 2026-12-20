use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClickEvent, Context, div, px, rgb};

use crate::app::CrazySaturdayApp;
use crate::game::player::StatsSortField;
use crate::theme;
use crate::ui::{header_bar, section_header};

impl CrazySaturdayApp {
    pub fn render_finished(&self, cx: &mut Context<Self>) -> AnyElement {
        let header = header_bar("疯狂星期六抢1大赛 - 比赛结束");
        let champion_id = self.game.winner;
        let champion = champion_id.and_then(|id| self.game.player(id));

        let champion_card = match champion {
            Some(player) => div()
                .w_full()
                .flex()
                .flex_col()
                .flex_none()
                .border_2()
                .border_color(theme::ORANGE)
                .rounded(px(8.))
                .overflow_hidden()
                .child(
                    div()
                        .h(px(40.))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(rgb(0xe67e22))
                        .child(
                            div()
                                .text_lg()
                                .font_weight(gpui_kit::FontWeight::BOLD)
                                .text_color(rgb(0xffffff))
                                .child("冠军"),
                        ),
                )
                .child(
                    div()
                        .bg(theme::GOLD)
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_1()
                        .py_4()
                        .child(
                            div()
                                .text_3xl()
                                .font_weight(gpui_kit::FontWeight::BOLD)
                                .text_color(rgb(0xc0392b))
                                .child(player.name.clone()),
                        )
                        .child(div().text_sm().text_color(theme::TEXT).child(format!(
                            "胜 {} 场 | 最长连胜 {} 场",
                            player.wins, player.max_streak
                        ))),
                )
                .into_any_element(),
            None => div()
                .w_full()
                .flex_none()
                .p_4()
                .flex()
                .justify_center()
                .bg(theme::CARD)
                .border_1()
                .border_color(theme::BORDER)
                .rounded(px(8.))
                .child(div().text_lg().child("比赛结束，无冠军"))
                .into_any_element(),
        };

        let table_header = div()
            .flex()
            .items_center()
            .w_full()
            .h(px(34.))
            .bg(rgb(0xdfe6e9))
            .border_b_1()
            .border_color(theme::BORDER)
            .text_sm()
            .font_weight(gpui_kit::FontWeight::BOLD)
            .text_color(theme::TEXT)
            .child(
                div()
                    .w(px(90.))
                    .flex_none()
                    .flex()
                    .justify_center()
                    .child("排名"),
            )
            .child(
                div()
                    .w(px(240.))
                    .flex_none()
                    .flex()
                    .justify_center()
                    .child("姓名"),
            )
            .child(
                div()
                    .w(px(110.))
                    .flex_none()
                    .flex()
                    .justify_center()
                    .child("胜场"),
            )
            .child(
                div()
                    .w(px(110.))
                    .flex_none()
                    .flex()
                    .justify_center()
                    .child("负场"),
            )
            .child(div().flex_1().flex().justify_center().child("最长连胜"));

        let sorted_ids = self.game.sorted_player_ids(StatsSortField::MaxStreak, true);
        let mut rows: Vec<AnyElement> = Vec::new();
        for (index, pid) in sorted_ids.into_iter().enumerate() {
            let Some(player) = self.game.player(pid) else {
                continue;
            };
            let is_champion = champion_id == Some(pid);
            let row = div()
                .flex()
                .items_center()
                .w_full()
                .h(px(36.))
                .border_b_1()
                .border_color(rgb(0xeeeeee))
                .when(is_champion, |d| d.bg(theme::GOLD_BG))
                .when(!is_champion && index % 2 == 1, |d| d.bg(theme::ROW_ALT))
                .text_sm()
                .when(is_champion, |d| {
                    d.text_color(rgb(0xe67e22))
                        .font_weight(gpui_kit::FontWeight::BOLD)
                })
                .child(
                    div()
                        .w(px(90.))
                        .flex_none()
                        .flex()
                        .justify_center()
                        .child((index + 1).to_string()),
                )
                .child(
                    div()
                        .w(px(240.))
                        .flex_none()
                        .flex()
                        .justify_center()
                        .child(player.name.clone()),
                )
                .child(
                    div()
                        .w(px(110.))
                        .flex_none()
                        .flex()
                        .justify_center()
                        .child(player.wins.to_string()),
                )
                .child(
                    div()
                        .w(px(110.))
                        .flex_none()
                        .flex()
                        .justify_center()
                        .child(player.losses.to_string()),
                )
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .justify_center()
                        .child(player.max_streak.to_string()),
                );
            rows.push(row.into_any_element());
        }

        let stats_card = div()
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_col()
            .bg(theme::CARD)
            .border_1()
            .border_color(theme::BORDER)
            .rounded(px(6.))
            .overflow_hidden()
            .child(section_header("选手统计排行", theme::PURPLE))
            .child(table_header)
            .child(
                div()
                    .id("finished-stats-scroll")
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .overflow_y_scrollbar()
                    .children(rows),
            );

        let actions = div()
            .flex_none()
            .w_full()
            .flex()
            .items_center()
            .justify_center()
            .gap_3()
            .child(
                Button::new("finished-restart")
                    .label("重新开始比赛")
                    .success()
                    .large()
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.open_start_dialog(window, cx)
                    })),
            );

        div()
            .size_full()
            .flex()
            .flex_col()
            .child(header)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .px_5()
                    .py_4()
                    .child(champion_card)
                    .child(stats_card)
                    .child(actions),
            )
            .into_any_element()
    }
}
