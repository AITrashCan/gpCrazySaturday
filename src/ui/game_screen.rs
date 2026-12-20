use gpui_kit::component::Disableable as _;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClickEvent, Context, div, px, rgb};

use crate::app::CrazySaturdayApp;
use crate::game::table::Table;
use crate::theme;
use crate::ui::{header_bar, hp_color, section_header};

impl CrazySaturdayApp {
    pub fn render_game(&self, cx: &mut Context<Self>) -> AnyElement {
        let title = if self.game.game_name.is_empty() {
            "疯狂星期六抢1大赛 - 比赛进行中".to_string()
        } else {
            format!("疯狂星期六抢1大赛 - {}", self.game.game_name)
        };
        let header = header_bar(title);

        // 按 table_priority 排序的活跃球台
        let mut ordered_tables: Vec<&Table> = Vec::new();
        for table_id in &self.game.table_priority {
            if let Some(table) = self.game.get_table_by_id(*table_id).filter(|t| t.active)
                && !ordered_tables.iter().any(|t| t.table_id == *table_id)
            {
                ordered_tables.push(table);
            }
        }
        for table in &self.game.tables {
            if table.active && !ordered_tables.iter().any(|t| t.table_id == table.table_id) {
                ordered_tables.push(table);
            }
        }

        let cards: Vec<AnyElement> = ordered_tables
            .iter()
            .map(|table| self.render_table_card(table, cx))
            .collect();

        let left_panel = div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .bg(theme::CARD)
            .border_1()
            .border_color(theme::BORDER)
            .rounded(px(6.))
            .overflow_hidden()
            .child(section_header(
                format!("球台区域（{} 张活跃球台）", ordered_tables.len()),
                theme::BLUE,
            ))
            .child(
                div()
                    .id("tables-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .p_3()
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_start()
                            .gap_2()
                            .children(cards),
                    ),
            );

        let right_panel = self.render_sidebar(cx);

        let body = div()
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .gap_2()
            .px_3()
            .py_2()
            .child(left_panel)
            .child(right_panel);

        let bottom_bar = self.render_bottom_bar(cx);

        div()
            .size_full()
            .flex()
            .flex_col()
            .child(header)
            .child(body)
            .child(bottom_bar)
            .into_any_element()
    }

    fn render_table_card(&self, table: &Table, cx: &mut Context<Self>) -> AnyElement {
        let table_id = table.table_id;
        let closing = self.game.tables_to_close.contains(&table_id);

        let host = table.host.and_then(|id| self.game.player(id));
        let challenger = table.challenger.and_then(|id| self.game.player(id));
        let has_match = table.has_match();

        let card_bg = if closing {
            theme::CLOSING_BG
        } else {
            rgb(0xf8f9fa)
        };
        let card_border = if closing {
            theme::CLOSING_BORDER
        } else {
            theme::BORDER
        };

        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .h(px(32.))
            .px_2()
            .bg(if closing {
                theme::RED
            } else {
                theme::TABLE_HEADER
            })
            .child(
                div()
                    .text_sm()
                    .font_weight(gpui_kit::FontWeight::BOLD)
                    .text_color(rgb(0xffffff))
                    .child(format!("{table_id}号球台")),
            )
            .child(if closing {
                div()
                    .text_xs()
                    .text_color(rgb(0xffffff))
                    .child("已标记撤台")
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

        let host_id = table.host;
        let challenger_id = table.challenger;

        let host_row = div()
            .flex()
            .items_center()
            .gap_1()
            .w_full()
            .child(
                div()
                    .w(px(48.))
                    .flex_none()
                    .text_xs()
                    .font_weight(gpui_kit::FontWeight::BOLD)
                    .text_color(theme::TEXT)
                    .child("擂主："),
            )
            .child(match host {
                Some(player) => div()
                    .flex_1()
                    .min_w_0()
                    .text_sm()
                    .text_color(hp_color(player.current_lives))
                    .child(format!(
                        "{} ({}/{})",
                        player.name, player.current_lives, player.initial_lives
                    ))
                    .into_any_element(),
                None => div()
                    .flex_1()
                    .text_sm()
                    .text_color(theme::TEXT_MUTED)
                    .child("等待中...")
                    .into_any_element(),
            })
            .when(has_match, |d| {
                let id = host_id;
                d.child(
                    Button::new(format!("eliminate-host-{table_id}"))
                        .label("判负")
                        .danger()
                        .xsmall()
                        .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                            if let Some(player_id) = id {
                                this.request_eliminate(player_id, table_id, cx);
                            }
                        })),
                )
            });

