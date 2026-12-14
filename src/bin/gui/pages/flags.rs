use gpui::{IntoElement, ParentElement, Styled, div, rgb};

use crate::{
    components::{flag_row, notice, table_header},
    shared::debugging::{Flag, FlagType},
    theme::{BORDER, PANEL},
};

pub(crate) fn render(flags: Option<&[Flag]>) -> impl IntoElement {
    let Some(flags) = flags else {
        return div()
            .flex()
            .child(notice(
                "Flags unavailable".to_string(),
                "The agent did not return flag data.".to_string(),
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
        .child(table_header(&["TYPE", "DETECTION", "DATE (UNIX)"]));
    for flag in flags {
        let (kind, detection) = match &flag.flag_type {
            FlagType::Audio => ("Audio".to_string(), "Audio threat".to_string()),
            FlagType::Url(url) => ("URL".to_string(), url.clone()),
        };
        table = table.child(flag_row(kind, detection, flag.date.to_string()));
    }

    if flags.is_empty() {
        table = table.child(notice(
            "No flags".to_string(),
            "The agent has not reported any flags.".to_string(),
        ));
    }

    div()
        .flex()
        .flex_col()
        .gap_5()
        .child(table)
        .into_any_element()
}
