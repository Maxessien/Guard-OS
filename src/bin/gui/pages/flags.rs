use gpui::{IntoElement, ParentElement, Styled, div, rgb};

use crate::{
    components::{flag_row, notice, table_header},
    theme::{AMBER, BLUE, BORDER, GREEN, PANEL},
};

pub(crate) fn render() -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_5()
        .child(notice(
            "Sample detections",
            "The entries below are illustrative and are not read from the agent.",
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
                .child(table_header(&["TYPE", "DETECTION", "TIME", "SEVERITY"]))
                .child(flag_row(
                    "URL",
                    "browser-redirect.example",
                    "09:42:18",
                    "High",
                    AMBER,
                ))
                .child(flag_row(
                    "AUDIO",
                    "Impersonation pattern",
                    "08:16:51",
                    "Medium",
                    BLUE,
                ))
                .child(flag_row(
                    "URL",
                    "login-check.example.net",
                    "07:03:29",
                    "High",
                    AMBER,
                ))
                .child(flag_row(
                    "AUDIO",
                    "Urgency language detected",
                    "Yesterday",
                    "Low",
                    GREEN,
                )),
        )
}
