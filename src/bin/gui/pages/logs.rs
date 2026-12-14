use gpui::{IntoElement, ParentElement, Styled, div, rgb};

use crate::{
    components::{log_row, notice, table_header},
    theme::{AMBER, BORDER, PANEL},
};

pub(crate) fn render() -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_5()
        .child(notice(
            "Sample event stream",
            "Log entries are static preview content. This screen does not access log files.",
        ))
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .p_5()
                .rounded_xl()
                .bg(rgb(PANEL))
                .border_1()
                .border_color(rgb(BORDER))
                .child(table_header(&["TIME", "LEVEL", "EVENT", "SOURCE"]))
                .child(log_row(
                    "09:42:18",
                    "WARN",
                    AMBER,
                    "Suspicious URL passed threshold",
                    "network",
                ))
                .child(log_row(
                    "09:37:02",
                    "INFO",
                    0x70a7ff,
                    "Clipboard monitor heartbeat",
                    "clipboard",
                ))
                .child(log_row(
                    "09:31:46",
                    "INFO",
                    0x70a7ff,
                    "DNS request inspected",
                    "network",
                ))
                .child(log_row(
                    "09:25:10",
                    "ERROR",
                    0xf07878,
                    "Audio device unavailable",
                    "audio",
                )),
        )
}
