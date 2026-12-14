use gpui::{FontWeight, IntoElement, ParentElement, Styled, div, rgb};

use crate::theme::{GREEN, MUTED};

pub(crate) fn notice(title: &'static str, message: &'static str) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .p_4()
        .rounded_lg()
        .bg(rgb(0x202c32))
        .border_1()
        .border_color(rgb(0x31534e))
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(GREEN))
                .child(title),
        )
        .child(div().text_xs().text_color(rgb(MUTED)).child(message))
}