        let challenger_row = div()
            .flex()
            .items_center()
            .gap_1()
            .w_full()
            .child(
                div()
                    .w(px(48.))
                    .flex_none()
                    .text_xs()
                    .font_weight(gpui_kit::FontWeight::BOLD)
                    .text_color(theme::TEXT)
                    .child("挑战者："),
            )
            .child(match challenger {
                Some(player) => div()
                    .flex_1()
                    .min_w_0()
                    .text_sm()
                    .text_color(hp_color(player.current_lives))
                    .child(format!(
                        "{} ({}/{})",
                        player.name, player.current_lives, player.initial_lives
                    ))
                    .into_any_element(),
                None => div()
                    .flex_1()
                    .text_sm()
                    .text_color(theme::TEXT_MUTED)
                    .child("等待中...")
                    .into_any_element(),
            })
            .when(has_match, |d| {
                let id = challenger_id;
                d.child(
                    Button::new(format!("eliminate-challenger-{table_id}"))
                        .label("判负")
                        .danger()
                        .xsmall()
                        .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                            if let Some(player_id) = id {
                                this.request_eliminate(player_id, table_id, cx);
                            }
                        })),
                )
            });

        let mut waiting_children: Vec<AnyElement> = Vec::new();
        if table.waiting.is_empty() {
            waiting_children.push(
                div()
                    .text_sm()
                    .text_color(theme::TEXT_MUTED)
                    .child("暂无")
                    .into_any_element(),
            );
        } else {
            for &pid in &table.waiting {
                if let Some(player) = self.game.player(pid) {
                    waiting_children.push(
                        div()
                            .text_xs()
                            .text_color(hp_color(player.current_lives))
                            .child(format!(
                                "{} ({}/{})",
                                player.name, player.current_lives, player.initial_lives
                            ))
                            .into_any_element(),
                    );
                }
            }
        }

        let waiting_row = div()
            .flex()
            .items_start()
            .gap_1()
            .w_full()
            .child(
                div()
                    .w(px(48.))
                    .flex_none()
                    .text_xs()
                    .font_weight(gpui_kit::FontWeight::BOLD)
                    .text_color(theme::TEXT)
                    .child("候补："),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_wrap()
                    .gap_1()
                    .children(waiting_children),
            );

        div()
            .w(px(286.))
            .flex_none()
            .flex()
            .flex_col()
            .bg(card_bg)
            .border_1()
            .border_color(card_border)
            .rounded(px(6.))
            .overflow_hidden()
            .child(header)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_2()
                    .child(host_row)
                    .child(challenger_row)
                    .child(waiting_row),
            )
            .into_any_element()
    }

    fn render_bottom_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let current_index = self.game.get_current_state_index();
        let state_count = self.game.get_state_count() as i64;
        let description = if current_index >= 0 {
            self.game.get_state_description(current_index)
        } else {
            String::new()
        };
        let state_label = if state_count > 0 {
            format!("状态: {}/{}", current_index, state_count - 1)
        } else {
            "状态: -/-".to_string()
        };

        div()
            .w_full()
            .h(px(52.))
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .px_4()
            .bg(theme::CARD)
            .border_t_1()
            .border_color(theme::BORDER)
            .child(
                Button::new("game-back")
                    .label("回到主界面")
                    .warning()
                    .small()
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _window, cx| this.back_to_setup(cx)),
                    ),
            )
            .child(
                Button::new("export-match")
                    .label("导出对局详情")
                    .success()
                    .small()
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.export_match_records(window, cx)
                    })),
            )
            .child(
                Button::new("export-stats")
                    .label("导出核心统计")
                    .success()
                    .small()
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.export_streak_stats(window, cx)
                    })),
            )
            .child(
                Button::new("open-destiny")
                    .label("逆天改命")
                    .info()
                    .small()
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.open_destiny(window, cx)
                    })),
            )
            .child(
                Button::new("open-quit")
                    .label("选手弃赛")
                    .danger()
                    .small()
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, window, cx| this.open_quit(window, cx)),
                    ),
            )
            .child(
                Button::new("open-join")
                    .label("挑战者加入")
                    .primary()
                    .small()
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, window, cx| this.open_join(window, cx)),
                    ),
            )
            .child(
                div()
                    .text_sm()
                    .font_weight(gpui_kit::FontWeight::BOLD)
                    .ml_1()
                    .child(format!(
                        "剩余选手：{}",
                        self.game.get_remaining_players_count()
                    )),
            )
            .child(div().flex_1())
            .child(
                Button::new("history-prev")
                    .label("◀")
                    .small()
                    .outline()
                    .disabled(current_index <= 0)
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _window, cx| this.history_prev(cx)),
                    ),
            )
            .child(
                div()
                    .text_sm()
                    .font_weight(gpui_kit::FontWeight::BOLD)
                    .child(state_label),
            )
            .child(
                Button::new("history-next")
                    .label("▶")
                    .small()
                    .outline()
                    .disabled(current_index >= state_count - 1)
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _window, cx| this.history_next(cx)),
                    ),
            )
            .child(
                div()
                    .max_w(px(180.))
                    .overflow_hidden()
                    .text_xs()
                    .text_color(theme::TEXT_MUTED)
                    .child(description),
            )
            .child(
                Button::new("history-enter")
                    .label("进入状态")
                    .info()
                    .small()
                    .disabled(current_index < 0)
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.enter_current_state(window, cx)
                    })),
            )
            .into_any_element()
    }
}
