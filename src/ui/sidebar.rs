use gpui_kit::assets::IconName;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClickEvent, Context, FontWeight, div, px};

use crate::app::{CrazySaturdayApp, SidebarTab};
use crate::game::player::StatsSortField;
use crate::theme;
use crate::ui::{
    card, choice_button, empty_row, hp_color, hp_value, icon, pill_badge, rank_badge,
    section_header,
};

impl CrazySaturdayApp {
    pub fn render_sidebar(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut tab_buttons: Vec<AnyElement> = Vec::new();
        for tab in SidebarTab::ALL {
            tab_buttons.push(
                choice_button(
                    format!("sidebar-tab-{}", tab.index()),
                    tab.label(),
                    self.active_tab == tab,
                    cx.listener(move |this, _: &ClickEvent, _window, cx| {
                        this.active_tab = tab;
                        cx.notify();
                    }),
                )
                .into_any_element(),
            );
        }

        let content = match self.active_tab {
            SidebarTab::OutsideWaiting => self.render_outside_tab(),
            SidebarTab::Eliminated => self.render_eliminated_tab(),
            SidebarTab::MatchRecords => self.render_records_tab(),
            SidebarTab::Stats => self.render_stats_tab(cx),
        };

        card()
            .w(px(450.))
            .flex_none()
            .min_h_0()
            .child(section_header("选手状态", theme::GREEN))
            .child(
                div()
                    .flex_none()
                    .p_2()
                    .bg(theme::PANEL_BG)
                    .border_b_1()
                    .border_color(theme::BORDER_SOFT)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .p(px(3.))
                            .rounded(px(8.))
                            .bg(theme::SURFACE)
                            .border_1()
                            .border_color(theme::BORDER_SOFT)
                            .children(tab_buttons),
                    ),
            )
            .child(
                div()
                    .id(format!("sidebar-scroll-{}", self.active_tab.index()))
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .overflow_y_scrollbar()
                    .child(content),
            )
            .into_any_element()
    }

    fn render_outside_tab(&self) -> AnyElement {
        let header = div()
            .flex()
            .items_center()
            .w_full()
            .h(px(34.))
            .px_3()
            .bg(theme::LIST_HEADER_BG)
            .border_b_1()
            .border_color(theme::BORDER_SOFT)
            .text_xs()
            .font_weight(FontWeight::BOLD)
            .text_color(theme::TEXT)
            .child(div().flex_1().child("姓名"))
            .child(
                div()
                    .w(px(170.))
                    .flex_none()
                    .flex()
                    .justify_center()
                    .child("生命值"),
            );

        let mut rows: Vec<AnyElement> = Vec::new();
        if self.game.outside_waiting.is_empty() {
            rows.push(empty_row("暂无选手").into_any_element());
        } else {
            for (index, &player_id) in self.game.outside_waiting.iter().enumerate() {
                let Some(player) = self.game.player(player_id) else {
                    continue;
                };
                let row =
                    div()
                        .flex()
                        .items_center()
                        .w_full()
                        .h(px(36.))
                        .px_3()
                        .border_b_1()
                        .border_color(theme::ROW_DIVIDER)
                        .when(index % 2 == 1, |d| d.bg(theme::ROW_ALT))
                        .hover(|d| d.bg(theme::ROW_HOVER))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(hp_color(player.current_lives))
                                .child(player.name.clone()),
                        )
                        .child(div().w(px(170.)).flex_none().flex().justify_center().child(
                            hp_value(
                                player.current_lives,
                                player.initial_lives,
                                px(10.),
                                theme::HEART_EMPTY_LIGHT,
                                theme::TEXT,
                                theme::RED,
                            ),
                        ));
                rows.push(row.into_any_element());
            }
        }

        div()
            .w_full()
            .flex()
            .flex_col()
            .child(header)
            .children(rows)
            .into_any_element()
    }

    fn render_eliminated_tab(&self) -> AnyElement {
        let header = div()
            .w_full()
            .h(px(34.))
            .flex()
            .items_center()
            .px_3()
            .bg(theme::LIST_HEADER_BG)
            .border_b_1()
            .border_color(theme::BORDER_SOFT)
            .text_xs()
            .font_weight(FontWeight::BOLD)
            .text_color(theme::TEXT)
            .child("姓名");

        let mut rows: Vec<AnyElement> = Vec::new();
        if self.game.eliminated.is_empty() {
            rows.push(empty_row("暂无选手").into_any_element());
        } else {
            for (index, &player_id) in self.game.eliminated.iter().enumerate() {
                let Some(player) = self.game.player(player_id) else {
                    continue;
                };
                let row = div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .w_full()
                    .h(px(36.))
                    .px_3()
                    .border_b_1()
                    .border_color(theme::ROW_DIVIDER)
                    .when(index % 2 == 1, |d| d.bg(theme::ROW_ALT))
                    .hover(|d| d.bg(theme::ROW_HOVER))
                    .child(icon(IconName::Skull, px(14.), theme::TEXT_MUTED))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_sm()
                            .text_color(theme::TEXT_MUTED)
                            .child(player.name.clone()),
                    );
                rows.push(row.into_any_element());
            }
        }

        div()
            .w_full()
            .flex()
            .flex_col()
            .child(header)
            .children(rows)
            .into_any_element()
    }

    fn render_records_tab(&self) -> AnyElement {
        let header = div()
            .flex()
            .items_center()
            .w_full()
            .h(px(34.))
            .px_3()
            .gap_2()
            .bg(theme::LIST_HEADER_BG)
            .border_b_1()
            .border_color(theme::BORDER_SOFT)
            .text_xs()
            .font_weight(FontWeight::BOLD)
            .text_color(theme::TEXT)
            .child(div().w(px(52.)).flex_none().child("桌号"))
            .child(div().w(px(72.)).flex_none().child("时间"))
            .child(div().flex_1().child("胜者"))
            .child(div().flex_1().child("负者"));

        let mut rows: Vec<AnyElement> = Vec::new();
        if self.game.match_records.is_empty() {
            rows.push(empty_row("暂无对局记录").into_any_element());
        } else {
            let mut index = 0;
            let mut row_index = 0;
            while index < self.game.match_records.len() {
                let winner = &self.game.match_records[index];
                let loser_name = self
                    .game
                    .match_records
                    .get(index + 1)
                    .map(|record| record.player_name.clone())
                    .unwrap_or_default();
                let row =
                    div()
                        .flex()
                        .items_center()
                        .w_full()
                        .h(px(36.))
                        .px_3()
                        .gap_2()
                        .border_b_1()
                        .border_color(theme::ROW_DIVIDER)
                        .when(row_index % 2 == 1, |d| d.bg(theme::ROW_ALT))
                        .hover(|d| d.bg(theme::ROW_HOVER))
                        .child(div().w(px(52.)).flex_none().flex().items_center().child(
                            pill_badge(
                                winner.table_id.to_string(),
                                theme::LIST_HEADER_BG,
                                theme::HEADER,
                            ),
                        ))
                        .child(
                            div()
                                .w(px(72.))
                                .flex_none()
                                .font_family(theme::MONO_FONT_FAMILY)
                                .text_xs()
                                .text_color(theme::TEXT_MUTED)
                                .child(winner.start_time.format("%H:%M:%S").to_string()),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::GREEN)
                                .child(winner.player_name.clone()),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_xs()
                                .text_color(theme::RED)
                                .child(loser_name),
                        );
                rows.push(row.into_any_element());
                index += 2;
                row_index += 1;
            }
        }

        div()
            .w_full()
            .flex()
            .flex_col()
            .child(header)
            .children(rows)
            .into_any_element()
    }

    fn render_stats_tab(&self, cx: &mut Context<Self>) -> AnyElement {
        let columns: [(StatsSortField, f32); 5] = [
            (StatsSortField::MaxStreak, 64.),
            (StatsSortField::Streak, 64.),
            (StatsSortField::Wins, 48.),
            (StatsSortField::Losses, 48.),
            (StatsSortField::WinRate, 48.),
        ];

        let mut header_cells: Vec<AnyElement> = Vec::new();
        header_cells.push(
            div()
                .w(px(36.))
                .flex_none()
                .flex()
                .justify_center()
                .child("排名")
                .into_any_element(),
        );
        header_cells.push(
            div()
                .w(px(88.))
                .flex_none()
                .child("姓名")
                .into_any_element(),
        );
        for (field, width) in columns {
            let label = field.label();
            let active = self.stats_sort == field;
            let arrow = if active {
                if self.stats_reverse { " ▼" } else { " ▲" }
            } else {
                ""
            };
            let cell = div()
                .id(format!("stats-header-{label}"))
                .w(px(width))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .py_1()
                .rounded(px(4.))
                .text_xs()
                .font_weight(FontWeight::BOLD)
                .text_color(if active { theme::BLUE } else { theme::TEXT })
                .cursor_pointer()
                .hover(|s| s.bg(theme::ROW_HOVER).text_color(theme::BLUE))
                .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                    this.toggle_stats_sort(field, cx)
                }))
                .child(format!("{label}{arrow}"));
            header_cells.push(cell.into_any_element());
        }

        let header = div()
            .flex()
            .items_center()
            .w_full()
            .h(px(34.))
            .px_2()
            .gap_1()
            .bg(theme::LIST_HEADER_BG)
            .border_b_1()
            .border_color(theme::BORDER_SOFT)
            .text_color(theme::TEXT)
            .children(header_cells);

        let sorted_ids = self
            .game
            .sorted_player_ids(self.stats_sort, self.stats_reverse);
        let mut rows: Vec<AnyElement> = Vec::new();
        if sorted_ids.is_empty() {
            rows.push(empty_row("暂无选手").into_any_element());
        } else {
            for (index, player_id) in sorted_ids.into_iter().enumerate() {
                let Some(player) = self.game.player(player_id) else {
                    continue;
                };
                let row = div()
                    .flex()
                    .items_center()
                    .w_full()
                    .h(px(34.))
                    .px_2()
                    .gap_1()
                    .border_b_1()
                    .border_color(theme::ROW_DIVIDER)
                    .when(index % 2 == 1, |d| d.bg(theme::ROW_ALT))
                    .hover(|d| d.bg(theme::ROW_HOVER))
                    .child(
                        div()
                            .w(px(36.))
                            .flex_none()
                            .flex()
                            .justify_center()
                            .child(rank_badge(index, px(22.))),
                    )
                    .child(
                        div()
                            .w(px(88.))
                            .flex_none()
                            .min_w_0()
                            .truncate()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(player.name.clone()),
                    )
                    .child(
                        div()
                            .w(px(64.))
                            .flex_none()
                            .flex()
                            .justify_center()
                            .font_family(theme::MONO_FONT_FAMILY)
                            .text_xs()
                            .child(player.max_streak.to_string()),
                    )
                    .child(
                        div()
                            .w(px(64.))
                            .flex_none()
                            .flex()
                            .justify_center()
                            .font_family(theme::MONO_FONT_FAMILY)
                            .text_xs()
                            .child(player.streak.to_string()),
                    )
                    .child(
                        div()
                            .w(px(48.))
                            .flex_none()
                            .flex()
                            .justify_center()
                            .font_family(theme::MONO_FONT_FAMILY)
                            .text_xs()
                            .child(player.wins.to_string()),
                    )
                    .child(
                        div()
                            .w(px(48.))
                            .flex_none()
                            .flex()
                            .justify_center()
                            .font_family(theme::MONO_FONT_FAMILY)
                            .text_xs()
                            .child(player.losses.to_string()),
                    )
                    .child(
                        div()
                            .w(px(48.))
                            .flex_none()
                            .flex()
                            .justify_center()
                            .font_family(theme::MONO_FONT_FAMILY)
                            .text_xs()
                            .child(player.win_rate_text()),
                    );
                rows.push(row.into_any_element());
            }
        }

        div()
            .w_full()
            .flex()
            .flex_col()
            .child(header)
            .children(rows)
            .into_any_element()
    }
}
