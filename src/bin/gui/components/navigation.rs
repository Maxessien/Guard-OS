use gpui::{
    App, ClickEvent, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, Window, div, rgb,
};

use crate::theme::{GREEN, MUTED, SIDEBAR};

pub(crate) fn nav_item<F>(
    id: &'static str,
    label: &'static str,
    active: bool,
    on_click: F,
) -> impl IntoElement
where
    F: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
{
    let background = if active { 0x263a3a } else { SIDEBAR };
    let foreground = if active { GREEN } else { MUTED };
    div()
        .id(id)
        .flex()
        .items_center()
        .px_3()
        .py_2()
        .rounded_lg()
        .bg(rgb(background))
        .text_color(rgb(foreground))
        .cursor_pointer()
        .hover(|style| style.bg(rgb(0x222c34)))
        .on_click(on_click)
        .child(label)
}

pub(crate) fn section_label(label: &'static str) -> impl IntoElement {
    div()
        .px_2()
        .text_xs()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(rgb(0x687785))
        .child(label)
}
