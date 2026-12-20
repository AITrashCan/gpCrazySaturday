use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Disableable as _, Sizable as _};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClickEvent, Context, div, px, rgb};

use crate::app::{CrazySaturdayApp, HP_MAX, HP_MIN};
use crate::theme;
use crate::ui::{choice_button, empty_row, form_row, header_bar, hp_dots, section_header};

impl CrazySaturdayApp {
    pub fn render_fixed_participants(&self, cx: &mut Context<Self>) -> AnyElement {
        let header = header_bar("疯狂星期六抢1大赛 - 固定参赛选手管理");

        let participants = self.fixed.get_all_participants();

        let table_header = div()
            .flex()
            .items_center()
            .w_full()
            .h(px(32.))
            .px_2()
            .gap_1()
            .bg(rgb(0xdfe6e9))
            .border_b_1()
            .border_color(theme::BORDER)
            .text_xs()
            .font_weight(gpui_kit::FontWeight::BOLD)
            .text_color(theme::TEXT)
            .child(div().w(px(110.)).flex_none().child("姓名"))
            .child(div().w(px(120.)).flex_none().child("联系方式"))
            .child(div().w(px(160.)).flex_none().child("邮箱"))
            .child(div().flex_1().child("家庭住址"))
            .child(
                div()
                    .w(px(100.))
                    .flex_none()
                    .flex()
                    .justify_center()
                    .child("初始HP"),
            );

        let mut rows: Vec<AnyElement> = Vec::new();
        if participants.is_empty() {
            rows.push(empty_row("暂无固定参赛选手").into_any_element());
        } else {
            for (index, participant) in participants.iter().enumerate() {
                let name = participant.name.clone();
                let selected = self.selected_fixed.as_deref() == Some(name.as_str());
                let row = div()
                    .id(format!("fixed-row-{index}"))
                    .flex()
                    .items_center()
                    .w_full()
                    .h(px(32.))
                    .px_2()
                    .gap_1()
                    .border_b_1()
                    .border_color(rgb(0xeeeeee))
                    .when(selected, |d| d.bg(theme::ROW_SELECTED))
                    .when(!selected && index % 2 == 1, |d| d.bg(theme::ROW_ALT))
                    .when(!selected, |d| d.hover(|s| s.bg(theme::ROW_HOVER)))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.select_fixed_participant(&name, window, cx);
                    }))
                    .child(
                        div()
                            .w(px(110.))
                            .flex_none()
                            .text_xs()
                            .child(participant.name.clone()),
                    )
                    .child(
                        div()
                            .w(px(120.))
                            .flex_none()
                            .text_xs()
                            .child(participant.contact.clone()),
                    )
                    .child(
                        div()
                            .w(px(160.))
                            .flex_none()
                            .text_xs()
                            .child(participant.email.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_xs()
                            .child(participant.address.clone()),
                    )
                    .child(
                        div()
                            .w(px(100.))
                            .flex_none()
                            .flex()
                            .justify_center()
                            .text_xs()
                            .text_color(theme::ORANGE)
                            .child(hp_dots(participant.initial_hp)),
                    );
                rows.push(row.into_any_element());
            }
        }

        let list_card = div()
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
                format!("固定参赛选手列表（{}人）", participants.len()),
                theme::ORANGE,
            ))
            .child(table_header)
            .child(
                div()
                    .id("fixed-list-scroll")
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .overflow_y_scrollbar()
                    .children(rows),
            );

        let mut hp_buttons: Vec<AnyElement> = Vec::new();
        for hp in HP_MIN..=HP_MAX {
            hp_buttons.push(
                choice_button(
                    format!("fixed-hp-{hp}"),
                    hp.to_string(),
                    self.fixed_hp == hp,
                    cx.listener(move |this, _: &ClickEvent, _window, cx| this.fixed_set_hp(hp, cx)),
                )
                .into_any_element(),
            );
        }

        let form_title = if self.selected_fixed.is_some() {
            "修改固定参赛选手"
        } else {
            "添加固定参赛选手"
        };

        let form_card = div()
            .w(px(380.))
            .flex_none()
            .min_h_0()
            .flex()
            .flex_col()
            .bg(theme::CARD)
            .border_1()
            .border_color(theme::BORDER)
            .rounded(px(6.))
            .overflow_hidden()
            .child(section_header(form_title, theme::BLUE))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .child(form_row("姓名：", &self.fixed_name))
                    .child(form_row("联系方式：", &self.fixed_contact))
                    .child(form_row("邮箱：", &self.fixed_email))
                    .child(form_row("家庭住址：", &self.fixed_address))
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .gap_2()
                            .w_full()
                            .child(
                                div()
                                    .w(px(96.))
                                    .flex_none()
                                    .text_sm()
                                    .pt_1()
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
                        div().text_xs().text_color(theme::TEXT_MUTED).child(
                            "姓名和联系方式为必填项；姓名长度 1-20 个字符；每次变更立即保存。",
                        ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .mt_1()
                            .child(
                                Button::new("fixed-save")
                                    .label(if self.selected_fixed.is_some() {
                                        "保存修改"
                                    } else {
                                        "添加选手"
                                    })
                                    .success()
                                    .small()
                                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                        this.add_or_update_fixed(window, cx)
                                    })),
                            )
                            .child(
                                Button::new("fixed-delete")
                                    .label("删除")
                                    .danger()
                                    .small()
                                    .disabled(self.selected_fixed.is_none())
                                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                        this.request_delete_fixed(window, cx)
                                    })),
                            )
                            .child(
                                Button::new("fixed-clear")
                                    .label("清空表单")
                                    .secondary()
                                    .small()
                                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                        this.clear_fixed_form(window, cx)
                                    })),
                            ),
                    ),
            );

        let toolbar = div()
            .flex()
            .items_center()
            .gap_2()
            .w_full()
            .child(
                Button::new("fixed-back")
                    .label("返回选手设置")
                    .warning()
                    .small()
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _window, cx| this.back_from_fixed(cx)),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(theme::TEXT_MUTED)
                    .child("单击列表中的选手可载入到右侧表单；选中后点击「删除」可移除。"),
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
                    .gap_2()
                    .px_4()
                    .py_3()
                    .child(toolbar)
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .w_full()
                            .flex()
                            .gap_3()
                            .child(list_card)
                            .child(form_card),
                    ),
            )
            .into_any_element()
    }
}
