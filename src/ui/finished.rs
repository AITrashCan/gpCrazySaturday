use gpui_kit::assets::IconName;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, ClickEvent, Context, FontWeight, div, linear_color_stop, linear_gradient, px,
};

use crate::app::CrazySaturdayApp;
use crate::game::player::StatsSortField;
use crate::theme;
use crate::ui::{card, header_bar, icon, rank_badge, section_header};

impl CrazySaturdayApp {
    pub fn render_finished(&self, cx: &mut Context<Self>) -> AnyElement {
        let header = header_bar("疯狂星期六抢1大赛 - 比赛结束");
        let champion_id = self.game.winner;
        let champion = champion_id.and_then(|id| self.game.player(id));

        let champion_card = match champion {
            Some(player) => div()
                .relative()
                .w_full()
                .flex()
                .flex_col()
                .flex_none()
                .items_center()
                .gap_2()
                .py_5()
                .px_4()
                .rounded(px(16.))
                .border_1()
                .border_color(theme::GOLD_DARK)
                .bg(linear_gradient(
                    135.,
                    linear_color_stop(theme::GOLD_LIGHT, 0.),
                    linear_color_stop(theme::GOLD, 1.),
                ))
                .shadow_lg()
                .overflow_hidden()
                .child(div().absolute().top(px(10.)).right(px(14.)).child(icon(
                    IconName::Sparkles,
                    px(28.),
                    theme::GOLD_DARK,
                )))
                .child(div().absolute().bottom(px(10.)).left(px(14.)).child(icon(
                    IconName::Sparkles,
                    px(20.),
                    theme::GOLD_DARK,
                )))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .size(px(34.))
                                .rounded_full()
                                .bg(theme::SURFACE)
                                .flex()
                                .items_center()
                                .justify_center()
                                .shadow_sm()
                                .child(icon(IconName::Trophy, px(20.), theme::ORANGE_DARK)),
                        )
                        .child(
                            div()
                                .text_lg()
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme::HEADER)
                                .child("冠军"),
                        ),
                )
                .child(
                    div()
                        .max_w_full()
                        .min_w_0()
                        .truncate()
                        .text_3xl()
                        .font_weight(FontWeight::BLACK)
                        .text_color(theme::RED_DARK)
                        .child(player.name.clone()),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1()
                                .h(px(28.))
                                .px_3()
                                .rounded_full()
                                .bg(theme::CHAMPION_PILL_BG)
                                .text_sm()
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme::HEADER)
                                .child(icon(IconName::Star, px(14.), theme::ORANGE_DARK))
                                .child(format!("胜 {} 场", player.wins)),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1()
                                .h(px(28.))
                                .px_3()
                                .rounded_full()
                                .bg(theme::CHAMPION_PILL_BG)
                                .text_sm()
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme::HEADER)
                                .child(icon(IconName::Flame, px(14.), theme::RED))
                                .child(format!("最长连胜 {} 场", player.max_streak)),
                        ),
                )
                .into_any_element(),
            None => card()
                .w_full()
                .flex_none()
                .p_5()
                .items_center()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(icon(IconName::Info, px(20.), theme::TEXT_MUTED))
                        .child(
                            div()
                                .text_lg()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::TEXT)
                                .child("比赛结束，无冠军"),
                        ),
                )
                .into_any_element(),
        };

        let table_header = div()
            .flex()
            .items_center()
            .w_full()
            .h(px(38.))
            .flex_none()
            .bg(theme::LIST_HEADER_BG)
            .border_b_1()
            .border_color(theme::BORDER_SOFT)
            .text_xs()
            .font_weight(FontWeight::BOLD)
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
        for (index, player_id) in sorted_ids.into_iter().enumerate() {
            let Some(player) = self.game.player(player_id) else {
                continue;
            };
            let is_champion = champion_id == Some(player_id);
            let row = div()
                .flex()
                .items_center()
                .w_full()
                .h(px(40.))
                .flex_none()
                .border_b_1()
                .border_color(theme::ROW_DIVIDER)
                .when(is_champion, |d| d.bg(theme::GOLD_BG))
                .when(!is_champion && index % 2 == 1, |d| d.bg(theme::ROW_ALT))
                .when(!is_champion, |d| d.hover(|s| s.bg(theme::ROW_HOVER)))
                .text_sm()
                .when(is_champion, |d| {
                    d.text_color(theme::ORANGE_DARK)
                        .font_weight(FontWeight::BOLD)
                })
                .child(
                    div()
                        .w(px(90.))
                        .flex_none()
                        .flex()
                        .justify_center()
                        .child(rank_badge(index, px(24.))),
                )
                .child(
                    div()
                        .w(px(240.))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap_1()
                        .when(is_champion, |d| {
                            d.child(icon(IconName::Crown, px(15.), theme::ORANGE_DARK))
                        })
                        .child(div().min_w_0().truncate().child(player.name.clone())),
                )
                .child(
                    div()
                        .w(px(110.))
                        .flex_none()
                        .flex()
                        .justify_center()
                        .font_family(theme::MONO_FONT_FAMILY)
                        .child(player.wins.to_string()),
                )
                .child(
                    div()
                        .w(px(110.))
                        .flex_none()
                        .flex()
                        .justify_center()
                        .font_family(theme::MONO_FONT_FAMILY)
                        .child(player.losses.to_string()),
                )
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .justify_center()
                        .font_family(theme::MONO_FONT_FAMILY)
                        .child(player.max_streak.to_string()),
                );
            rows.push(row.into_any_element());
        }

        let stats_card = card()
            .flex_1()
            .min_h_0()
            .w_full()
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
                    .icon(IconName::RotateCcw)
                    .label("重新开始比赛")
                    .primary()
                    .large()
                    .shadow_md()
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
