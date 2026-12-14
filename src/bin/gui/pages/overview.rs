use gpui::{IntoElement, ParentElement, Styled, div, px, rgb};

use crate::{
    components::{activity_row, panel_heading, stat_card, status_line},
    theme::{AMBER, BLUE, BORDER, GREEN, PANEL},
};

pub(crate) fn render() -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_6()
        .child(
            div()
                .flex()
                .gap_4()
                .child(stat_card(
                    "MONITORS",
                    "3 / 3",
                    "All sample monitors enabled",
                    GREEN,
                ))
                .child(stat_card(
                    "FLAGS TODAY",
                    "12",
                    "2 marked high priority",
                    AMBER,
                ))
                .child(stat_card("EVENTS", "248", "Across the last 24 hours", BLUE)),
        )
        .child(
            div()
                .flex()
                .gap_4()
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap_4()
                        .p_5()
                        .rounded_xl()
                        .bg(rgb(PANEL))
                        .border_1()
                        .border_color(rgb(BORDER))
                        .child(panel_heading("Recent activity", "Latest events · sample"))
                        .child(activity_row(
                            "09:42:18",
                            "Suspicious URL flagged",
                            "browser-redirect.example",
                            "HIGH",
                            AMBER,
                        ))
                        .child(activity_row(
                            "09:37:02",
                            "Clipboard monitor active",
                            "Monitor heartbeat received",
                            "INFO",
                            BLUE,
                        ))
                        .child(activity_row(
                            "09:31:46",
                            "DNS query inspected",
                            "updates.example.net",
                            "INFO",
                            BLUE,
                        )),
                )
                .child(
                    div()
                        .w(px(270.0))
                        .flex()
                        .flex_col()
                        .gap_4()
                        .p_5()
                        .rounded_xl()
                        .bg(rgb(PANEL))
                        .border_1()
                        .border_color(rgb(BORDER))
                        .child(panel_heading("System status", "Demo snapshot"))
                        .child(status_line("Network monitor", "Running", GREEN))
                        .child(status_line("Clipboard monitor", "Running", GREEN))
                        .child(status_line("Audio monitor", "Paused", AMBER))
                        .child(status_line("Last refresh", "Just now", BLUE)),
                ),
        )
}
