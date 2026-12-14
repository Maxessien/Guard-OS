use gpui::{IntoElement, ParentElement, Styled, div, rgb};

use crate::{
    components::{log_row, notice, table_header},
    shared::debugging::{LogType, Logs},
    theme::{AMBER, BLUE, BORDER, PANEL},
};

pub(crate) fn render(logs: Option<&[Logs]>) -> impl IntoElement {
    let Some(logs) = logs else {
        return div()
            .flex()
            .child(notice(
                "Logs unavailable".to_string(),
                "The agent did not return log data.".to_string(),
            ))
            .into_any_element();
    };

    let mut table = div()
        .flex()
        .flex_col()
        .gap_1()
        .p_5()
        .rounded_xl()
        .bg(rgb(PANEL))
        .border_1()
        .border_color(rgb(BORDER))
        .child(table_header(&["LEVEL", "EVENT", "LOCATION"]));
    for log in logs.iter().rev() {
        let (level, color) = match &log.log_type {
            LogType::Errors => ("ERROR", 0xf07878),
            LogType::Infos => ("INFO", BLUE),
            LogType::Warnings => ("WARN", AMBER),
        };
        let location = format!("{}:{}:{}", log.data.file, log.data.line, log.data.col);
        table = table.child(log_row(
            level.to_string(),
            color,
            log.data.cause.clone(),
            location,
        ));
    }

    if logs.is_empty() {
        table = table.child(notice(
            "No logs".to_string(),
            "The agent has not reported any log entries.".to_string(),
        ));
    }

    div()
        .flex()
        .flex_col()
        .gap_5()
        .child(table)
        .into_any_element()
}
