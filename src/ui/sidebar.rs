use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClickEvent, Context, div, px, rgb};

use crate::app::CrazySaturdayApp;
use crate::game::player::StatsSortField;
use crate::theme;
use crate::ui::{choice_button, empty_row, hp_color, section_header};

impl CrazySaturdayApp {
    pub fn render_sidebar(&self, cx: &mut Context<Self>) -> AnyElement {
        let tabs = ["场外候补区", "已淘汰选手区", "对局详情", "核心数据"];
        let mut tab_buttons: Vec<AnyElement> = Vec::new();
        for (index, label) in tabs.iter().enumerate() {
            tab_buttons.push(
                choice_button(
                    format!("sidebar-tab-{index}"),
                    *label,
                    self.active_tab == index,
                    cx.listener(move |this, _: &ClickEvent, _window, cx| {
                        this.active_tab = index;
                        cx.notify();
                    }),
                )
                .into_any_element(),
            );
        }

        let content = match self.active_tab {
            0 => self.render_outside_tab(),
            1 => self.render_eliminated_tab(),
            2 => self.render_records_tab(),
            _ => self.render_stats_tab(cx),
        };

        div()
            .w(px(450.))
            .flex_none()
            .min_h_0()
            .flex()
            .flex_col()
            .bg(theme::CARD)
            .border_1()
            .border_color(theme::BORDER)
            .rounded(px(6.))
            .overflow_hidden()
            .child(section_header("选手状态", theme::GREEN))
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_none()
                    .gap_1()
                    .px_2()
                    .py_2()
                    .bg(rgb(0xf5f7f8))
                    .border_b_1()
                    .border_color(theme::BORDER)
                    .children(tab_buttons),
            )
            .child(
                div()
                    .id(format!("sidebar-scroll-{}", self.active_tab))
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
            .h(px(30.))
            .px_3()
            .bg(rgb(0xdfe6e9))
            .border_b_1()
            .border_color(theme::BORDER)
            .text_xs()
            .font_weight(gpui_kit::FontWeight::BOLD)
            .text_color(theme::TEXT)
            .child(div().flex_1().child("姓名"))
            .child(
                div()
                    .w(px(110.))
                    .flex_none()
                    .flex()
                    .justify_center()
                    .child("生命值"),
            );

        let mut rows: Vec<AnyElement> = Vec::new();
        if self.game.outside_waiting.is_empty() {
            rows.push(empty_row("暂无选手").into_any_element());
        } else {
            for (index, &pid) in self.game.outside_waiting.iter().enumerate() {
                let Some(player) = self.game.player(pid) else {
                    continue;
                };
                let row = div()
                    .flex()
                    .items_center()
                    .w_full()
                    .h(px(32.))
                    .px_3()
                    .border_b_1()
                    .border_color(rgb(0xeeeeee))
                    .when(index % 2 == 1, |d| d.bg(theme::ROW_ALT))
                    .child(
                        div()
                            .flex_1()
                            .text_sm()
                            .text_color(hp_color(player.current_lives))
                            .child(player.name.clone()),
                    )
                    .child(
                        div()
                            .w(px(110.))
                            .flex_none()
                            .flex()
                            .justify_center()
                            .text_sm()
                            .font_weight(gpui_kit::FontWeight::BOLD)
                            .text_color(hp_color(player.current_lives))
                            .child(format!("{}/{}", player.current_lives, player.initial_lives)),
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

    fn render_eliminated_tab(&self) -> AnyElement {
        let header = div()
            .w_full()
            .h(px(30.))
            .flex()
            .items_center()
            .px_3()
            .bg(rgb(0xdfe6e9))
            .border_b_1()
            .border_color(theme::BORDER)
            .text_xs()
            .font_weight(gpui_kit::FontWeight::BOLD)
            .text_color(theme::TEXT)
            .child("姓名");

        let mut rows: Vec<AnyElement> = Vec::new();
        if self.game.eliminated.is_empty() {
            rows.push(empty_row("暂无选手").into_any_element());
        } else {
            for (index, &pid) in self.game.eliminated.iter().enumerate() {
                let Some(player) = self.game.player(pid) else {
                    continue;
                };
                let row = div()
                    .flex()
                    .items_center()
                    .w_full()
                    .h(px(32.))
                    .px_3()
                    .border_b_1()
                    .border_color(rgb(0xeeeeee))
                    .when(index % 2 == 1, |d| d.bg(theme::ROW_ALT))
                    .child(
                        div()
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
            .h(px(30.))
            .px_2()
            .gap_1()
            .bg(rgb(0xdfe6e9))
            .border_b_1()
            .border_color(theme::BORDER)
            .text_xs()
            .font_weight(gpui_kit::FontWeight::BOLD)
            .text_color(theme::TEXT)
            .child(div().w(px(42.)).flex_none().child("桌号"))
            .child(div().w(px(72.)).flex_none().child("时间"))
            .child(div().flex_1().child("胜者"))
            .child(div().flex_1().child("负者"));

        let mut rows: Vec<AnyElement> = Vec::new();
        if self.game.match_records.is_empty() {
            rows.push(empty_row("暂无对局记录").into_any_element());
        } else {
            let mut index = 0;
            let mut row_index = 0;
            while index + 1 < self.game.match_records.len() {
                let winner = &self.game.match_records[index];
                let loser = &self.game.match_records[index + 1];
                let row = div()
                    .flex()
                    .items_center()
                    .w_full()
                    .h(px(30.))
                    .px_2()
                    .gap_1()
                    .border_b_1()
                    .border_color(rgb(0xeeeeee))
                    .when(row_index % 2 == 1, |d| d.bg(theme::ROW_ALT))
                    .child(
                        div()
                            .w(px(42.))
                            .flex_none()
                            .text_xs()
                            .child(winner.table_id.to_string()),
                    )
                    .child(
                        div()
                            .w(px(72.))
                            .flex_none()
                            .text_xs()
                            .child(winner.start_time.format("%H:%M:%S").to_string()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_xs()
                            .text_color(theme::GREEN)
                            .child(winner.player_name.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_xs()
                            .text_color(theme::RED)
                            .child(loser.player_name.clone()),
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
                .w(px(32.))
                .flex_none()
                .flex()
                .justify_center()
                .child("排名")
                .into_any_element(),
        );
        header_cells.push(
            div()
                .w(px(92.))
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
                .text_xs()
                .font_weight(gpui_kit::FontWeight::BOLD)
                .text_color(if active { theme::BLUE } else { theme::TEXT })
                .cursor_pointer()
                .hover(|s| s.text_color(theme::BLUE))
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
            .h(px(32.))
            .px_2()
            .gap_1()
            .bg(rgb(0xdfe6e9))
            .border_b_1()
            .border_color(theme::BORDER)
            .text_color(theme::TEXT)
            .children(header_cells);

        let sorted_ids = self
            .game
            .sorted_player_ids(self.stats_sort, self.stats_reverse);
        let mut rows: Vec<AnyElement> = Vec::new();
        if sorted_ids.is_empty() {
            rows.push(empty_row("暂无选手").into_any_element());
        } else {
            for (index, pid) in sorted_ids.into_iter().enumerate() {
                let Some(player) = self.game.player(pid) else {
                    continue;
                };
                let row = div()
                    .flex()
                    .items_center()
                    .w_full()
                    .h(px(30.))
                    .px_2()
                    .gap_1()
                    .border_b_1()
                    .border_color(rgb(0xeeeeee))
                    .when(index % 2 == 1, |d| d.bg(theme::ROW_ALT))
                    .child(
                        div()
                            .w(px(32.))
                            .flex_none()
                            .flex()
                            .justify_center()
                            .text_xs()
                            .child((index + 1).to_string()),
                    )
                    .child(
                        div()
                            .w(px(92.))
                            .flex_none()
                            .text_xs()
                            .child(player.name.clone()),
                    )
                    .child(
                        div()
                            .w(px(64.))
                            .flex_none()
                            .flex()
                            .justify_center()
                            .text_xs()
                            .child(player.max_streak.to_string()),
                    )
                    .child(
                        div()
                            .w(px(64.))
                            .flex_none()
                            .flex()
                            .justify_center()
                            .text_xs()
                            .child(player.streak.to_string()),
                    )
                    .child(
                        div()
                            .w(px(48.))
                            .flex_none()
                            .flex()
                            .justify_center()
                            .text_xs()
                            .child(player.wins.to_string()),
                    )
                    .child(
                        div()
                            .w(px(48.))
                            .flex_none()
                            .flex()
                            .justify_center()
                            .text_xs()
                            .child(player.losses.to_string()),
                    )
                    .child(
                        div()
                            .w(px(48.))
                            .flex_none()
                            .flex()
                            .justify_center()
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
