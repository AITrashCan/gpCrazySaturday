use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::Input;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClickEvent, Context, div, px, rgb};

use crate::app::{CrazySaturdayApp, HP_MAX, HP_MIN};
use crate::theme;
use crate::ui::{choice_button, empty_row, header_bar, hp_dots};

impl CrazySaturdayApp {
    pub fn render_setup(&self, cx: &mut Context<Self>) -> AnyElement {
        let header = header_bar("疯狂星期六抢1大赛 - 选手设置");

        let toolbar = div()
            .flex()
            .items_center()
            .gap_2()
            .w_full()
            .child(
                Checkbox::new("test-mode")
                    .checked(self.test_mode)
                    .label("测试模式")
                    .on_click(cx.listener(|this, checked: &bool, _window, cx| {
                        this.set_test_mode(*checked, cx)
                    })),
            )
            .child(
                div()
                    .text_sm()
                    .font_weight(gpui_kit::FontWeight::BOLD)
                    .ml_2()
                    .child(format!("选手列表（{}人）", self.game.players.len())),
            )
            .child(div().flex_1())
            .child(
                Button::new("open-fixed")
                    .label("固定参赛选手")
                    .warning()
                    .small()
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.open_fixed_participants(window, cx)
                    })),
            )
            .child(
                Button::new("load-history")
                    .label("加载历史状态")
                    .info()
                    .small()
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.load_history_state(window, cx)
                    })),
            )
            .child(if self.game.players.len() >= 2 {
                Button::new("open-start")
                    .label("重新开始比赛")
                    .success()
                    .small()
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.open_start_dialog(window, cx)
                    }))
                    .into_any_element()
            } else {
                div()
                    .text_sm()
                    .font_weight(gpui_kit::FontWeight::BOLD)
                    .text_color(theme::RED)
                    .child("至少需要2名选手")
                    .into_any_element()
            });

        // 选手表格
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
                    .w(px(80.))
                    .flex_none()
                    .flex()
                    .justify_center()
                    .child("序号"),
            )
            .child(
                div()
                    .w(px(220.))
                    .flex_none()
                    .flex()
                    .justify_center()
                    .child("姓名"),
            )
            .child(div().flex_1().flex().justify_center().child("初始HP"));

        let mut rows: Vec<AnyElement> = Vec::new();
        if self.game.players.is_empty() {
            rows.push(empty_row("暂无选手，请在下方添加").into_any_element());
        } else {
            for (index, player) in self.game.players.iter().enumerate() {
                let selected = self.selected_player == Some(player.id);
                let player_id = player.id;
                let row = div()
                    .id(format!("setup-player-row-{index}"))
                    .w_full()
                    .h(px(34.))
                    .flex()
                    .flex_none()
                    .items_center()
                    .border_b_1()
                    .border_color(rgb(0xeeeeee))
                    .when(selected, |d| d.bg(theme::ROW_SELECTED))
                    .when(!selected && index % 2 == 1, |d| d.bg(theme::ROW_ALT))
                    .when(!selected, |d| d.hover(|s| s.bg(theme::ROW_HOVER)))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                        this.selected_player = Some(player_id);
                        if event.click_count() >= 2 {
                            this.open_edit_player(player_id, window, cx);
                        } else {
                            cx.notify();
                        }
                    }))
                    .child(
                        div()
                            .w(px(80.))
                            .flex_none()
                            .flex()
                            .justify_center()
                            .text_sm()
                            .child((index + 1).to_string()),
                    )
                    .child(
                        div()
                            .w(px(220.))
                            .flex_none()
                            .flex()
                            .justify_center()
                            .text_sm()
                            .child(player.name.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .justify_center()
                            .text_sm()
                            .text_color(theme::ORANGE)
                            .child(hp_dots(player.initial_lives)),
                    );
                rows.push(row.into_any_element());
            }
        }

        let table_card = div()
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_col()
            .bg(theme::CARD)
            .border_1()
            .border_color(theme::BORDER)
            .rounded(px(4.))
            .overflow_hidden()
            .child(table_header)
            .child(
                div()
                    .id("setup-players-scroll")
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .overflow_y_scrollbar()
                    .children(rows),
            );

        // 添加选手区
        let mut hp_buttons: Vec<AnyElement> = Vec::new();
        for hp in HP_MIN..=HP_MAX {
            hp_buttons.push(
                choice_button(
                    format!("setup-hp-{hp}"),
                    hp.to_string(),
                    self.setup_hp == hp,
                    cx.listener(move |this, _: &ClickEvent, _window, cx| this.setup_set_hp(hp, cx)),
                )
                .into_any_element(),
            );
        }

        let mut fixed_suggestions: Vec<AnyElement> = Vec::new();
        if !self.fixed.is_empty() {
            fixed_suggestions.push(
                div()
                    .text_xs()
                    .text_color(theme::TEXT_MUTED)
                    .child("固定选手：")
                    .into_any_element(),
            );
            for name in self.fixed.get_all_names() {
                let suggestion_name = name.clone();
                fixed_suggestions.push(
                    Button::new(format!("setup-fixed-suggest-{name}"))
                        .label(name)
                        .small()
                        .outline()
                        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                            this.apply_fixed_to_setup(&suggestion_name, window, cx)
                        }))
                        .into_any_element(),
                );
            }
        }

        let add_card = div()
            .flex_none()
            .w_full()
            .mt_2()
            .p_3()
            .bg(theme::CARD)
            .border_1()
            .border_color(theme::BORDER)
            .rounded(px(4.))
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_xs()
                    .text_color(theme::TEXT_MUTED)
                    .child("提示：单击选中选手，双击可编辑选手信息，选中后点击删除按钮可删除"),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_wrap()
                    .gap_2()
                    .child(div().text_sm().child("姓名："))
                    .child(Input::new(&self.setup_name).w(px(200.)))
                    .child(div().text_sm().ml_2().child("HP："))
                    .children(hp_buttons),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        Button::new("setup-add-player")
                            .label("添加选手")
                            .success()
                            .small()
                            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                this.add_setup_player(window, cx)
                            })),
                    )
                    .child(
                        Button::new("setup-edit-player")
                            .label("编辑选中")
                            .secondary()
                            .small()
                            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                this.edit_selected_player(window, cx)
                            })),
                    )
                    .child(
                        Button::new("setup-delete-player")
                            .label("删除选中")
                            .danger()
                            .small()
                            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                this.delete_selected_player(window, cx)
                            })),
                    ),
            )
            .when(!fixed_suggestions.is_empty(), |d| {
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .flex_wrap()
                        .gap_1()
                        .children(fixed_suggestions),
                )
            });

        div()
            .size_full()
            .flex()
            .flex_col()
            .child(header)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .px_4()
                    .py_3()
                    .child(toolbar)
                    .child(table_card)
                    .child(add_card),
            )
            .into_any_element()
    }
}
