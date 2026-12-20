use gpui_kit::assets::IconName;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, ClickEvent, Context, Div, FontWeight, Pixels, SharedString, div, linear_color_stop,
    linear_gradient, px,
};

use crate::app::{CrazySaturdayApp, FinishedLeaderboard};
use crate::theme;
use crate::ui::{
    card, choice_button, header_bar, icon, rank_badge, section_header, segmented_control,
};

fn ranking_table_header(columns: &[(&'static str, Option<Pixels>)]) -> Div {
    div()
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
        .children(columns.iter().map(|(label, width)| {
            let cell = div().flex().justify_center().child(*label);
            match width {
                Some(width) => cell.w(*width).flex_none(),
                None => cell.flex_1(),
            }
        }))
}

fn ranking_rank_cell(index: usize) -> Div {
    div()
        .w(px(90.))
        .flex_none()
        .flex()
        .justify_center()
        .child(rank_badge(index, px(24.)))
}

fn ranking_name_cell(name: impl Into<SharedString>, is_champion: bool) -> Div {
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
        .child(div().min_w_0().truncate().child(name.into()))
}

fn ranking_number_cell(value: impl Into<SharedString>, width: Option<Pixels>) -> Div {
    let cell = div()
        .flex()
        .justify_center()
        .font_family(theme::MONO_FONT_FAMILY)
        .child(value.into());
    match width {
        Some(width) => cell.w(width).flex_none(),
        None => cell.flex_1(),
    }
}

fn ranking_row(index: usize, is_champion: bool, cells: Vec<AnyElement>) -> AnyElement {
    div()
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
        .children(cells)
        .into_any_element()
}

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

        let leaderboard_tabs = div()
            .flex_none()
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .p_2()
            .bg(theme::PANEL_BG)
            .border_b_1()
            .border_color(theme::BORDER_SOFT)
            .child(
                segmented_control()
                    .flex_none()
                    .child(choice_button(
                        "finished-ranking-stats",
                        "统计排行",
                        self.finished_leaderboard == FinishedLeaderboard::Stats,
                        cx.listener(|this, _: &ClickEvent, _window, cx| {
                            this.set_finished_leaderboard(FinishedLeaderboard::Stats, cx)
                        }),
                    ))
                    .child(choice_button(
                        "finished-ranking-elimination",
                        "淘汰顺序排行",
                        self.finished_leaderboard == FinishedLeaderboard::EliminationOrder,
                        cx.listener(|this, _: &ClickEvent, _window, cx| {
                            this.set_finished_leaderboard(FinishedLeaderboard::EliminationOrder, cx)
                        }),
                    )),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .justify_end()
                    .text_xs()
                    .text_color(theme::TEXT_MUTED)
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .child(match self.finished_leaderboard {
                                FinishedLeaderboard::Stats => "按胜场数降序、负场数升序排名",
                                FinishedLeaderboard::EliminationOrder => {
                                    "冠军居首，其余按淘汰时间由晚到早排列"
                                }
                            }),
                    ),
            );

        let (table_header, rows) = match self.finished_leaderboard {
            FinishedLeaderboard::Stats => {
                let table_header = ranking_table_header(&[
                    ("排名", Some(px(90.))),
                    ("姓名", Some(px(240.))),
                    ("胜场", Some(px(110.))),
                    ("负场", Some(px(110.))),
                    ("最长连胜", None),
                ]);

                let sorted_ids = self.game.finished_stats_ranked_ids();
                let mut rows: Vec<AnyElement> = Vec::new();
                for (index, player_id) in sorted_ids.into_iter().enumerate() {
                    let Some(player) = self.game.player(player_id) else {
                        continue;
                    };
                    let is_champion = champion_id == Some(player_id);
                    let cells = vec![
                        ranking_rank_cell(index).into_any_element(),
                        ranking_name_cell(player.name.clone(), is_champion).into_any_element(),
                        ranking_number_cell(player.wins.to_string(), Some(px(110.)))
                            .into_any_element(),
                        ranking_number_cell(player.losses.to_string(), Some(px(110.)))
                            .into_any_element(),
                        ranking_number_cell(player.max_streak.to_string(), None).into_any_element(),
                    ];
                    rows.push(ranking_row(index, is_champion, cells));
                }
                (table_header, rows)
            }
            FinishedLeaderboard::EliminationOrder => {
                let table_header = ranking_table_header(&[
                    ("排名", Some(px(90.))),
                    ("姓名", Some(px(240.))),
                    ("淘汰顺序", None),
                ]);

                let ranked_ids = self.game.elimination_ranked_ids();
                let mut rows: Vec<AnyElement> = Vec::new();
                for (index, player_id) in ranked_ids.into_iter().enumerate() {
                    let Some(player) = self.game.player(player_id) else {
                        continue;
                    };
                    let is_champion = champion_id == Some(player_id);
                    let (status_icon, status_icon_color, elimination_status) = if is_champion {
                        (IconName::Trophy, theme::ORANGE_DARK, "冠军".to_string())
                    } else if let Some(position) =
                        self.game.eliminated.iter().position(|id| *id == player_id)
                    {
                        (
                            IconName::Skull,
                            theme::TEXT_MUTED,
                            format!("第 {} 位淘汰", position + 1),
                        )
                    } else {
                        (IconName::Info, theme::TEXT_MUTED, "未被淘汰".to_string())
                    };
                    let status_cell = div()
                        .flex_1()
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap_1()
                        .child(icon(status_icon, px(14.), status_icon_color))
                        .child(elimination_status);
                    let cells = vec![
                        ranking_rank_cell(index).into_any_element(),
                        ranking_name_cell(player.name.clone(), is_champion).into_any_element(),
                        status_cell.into_any_element(),
                    ];
                    rows.push(ranking_row(index, is_champion, cells));
                }
                (table_header, rows)
            }
        };

        let stats_scroll_id = match self.finished_leaderboard {
            FinishedLeaderboard::Stats => "finished-stats-scroll",
            FinishedLeaderboard::EliminationOrder => "finished-elimination-scroll",
        };

        let stats_card = card()
            .flex_1()
            .min_h_0()
            .w_full()
            .child(section_header(
                self.finished_leaderboard.title(),
                theme::PURPLE,
            ))
            .child(leaderboard_tabs)
            .child(table_header)
            .child(
                div()
                    .id(stats_scroll_id)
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
                Button::new("finished-back")
                    .icon(IconName::House)
                    .label("回到主界面")
                    .warning()
                    .large()
                    .shadow_xs()
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _window, cx| this.back_to_setup(cx)),
                    ),
            )
            .child(
                Button::new("finished-export-match")
                    .icon(IconName::FileDown)
                    .label("导出本局对局详情")
                    .success()
                    .large()
                    .shadow_xs()
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.export_match_records(window, cx)
                    })),
            )
            .child(
                Button::new("finished-export-stats")
                    .icon(IconName::FileDown)
                    .label("导出本局核心统计")
                    .success()
                    .large()
                    .shadow_xs()
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.export_finished_streak_stats(window, cx)
                    })),
            )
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
