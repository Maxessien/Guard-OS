use gpui::{FontWeight, IntoElement, ParentElement, Styled, div, rgb};

use crate::theme::{BORDER, MUTED, PANEL};

pub(crate) fn config_group(
    title: &'static str,
    entries: &'static [(&'static str, &'static str)],
) -> impl IntoElement {
    let mut group = div()
        .flex_1()
        .flex()
        .flex_col()
        .gap_2()
        .p_5()
        .rounded_xl()
        .bg(rgb(PANEL))
        .border_1()
        .border_color(rgb(BORDER))
        .child(div().mb_2().font_weight(FontWeight::SEMIBOLD).child(title));

    for (label, value) in entries {
        group = group.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_4()
                .py_2()
                .border_b_1()
                .border_color(rgb(BORDER))
                .child(div().text_sm().text_color(rgb(MUTED)).child(*label))
                .child(div().text_sm().child(*value)),
        );
    }

    group
}
