use gpui::{FontWeight, IntoElement, ParentElement, Styled, div, px, rgb};

use crate::theme::{BORDER, MUTED, PANEL};

pub(crate) fn status_dot(color: u32) -> impl IntoElement {
    div().size(px(8.0)).rounded_full().bg(rgb(color))
}

pub(crate) fn stat_card(
    label: &'static str,
    value: &'static str,
    hint: &'static str,
    accent: u32,
) -> impl IntoElement {
    div()
        .flex_1()
        .flex()
        .flex_col()
        .gap_3()
        .p_5()
        .rounded_xl()
        .bg(rgb(PANEL))
        .border_1()
        .border_color(rgb(BORDER))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(MUTED))
                        .child(label),
                )
                .child(status_dot(accent)),
        )
        .child(
            div()
                .text_3xl()
                .font_weight(FontWeight::SEMIBOLD)
                .child(value),
        )
        .child(div().text_xs().text_color(rgb(MUTED)).child(hint))
}

pub(crate) fn panel_heading(title: &'static str, subtitle: &'static str) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
        .child(div().text_xs().text_color(rgb(MUTED)).child(subtitle))
}

pub(crate) fn activity_row(
    time: &'static str,
    title: &'static str,
    detail: &'static str,
    level: &'static str,
    color: u32,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_4()
        .py_3()
        .border_b_1()
        .border_color(rgb(BORDER))
        .child(
            div()
                .w(px(62.0))
                .text_xs()
                .text_color(rgb(MUTED))
                .child(time),
        )
        .child(status_dot(color))
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap_1()
                .child(div().text_sm().child(title))
                .child(div().text_xs().text_color(rgb(MUTED)).child(detail)),
        )
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(color))
                .child(level),
        )
}

pub(crate) fn status_line(
    label: &'static str,
    value: &'static str,
    color: u32,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .py_2()
        .border_b_1()
        .border_color(rgb(BORDER))
        .child(div().text_sm().text_color(rgb(MUTED)).child(label))
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(status_dot(color))
                .child(div().text_xs().child(value)),
        )
}
