use gpui_kit::assets::IconName;
use gpui_kit::component::Disableable as _;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClickEvent, Context, div, px};

use crate::app::CrazySaturdayApp;
use crate::game::table::Table;
use crate::theme;
use crate::ui::table_card::render_table_card;
use crate::ui::{card, header_bar, icon, pill_badge, section_header, soft_divider};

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
            if let Some(table) = self
                .game
                .get_table_by_id(*table_id)
                .filter(|table| table.active)
                && !ordered_tables
                    .iter()
                    .any(|existing| existing.table_id == *table_id)
            {
                ordered_tables.push(table);
            }
        }
        for table in &self.game.tables {
            if table.active
                && !ordered_tables
                    .iter()
                    .any(|existing| existing.table_id == table.table_id)
            {
                ordered_tables.push(table);
            }
        }

        let cards: Vec<AnyElement> = ordered_tables
            .iter()
            .map(|table| render_table_card(self, table, cx))
            .collect();

        let left_panel = card()
            .flex_1()
            .min_w_0()
            .min_h_0()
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
                    .px_3()
                    .py_2()
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_start()
                            .gap_3()
                            .children(cards),
                    ),
            );

        let right_panel = self.render_sidebar(cx);

        let body = div()
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .gap_3()
            .p_3()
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
        let remaining_players = self.game.get_remaining_players_count();

        div()
            .w_full()
            .h(px(60.))
            .flex_none()
            .flex()
            .items_center()
            .gap(px(6.))
            .px_3()
            .bg(theme::SURFACE)
            .border_t_1()
            .border_color(theme::BORDER_SOFT)
            .shadow_sm()
            .child(
                Button::new("game-back")
                    .icon(IconName::House)
                    .label("回到主界面")
                    .warning()
                    .small()
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _window, cx| this.back_to_setup(cx)),
                    ),
            )
            .child(soft_divider())
            .child(
                Button::new("export-match")
                    .icon(IconName::FileDown)
                    .label("导出对局详情")
                    .success()
                    .small()
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.export_match_records(window, cx)
                    })),
            )
            .child(
                Button::new("export-stats")
                    .icon(IconName::FileDown)
                    .label("导出核心统计")
                    .success()
                    .small()
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.export_streak_stats(window, cx)
                    })),
            )
            .child(soft_divider())
            .child(
                Button::new("open-destiny")
                    .icon(IconName::Zap)
                    .label("逆天改命")
                    .info()
                    .small()
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.open_destiny(window, cx)
                    })),
            )
            .child(
                Button::new("open-quit")
                    .icon(IconName::LogOut)
                    .label("选手弃赛")
                    .danger()
                    .small()
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, window, cx| this.open_quit(window, cx)),
                    ),
            )
            .child(
                Button::new("open-join")
                    .icon(IconName::UserPlus)
                    .label("挑战者加入")
                    .primary()
                    .small()
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, window, cx| this.open_join(window, cx)),
                    ),
            )
            .child(soft_divider())
            .child(
                pill_badge(
                    format!("剩余选手：{remaining_players}"),
                    theme::PANEL_BG,
                    theme::HEADER,
                )
                .child(icon(IconName::Users, px(13.), theme::BLUE)),
            )
            .child(div().flex_1().min_w(px(4.)))
            .child(
                Button::new("history-prev")
                    .icon(IconName::ChevronLeft)
                    .small()
                    .outline()
                    .disabled(current_index <= 0)
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _window, cx| this.history_prev(cx)),
                    ),
            )
            .child(pill_badge(
                state_label,
                theme::LIST_HEADER_BG,
                theme::HEADER,
            ))
            .child(
                Button::new("history-next")
                    .icon(IconName::ChevronRight)
                    .small()
                    .outline()
                    .disabled(current_index >= state_count - 1)
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _window, cx| this.history_next(cx)),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(20.))
                    .max_w(px(180.))
                    .truncate()
                    .text_xs()
                    .text_color(theme::TEXT_MUTED)
                    .child(description),
            )
            .child(
                Button::new("history-enter")
                    .icon(IconName::Check)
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
