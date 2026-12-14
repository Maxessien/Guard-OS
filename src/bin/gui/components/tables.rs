use gpui::{FontWeight, IntoElement, ParentElement, Styled, div, rgb};

use crate::theme::{BORDER, MUTED};

pub(crate) fn table_header(columns: &'static [&'static str]) -> impl IntoElement {
    let mut row = div()
        .flex()
        .items_center()
        .justify_between()
        .gap_4()
        .pb_3()
        .border_b_1()
        .border_color(rgb(BORDER));
    for column in columns {
        row = row.child(
            div()
                .flex_1()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(MUTED))
                .child(*column),
        );
    }
    row
}

pub(crate) fn flag_row(
    kind: &'static str,
    detection: &'static str,
    time: &'static str,
    severity: &'static str,
    color: u32,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_4()
        .py_4()
        .border_b_1()
        .border_color(rgb(BORDER))
        .child(div().flex_1().text_sm().text_color(rgb(MUTED)).child(kind))
        .child(div().flex_1().text_sm().child(detection))
        .child(div().flex_1().text_sm().text_color(rgb(MUTED)).child(time))
        .child(
            div()
                .flex_1()
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(color))
                .child(severity),
        )
}

pub(crate) fn log_row(
    time: &'static str,
    level: &'static str,
    color: u32,
    event: &'static str,
    source: &'static str,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_4()
        .py_4()
        .border_b_1()
        .border_color(rgb(BORDER))
        .child(div().flex_1().text_sm().text_color(rgb(MUTED)).child(time))
        .child(
            div()
                .flex_1()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(color))
                .child(level),
        )
        .child(div().flex_1().text_sm().child(event))
        .child(
            div()
                .flex_1()
                .text_sm()
                .text_color(rgb(MUTED))
                .child(source),
        )
}
