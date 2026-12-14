use gpui::{IntoElement, ParentElement, Styled, div};

use crate::components::{config_group, notice};
use crate::shared::config::AppConfig;

pub(crate) fn render(config: Option<&AppConfig>) -> impl IntoElement {
    let Some(config) = config else {
        return div()
            .flex()
            .flex_col()
            .gap_5()
            .child(notice(
                "Configuration unavailable".to_string(),
                "The agent did not return application configuration.".to_string(),
            ))
            .into_any_element();
    };

    let enabled = |value: bool| if value { "Enabled" } else { "Disabled" }.to_string();
    let detection = vec![
        ("Network filter".to_string(), config.network_filter.clone()),
        (
            "URL threat threshold".to_string(),
            format!("{}%", config.url_threat_threshold),
        ),
        (
            "DNS audit ports".to_string(),
            config
                .audit_dns_ports
                .iter()
                .map(u16::to_string)
                .collect::<Vec<_>>()
                .join(", "),
        ),
    ];
    let monitoring = vec![
        (
            "Network traffic".to_string(),
            enabled(config.enabled_alerts.network_traffic),
        ),
        (
            "Clipboard monitoring".to_string(),
            enabled(config.enabled_alerts.clipboard_monitoring),
        ),
        ("Call monitoring".to_string(), enabled(config.enabled_alerts.calls)),
    ];
    let capture = vec![
        (
            "Recording interval".to_string(),
            format!("{} seconds", config.default_recording_interval),
        ),
        (
            "Audio wait time".to_string(),
            format!("{} seconds", config.default_is_audio_active_wait_time),
        ),
        ("Max logs per batch".to_string(), config.batch_max_logs.to_string()),
        ("Max flags per batch".to_string(), config.batch_max_flags.to_string()),
    ];
    let resources = vec![
        ("Logs".to_string(), config.resources_dir.logs.clone()),
        ("Flags".to_string(), config.resources_dir.flags.clone()),
        (
            "Recordings".to_string(),
            config.resources_dir.recordings.clone(),
        ),
        (
            "Compressed audio".to_string(),
            config.resources_dir.compressed_audios.clone(),
        ),
    ];

    div()
        .flex()
        .flex_col()
        .gap_5()
        .child(
            div()
                .flex()
                .gap_4()
                .child(config_group("Detection", detection))
                .child(config_group("Monitoring", monitoring)),
        )
        .child(
            div()
                .flex()
                .gap_4()
                .child(config_group("Capture & batching", capture))
                .child(config_group("Resource locations", resources)),
        )
        .into_any_element()
}
