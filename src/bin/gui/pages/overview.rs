use gpui::{IntoElement, ParentElement, Styled, div, px, rgb};

use crate::{
    components::{activity_row, panel_heading, stat_card, status_line},
    shared::{
        config::AppConfig,
        debugging::{LogType, Logs},
    },
    theme::{AMBER, BLUE, BORDER, GREEN, MUTED, PANEL},
};

pub(crate) fn render(
    config: Option<&AppConfig>,
    flags: Option<&[crate::shared::debugging::Flag]>,
    logs: Option<&[Logs]>,
) -> impl IntoElement {
    let enabled_monitors = config.map(|config| {
        [
            config.enabled_alerts.network_traffic,
            config.enabled_alerts.clipboard_monitoring,
            config.enabled_alerts.calls,
        ]
        .iter()
        .filter(|enabled| **enabled)
        .count()
    });
    let monitor_count = enabled_monitors
        .map(|count| format!("{count} / 3"))
        .unwrap_or_else(|| "Unavailable".to_string());
    let flag_count = flags
        .map(|items| items.len().to_string())
        .unwrap_or_else(|| "Unavailable".to_string());
    let log_count = logs
        .map(|items| items.len().to_string())
        .unwrap_or_else(|| "Unavailable".to_string());

    let mut activity_panel = div()
        .flex_1()
        .flex()
        .flex_col()
        .gap_4()
        .p_5()
        .rounded_xl()
        .bg(rgb(PANEL))
        .border_1()
        .border_color(rgb(BORDER))
        .child(panel_heading("Recent logs", "Latest entries from the agent"));
    match logs {
        Some(entries) if !entries.is_empty() => {
            for log in entries.iter().rev().take(5) {
                let (level, color) = match &log.log_type {
                    LogType::Errors => ("ERROR", 0xf07878),
                    LogType::Infos => ("INFO", BLUE),
                    LogType::Warnings => ("WARN", AMBER),
                };
                activity_panel = activity_panel.child(activity_row(
                    "-".to_string(),
                    log.data.cause.clone(),
                    format!("{}:{}:{}", log.data.file, log.data.line, log.data.col),
                    level.to_string(),
                    color,
                ));
            }
        }
        Some(_) => {
            activity_panel = activity_panel.child(
                div()
                    .text_sm()
                    .text_color(rgb(MUTED))
                    .child("The agent has not reported any log entries."),
            );
        }
        None => {
            activity_panel = activity_panel.child(
                div()
                    .text_sm()
                    .text_color(rgb(MUTED))
                    .child("Log data is unavailable."),
            );
        }
    }

    let mut status_panel = div()
        .w(px(270.0))
        .flex()
        .flex_col()
        .gap_4()
        .p_5()
        .rounded_xl()
        .bg(rgb(PANEL))
        .border_1()
        .border_color(rgb(BORDER))
        .child(panel_heading("Monitors", "Configured status"));
    if let Some(config) = config {
        for (label, enabled) in [
            ("Network traffic", config.enabled_alerts.network_traffic),
            (
                "Clipboard monitoring",
                config.enabled_alerts.clipboard_monitoring,
            ),
            ("Call monitoring", config.enabled_alerts.calls),
        ] {
            status_panel = status_panel.child(status_line(
                label.to_string(),
                if enabled { "Enabled" } else { "Disabled" }.to_string(),
                if enabled { GREEN } else { AMBER },
            ));
        }
    } else {
        status_panel = status_panel.child(
            div()
                .text_sm()
                .text_color(rgb(MUTED))
                .child("Configuration is unavailable."),
        );
    }

    div()
        .flex()
        .flex_col()
        .gap_6()
        .child(
            div()
                .flex()
                .gap_4()
                .child(stat_card(
                    "MONITORS".to_string(),
                    monitor_count,
                    "Enabled monitors from configuration".to_string(),
                    GREEN,
                ))
                .child(stat_card(
                    "FLAGS".to_string(),
                    flag_count,
                    "Flags reported by the agent".to_string(),
                    AMBER,
                ))
                .child(stat_card(
                    "LOGS".to_string(),
                    log_count,
                    "Log entries reported by the agent".to_string(),
                    BLUE,
                )),
        )
        .child(
            div()
                .flex()
                .gap_4()
                .child(activity_panel)
                .child(status_panel),
        )
}
