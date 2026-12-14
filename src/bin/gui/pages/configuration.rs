use gpui::{IntoElement, ParentElement, Styled, div};

use crate::components::{config_group, notice};

pub(crate) fn render() -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_5()
        .child(notice(
            "Read-only preview",
            "These example values are hard-coded for this UI. Nothing is loaded from or saved to app configuration files.",
        ))
        .child(
            div()
                .flex()
                .gap_4()
                .child(config_group(
                    "Detection",
                    &[
                        ("Network filter", "Outbound"),
                        ("URL threat threshold", "45%"),
                        ("DNS audit ports", "53, 5353"),
                    ],
                ))
                .child(config_group(
                    "Monitoring",
                    &[
                        ("Network traffic", "Enabled"),
                        ("Clipboard monitoring", "Enabled"),
                        ("Call monitoring", "Enabled"),
                    ],
                )),
        )
        .child(
            div()
                .flex()
                .gap_4()
                .child(config_group(
                    "Capture & batching",
                    &[
                        ("Recording interval", "60 seconds"),
                        ("Audio wait time", "15 seconds"),
                        ("Max logs per batch", "100,000"),
                    ],
                ))
                .child(config_group(
                    "Resource locations",
                    &[
                        ("Logs", "logs/"),
                        ("Flags", "flags/"),
                        ("Recordings", "recordings/"),
                    ],
                )),
        )
}
