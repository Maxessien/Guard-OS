use gpui::{
    App, AppContext, Application, Bounds, Context, FocusHandle, Focusable, FontWeight,
    InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Render,
    StatefulInteractiveElement, Styled, Timer, Window, WindowBounds, WindowOptions, div, px, rgb,
    size,
};
use std::collections::HashMap;
use std::time::Duration;

use crate::shared::{
    config::AppConfig,
    debugging::{Flag, Logs},
    ipc::{Ipcstream, Request, Response},
};

use crate::{
    components::{nav_item, section_label, status_dot},
    pages,
    theme::{BACKGROUND, BLUE, BORDER, GREEN, MUTED, PANEL, SIDEBAR, TEXT},
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Overview,
    Configuration,
    Flags,
    Logs,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum ConfigField {
    BatchMaxLogs,
    BatchMaxFlags,
    NetworkFilter,
    AudioWaitTime,
    RecordingInterval,
    NetworkNotifThrottle,
    UrlThreatThreshold,
    AuditDnsPorts,
    AudioThreatBehaviors,
    IgnoreDomains,
    LogsPath,
    FlagsPath,
    CompressedAudioPath,
    RecordingsPath,
    CallsEnabled,
    NetworkTrafficEnabled,
    ClipboardMonitoringEnabled,
    DebuggerSaveCooldown,
}

struct GuardOsUi {
    page: Page,
    config: Option<AppConfig>,
    draft_config: Option<AppConfig>,
    flags: Option<Vec<Flag>>,
    logs: Option<Vec<Logs>>,
    ipc: Option<Ipcstream>,
    connection_error: Option<String>,
    focus_handle: FocusHandle,
    edit_field: Option<ConfigField>,
    edit_buffer: String,
    edit_cursor: usize,
    config_status: Option<String>,
    config_errors: HashMap<ConfigField, String>,
    editing_config: bool,
}

impl Render for GuardOsUi {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page_content = match self.page {
            Page::Overview => pages::overview::render(
                self.config.as_ref(),
                self.flags.as_deref(),
                self.logs.as_deref(),
            )
            .into_any_element(),
            Page::Configuration => self.render_configuration(cx).into_any_element(),
            Page::Flags => pages::flags::render(self.flags.as_deref()).into_any_element(),
            Page::Logs => pages::logs::render(self.logs.as_deref()).into_any_element(),
        };
        let mut page_scroll = div()
            .id("page-scroll")
            .flex_1()
            .pr_8()
            .overflow_y_scroll()
            .child(page_content);
        page_scroll.style().min_size.width = Some(px(0.0).into());

        let mut main_content = div()
            .flex_1()
            .h_full()
            .flex()
            .flex_col()
            .p_8()
            .gap_6()
            .child(self.render_header(cx))
            .child(page_scroll);
        main_content.style().min_size.width = Some(px(0.0).into());

        div()
            .size_full()
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_config_key_down))
            .flex()
            .bg(rgb(BACKGROUND))
            .text_color(rgb(TEXT))
            .child(self.render_sidebar(cx))
            .child(main_content)
    }
}

impl Focusable for GuardOsUi {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl GuardOsUi {
    fn render_configuration(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(config) = self.config.as_ref() else {
            return div()
                .flex()
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(MUTED))
                        .child("Configuration is unavailable until the agent is connected."),
                )
                .into_any_element();
        };
        if !self.editing_config {
            return self.render_config_summary(config, cx).into_any_element();
        }
        if self.draft_config.is_none() {
            return div().into_any_element();
        }
        let status = self.config_status.clone().unwrap_or_else(|| {
            "Update the fields below, then validate and save your changes.".to_string()
        });

        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(div().text_sm().text_color(rgb(MUTED)).child(status))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .p_4()
                            .rounded_xl()
                            .bg(rgb(PANEL))
                            .border_1()
                            .border_color(rgb(BORDER))
                            .child(div().font_weight(FontWeight::SEMIBOLD).child("Detection"))
                            .child(self.config_field_row(
                                ConfigField::NetworkFilter,
                                "Network filter",
                                cx,
                            ))
                            .child(self.config_field_row(
                                ConfigField::UrlThreatThreshold,
                                "URL threat threshold",
                                cx,
                            ))
                            .child(self.config_field_row(
                                ConfigField::AuditDnsPorts,
                                "DNS audit ports",
                                cx,
                            ))
                            .child(self.config_field_row(
                                ConfigField::NetworkNotifThrottle,
                                "Network notification throttle (seconds)",
                                cx,
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .p_4()
                            .rounded_xl()
                            .bg(rgb(PANEL))
                            .border_1()
                            .border_color(rgb(BORDER))
                            .child(div().font_weight(FontWeight::SEMIBOLD).child("Monitoring"))
                            .child(self.config_field_row(
                                ConfigField::NetworkTrafficEnabled,
                                "Network traffic",
                                cx,
                            ))
                            .child(self.config_field_row(
                                ConfigField::ClipboardMonitoringEnabled,
                                "Clipboard monitoring",
                                cx,
                            ))
                            .child(self.config_field_row(
                                ConfigField::CallsEnabled,
                                "Call monitoring",
                                cx,
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .p_4()
                            .rounded_xl()
                            .bg(rgb(PANEL))
                            .border_1()
                            .border_color(rgb(BORDER))
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Capture & batching"),
                            )
                            .child(self.config_field_row(
                                ConfigField::BatchMaxLogs,
                                "Max logs per batch",
                                cx,
                            ))
                            .child(self.config_field_row(
                                ConfigField::BatchMaxFlags,
                                "Max flags per batch",
                                cx,
                            ))
                            .child(self.config_field_row(
                                ConfigField::RecordingInterval,
                                "Recording interval (seconds)",
                                cx,
                            ))
                            .child(self.config_field_row(
                                ConfigField::AudioWaitTime,
                                "Audio wait time (seconds)",
                                cx,
                            ))
                            .child(self.config_field_row(
                                ConfigField::DebuggerSaveCooldown,
                                "Debugger save cooldown (seconds)",
                                cx,
                            ))
                            .child(self.config_field_row(
                                ConfigField::AudioThreatBehaviors,
                                "Audio threat behaviors (comma-separated)",
                                cx,
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .p_4()
                            .rounded_xl()
                            .bg(rgb(PANEL))
                            .border_1()
                            .border_color(rgb(BORDER))
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Resource locations"),
                            )
                            .child(self.config_field_row(
                                ConfigField::LogsPath,
                                "Logs",
                                cx,
                            ))
                            .child(self.config_field_row(
                                ConfigField::FlagsPath,
                                "Flags",
                                cx,
                            ))
                            .child(self.config_field_row(
                                ConfigField::CompressedAudioPath,
                                "Compressed audio",
                                cx,
                            ))
                            .child(self.config_field_row(
                                ConfigField::RecordingsPath,
                                "Recordings",
                                cx,
                            ))
                            .child(self.config_field_row(
                                ConfigField::IgnoreDomains,
                                "Ignored domains (comma-separated)",
                                cx,
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_3()
                    .child(
                        div()
                            .id("config-cancel")
                            .px_4()
                            .py_2()
                            .rounded_lg()
                            .bg(rgb(PANEL))
                            .text_color(rgb(MUTED))
                            .cursor_pointer()
                            .on_click(cx.listener(|ui, _, _, cx| {
                                ui.cancel_config_edit();
                                cx.notify();
                            }))
                            .child("Cancel"),
                    )
                    .child(
                        div()
                            .id("config-save")
                            .px_4()
                            .py_2()
                            .rounded_lg()
                            .bg(rgb(0x244b45))
                            .text_color(rgb(GREEN))
                            .cursor_pointer()
                            .on_click(cx.listener(|ui, _, _, cx| ui.save_config(cx)))
                            .child("Validate & save"),
                    ),
            )
            .into_any_element()
    }

    fn render_config_summary(
        &self,
        config: &AppConfig,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(MUTED))
                            .child("Current settings received from the local agent."),
                    )
                    .child(
                        div()
                            .id("config-edit")
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_4()
                            .py_2()
                            .rounded_lg()
                            .bg(rgb(0x244b45))
                            .text_color(rgb(GREEN))
                            .cursor_pointer()
                            .on_click(cx.listener(|ui, _, _, cx| {
                                ui.start_config_edit();
                                cx.notify();
                            }))
                            .child("✎")
                            .child("Edit configuration"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(self.config_summary_group(
                        "Detection",
                        config,
                        &[
                            (ConfigField::NetworkFilter, "Network filter"),
                            (ConfigField::UrlThreatThreshold, "URL threat threshold"),
                            (ConfigField::AuditDnsPorts, "DNS audit ports"),
                            (
                                ConfigField::NetworkNotifThrottle,
                                "Network notification throttle",
                            ),
                        ],
                    ))
                    .child(self.config_summary_group(
                        "Monitoring",
                        config,
                        &[
                            (ConfigField::NetworkTrafficEnabled, "Network traffic"),
                            (
                                ConfigField::ClipboardMonitoringEnabled,
                                "Clipboard monitoring",
                            ),
                            (ConfigField::CallsEnabled, "Call monitoring"),
                        ],
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(self.config_summary_group(
                        "Capture & batching",
                        config,
                        &[
                            (ConfigField::BatchMaxLogs, "Max logs per batch"),
                            (ConfigField::BatchMaxFlags, "Max flags per batch"),
                            (ConfigField::RecordingInterval, "Recording interval"),
                            (ConfigField::AudioWaitTime, "Audio wait time"),
                            (
                                ConfigField::DebuggerSaveCooldown,
                                "Debugger save cooldown",
                            ),
                            (
                                ConfigField::AudioThreatBehaviors,
                                "Audio threat behaviors",
                            ),
                        ],
                    ))
                    .child(self.config_summary_group(
                        "Resource locations",
                        config,
                        &[
                            (ConfigField::LogsPath, "Logs"),
                            (ConfigField::FlagsPath, "Flags"),
                            (ConfigField::CompressedAudioPath, "Compressed audio"),
                            (ConfigField::RecordingsPath, "Recordings"),
                            (ConfigField::IgnoreDomains, "Ignored domains"),
                        ],
                    )),
            )
    }

    fn config_summary_group(
        &self,
        title: &'static str,
        config: &AppConfig,
        fields: &[(ConfigField, &'static str)],
    ) -> impl IntoElement {
        let mut group = div()
            .flex()
            .flex_col()
            .gap_2()
            .p_4()
            .rounded_xl()
            .bg(rgb(PANEL))
            .border_1()
            .border_color(rgb(BORDER))
            .child(div().font_weight(FontWeight::SEMIBOLD).child(title));
        for (field, label) in fields {
            group = group.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .py_1()
                    .child(div().text_sm().text_color(rgb(MUTED)).child(*label))
                    .child(
                        div()
                            .text_sm()
                            .child(config_field_value(config, *field)),
                    ),
            );
        }
        group
    }

    fn config_field_row(
        &self,
        field: ConfigField,
        label: &'static str,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let Some(config) = self.draft_config.as_ref() else {
            return div().into_any_element();
        };
        if field == ConfigField::AudioThreatBehaviors {
            let mut row = div().flex().flex_col().gap_1();
            for (index, behavior) in crate::shared::utils::ALL_BEHAVIOR.iter().enumerate() {
                let behavior = *behavior;
                let enabled = config
                    .audio_threat_behaviors
                    .iter()
                    .any(|selected| selected == behavior);
                row = row.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .py_1()
                        .child(
                            div()
                                .text_sm()
                                .child(audio_behavior_label(behavior)),
                        )
                        .child(
                            div()
                                .id(("config-audio-behavior", index))
                                .flex()
                                .items_center()
                                .gap_2()
                                .px_3()
                                .py_2()
                                .rounded_lg()
                                .bg(rgb(BACKGROUND))
                                .cursor_pointer()
                                .on_click(cx.listener(move |ui, _, _, cx| {
                                    ui.toggle_audio_behavior(behavior);
                                    cx.notify();
                                }))
                                .child(if enabled { "☑" } else { "☐" })
                                .child(if enabled { "Enabled" } else { "Disabled" }),
                        ),
                );
            }
            if let Some(error) = self.config_errors.get(&field) {
                row = row.child(
                    div()
                        .text_xs()
                        .text_color(rgb(0xf07878))
                        .child(error.clone()),
                );
            }
            return row.into_any_element();
        }
        if is_boolean_field(field) {
            let checked = config_field_value(config, field) == "true";
            let error = self.config_errors.get(&field).cloned();
            let mut row = div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(div().text_sm().child(label))
                        .child(
                            div()
                                .id(config_field_id(field))
                                .flex()
                                .items_center()
                                .gap_2()
                                .px_3()
                                .py_2()
                                .rounded_lg()
                                .bg(rgb(BACKGROUND))
                                .cursor_pointer()
                                .on_click(cx.listener(move |ui, _, _, cx| {
                                    ui.toggle_config_field(field);
                                    cx.notify();
                                }))
                                .child(if checked { "☑" } else { "☐" })
                                .child(if checked { "Enabled" } else { "Disabled" }),
                        ),
                );
            if let Some(error) = error {
                row = row.child(
                    div()
                        .text_xs()
                        .text_color(rgb(0xf07878))
                        .child(error),
                );
            }
            return row.into_any_element();
        }

        let editing = self.edit_field == Some(field);
        let value = if editing {
            insert_cursor(&self.edit_buffer, self.edit_cursor)
        } else {
            config_field_value(config, field)
        };
        let error = self.config_errors.get(&field).cloned();
        let input = div()
            .id(config_field_id(field))
            .flex_1()
            .px_3()
            .py_2()
            .rounded_lg()
            .bg(rgb(BACKGROUND))
            .border_1()
            .border_color(rgb(if error.is_some() {
                0xf07878
            } else if editing {
                BLUE
            } else {
                BORDER
            }))
            .text_sm()
            .text_color(rgb(TEXT))
            .cursor_pointer()
            .on_click(cx.listener(move |ui, _, window, cx| {
                if ui.edit_field == Some(field) {
                    window.focus(&ui.focus_handle);
                    return;
                }
                if !ui.commit_config_edit() {
                    cx.notify();
                    return;
                }
                if let Some(config) = ui.draft_config.as_ref() {
                    ui.edit_buffer = config_field_value(config, field);
                    ui.edit_cursor = ui.edit_buffer.chars().count();
                    ui.edit_field = Some(field);
                    ui.config_errors.remove(&field);
                    ui.config_status = None;
                    window.focus(&ui.focus_handle);
                    cx.notify();
                }
            }))
            .child(value);
        let mut row = div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().text_sm().child(label))
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(MUTED))
                            .child(config_field_type(field)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(input),
            );
        if let Some(error) = error {
            row = row.child(
                div()
                    .text_xs()
                    .text_color(rgb(0xf07878))
                    .child(error),
            );
        }
        row.into_any_element()
    }

    fn handle_config_key_down(
        &mut self,
        event: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.edit_field.is_none() {
            return;
        }

        self.config_status = None;
        if (event.keystroke.modifiers.control || event.keystroke.modifiers.platform)
            && event.keystroke.key.eq_ignore_ascii_case("a")
        {
            self.edit_buffer.clear();
            self.edit_cursor = 0;
            cx.notify();
            return;
        }
        match event.keystroke.key.as_str() {
            "enter" => {
                self.commit_config_edit();
            }
            "escape" => {
                self.edit_field = None;
                self.edit_buffer.clear();
                self.config_status = None;
            }
            "backspace" if self.edit_cursor > 0 => {
                let start = char_to_byte(&self.edit_buffer, self.edit_cursor - 1);
                let end = char_to_byte(&self.edit_buffer, self.edit_cursor);
                self.edit_buffer.replace_range(start..end, "");
                self.edit_cursor -= 1;
            }
            "delete" if self.edit_cursor < self.edit_buffer.chars().count() => {
                let start = char_to_byte(&self.edit_buffer, self.edit_cursor);
                let end = char_to_byte(&self.edit_buffer, self.edit_cursor + 1);
                self.edit_buffer.replace_range(start..end, "");
            }
            "left" if self.edit_cursor > 0 => self.edit_cursor -= 1,
            "right" if self.edit_cursor < self.edit_buffer.chars().count() => {
                self.edit_cursor += 1
            }
            "home" => self.edit_cursor = 0,
            "end" => self.edit_cursor = self.edit_buffer.chars().count(),
            _ if !event.keystroke.modifiers.control
                && !event.keystroke.modifiers.alt
                && !event.keystroke.modifiers.platform
                && !event.keystroke.modifiers.function =>
            {
                if let Some(character) = event.keystroke.key_char.as_deref() {
                    let field = self.edit_field.unwrap();
                    let allowed = if field == ConfigField::AuditDnsPorts {
                        character
                            .chars()
                            .all(|character| character.is_ascii_digit() || character == ',')
                    } else if is_numeric_field(field) {
                        character
                            .chars()
                            .all(|character| character.is_ascii_digit())
                    } else {
                        true
                    };
                    if allowed && self.edit_buffer.len() + character.len() <= 4096 {
                        let at = char_to_byte(&self.edit_buffer, self.edit_cursor);
                        self.edit_buffer.insert_str(at, character);
                        self.edit_cursor += character.chars().count();
                    }
                }
            }
            _ => {}
        }
        cx.notify();
    }

    fn commit_config_edit(&mut self) -> bool {
        let Some(field) = self.edit_field else {
            return true;
        };
        let Some(config) = self.draft_config.as_mut() else {
            return false;
        };
        match set_config_field(config, field, &self.edit_buffer) {
            Ok(()) => {
                self.edit_field = None;
                self.edit_buffer.clear();
                if let Some(error) = validate_config_field(config, field) {
                    self.config_errors.insert(field, error);
                } else {
                    self.config_errors.remove(&field);
                }
                self.config_status = None;
                true
            }
            Err(message) => {
                self.config_errors.insert(field, message);
                false
            }
        }
    }

    fn start_config_edit(&mut self) {
        self.draft_config = self.config.clone();
        self.edit_field = None;
        self.edit_buffer.clear();
        self.edit_cursor = 0;
        self.config_status = None;
        self.config_errors.clear();
        self.editing_config = true;
    }

    fn cancel_config_edit(&mut self) {
        self.draft_config = None;
        self.edit_field = None;
        self.edit_buffer.clear();
        self.edit_cursor = 0;
        self.config_status = None;
        self.config_errors.clear();
        self.editing_config = false;
    }

    fn toggle_config_field(&mut self, field: ConfigField) {
        if !self.commit_config_edit() {
            return;
        }
        let Some(config) = self.draft_config.as_mut() else {
            return;
        };
        match field {
            ConfigField::CallsEnabled => config.enabled_alerts.calls = !config.enabled_alerts.calls,
            ConfigField::NetworkTrafficEnabled => {
                config.enabled_alerts.network_traffic =
                    !config.enabled_alerts.network_traffic
            }
            ConfigField::ClipboardMonitoringEnabled => {
                config.enabled_alerts.clipboard_monitoring =
                    !config.enabled_alerts.clipboard_monitoring
            }
            _ => return,
        }
        if let Some(error) = validate_config_field(config, field) {
            self.config_errors.insert(field, error);
        } else {
            self.config_errors.remove(&field);
        }
        self.config_status = None;
    }

    fn toggle_audio_behavior(&mut self, behavior: &'static str) {
        if !self.commit_config_edit() {
            return;
        }
        let Some(config) = self.draft_config.as_mut() else {
            return;
        };
        if config
            .audio_threat_behaviors
            .iter()
            .any(|selected| selected == behavior)
        {
            config
                .audio_threat_behaviors
                .retain(|selected| selected != behavior);
        } else {
            config.audio_threat_behaviors.push(behavior.to_string());
        }
        if let Some(error) = validate_config_field(config, ConfigField::AudioThreatBehaviors) {
            self.config_errors
                .insert(ConfigField::AudioThreatBehaviors, error);
        } else {
            self.config_errors.remove(&ConfigField::AudioThreatBehaviors);
        }
        self.config_status = None;
    }

    fn save_config(&mut self, cx: &mut Context<Self>) {
        if !self.commit_config_edit() {
            cx.notify();
            return;
        }
        let Some(config) = self.draft_config.clone() else {
            self.config_status = Some("Configuration is unavailable.".to_string());
            cx.notify();
            return;
        };
        self.config_errors = validate_all_config_fields(&config);
        if !self.config_errors.is_empty() {
            self.config_status =
                Some("Fix the errors shown below before saving.".to_string());
            cx.notify();
            return;
        }
        if !config.validate() {
            self.config_status =
                Some("Configuration is invalid; review the field errors below.".to_string());
            cx.notify();
            return;
        }
        let Some(stream) = self.ipc.as_mut() else {
            self.config_status = Some("Cannot save: no connection to the agent.".to_string());
            cx.notify();
            return;
        };

        let mut response_buffer = String::new();
        let response: Response<serde_json::Value> = stream.make_req(
            Request::UpdateAppConfig(config.clone()),
            &mut response_buffer,
        );
        if response.success {
            self.config = Some(config);
            self.draft_config = None;
            self.editing_config = false;
            self.config_errors.clear();
            self.config_status = Some("Configuration saved to the agent.".to_string());
        } else {
            self.config_status =
                Some("The agent rejected the configuration update.".to_string());
        }
        cx.notify();
    }

    fn refresh_data(&mut self, cx: &mut Context<Self>) {
        if self.ipc.is_none() {
            match Ipcstream::connect() {
                Ok(stream) => self.ipc = Some(stream),
                Err(error) => {
                    self.connection_error = Some(format!("Agent connection failed: {error}"));
                    cx.notify();
                    return;
                }
            }
        }

        let (config, flags, logs) = {
            let Some(stream) = self.ipc.as_mut() else {
                self.connection_error = Some("Agent connection is unavailable.".to_string());
                cx.notify();
                return;
            };
            (
                request_data::<AppConfig>(stream, Request::GetAppConfig),
                request_data::<Vec<Flag>>(stream, Request::GetFlags),
                request_data::<Vec<Logs>>(stream, Request::GetLogs),
            )
        };

        let refreshed = config.is_some() && flags.is_some() && logs.is_some();
        if let Some(config) = config
            && !self.editing_config
        {
            self.config = Some(config);
        }
        if let Some(flags) = flags {
            self.flags = Some(flags);
        }
        if let Some(logs) = logs {
            self.logs = Some(logs);
        }

        if refreshed {
            self.connection_error = None;
        } else {
            self.connection_error =
                Some("Some data could not be refreshed from the agent.".to_string());
            self.ipc = None;
        }
        cx.notify();
    }

    fn render_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(238.0))
            .h_full()
            .flex()
            .flex_col()
            .justify_between()
            .p_5()
            .bg(rgb(SIDEBAR))
            .border_r_1()
            .border_color(rgb(BORDER))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_8()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .size(px(34.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_lg()
                                    .bg(rgb(0x244b45))
                                    .text_color(rgb(GREEN))
                                    .font_weight(FontWeight::BOLD)
                                    .child("G"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div().font_weight(FontWeight::SEMIBOLD).child("GUARD-OS"),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(MUTED))
                                            .child("LOCAL CONSOLE"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(section_label("WORKSPACE"))
                            .child(nav_item(
                                "nav-overview",
                                "Overview",
                                self.page == Page::Overview,
                                cx.listener(|ui, _, _, cx| {
                                    ui.page = Page::Overview;
                                    cx.notify();
                                }),
                            ))
                            .child(nav_item(
                                "nav-config",
                                "Configuration",
                                self.page == Page::Configuration,
                                cx.listener(|ui, _, _, cx| {
                                    ui.page = Page::Configuration;
                                    cx.notify();
                                }),
                            ))
                            .child(nav_item(
                                "nav-flags",
                                "Flags",
                                self.page == Page::Flags,
                                cx.listener(|ui, _, _, cx| {
                                    ui.page = Page::Flags;
                                    cx.notify();
                                }),
                            ))
                            .child(nav_item(
                                "nav-logs",
                                "Logs",
                                self.page == Page::Logs,
                                cx.listener(|ui, _, _, cx| {
                                    ui.page = Page::Logs;
                                    cx.notify();
                                }),
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .rounded_lg()
                    .bg(rgb(PANEL))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(status_dot(if self.connection_error.is_some() {
                                BLUE
                            } else {
                                GREEN
                            }))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(if self.connection_error.is_some() {
                                        "Agent unavailable"
                                    } else {
                                        "Agent online"
                                    }),
                            ),
                    )
                    .child(div().text_xs().text_color(rgb(MUTED)).child(
                        self.connection_error
                            .clone()
                            .unwrap_or_else(|| "Connected to the local agent".to_string()),
                    )),
            )
    }

    fn render_header(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let (title, subtitle) = match self.page {
            Page::Overview => (
                "Overview",
                "Security activity and agent health at a glance.",
            ),
            Page::Configuration => ("Configuration", "Current settings from the local agent."),
            Page::Flags => (
                "Threat flags",
                "Detections reported by monitored surfaces.",
            ),
            Page::Logs => ("Event logs", "Events reported by the local agent."),
        };
        let connection_status = if self.connection_error.is_some() {
            "AGENT NOT CONNECTED"
        } else {
            "CONNECTED TO AGENT"
        };

        div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_2xl()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .child(div().text_sm().text_color(rgb(MUTED)).child(subtitle)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .id("refresh-data")
                            .px_3()
                            .py_2()
                            .rounded_lg()
                            .bg(rgb(0x244b45))
                            .text_color(rgb(GREEN))
                            .cursor_pointer()
                            .on_click(cx.listener(|ui, _, _, cx| ui.refresh_data(cx)))
                            .child("Refresh"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_3()
                            .py_2()
                            .rounded_lg()
                            .bg(rgb(PANEL))
                            .border_1()
                            .border_color(rgb(BORDER))
                            .child(status_dot(if self.connection_error.is_some() {
                                BLUE
                            } else {
                                GREEN
                            }))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(MUTED))
                                    .child(connection_status),
                            ),
                    ),
            )
    }
}

pub(crate) fn run() {
    let (ipc, connection, connection_error) = match Ipcstream::connect() {
        Ok(mut stream) => {
            let config = request_data::<AppConfig>(&mut stream, Request::GetAppConfig);
            let flags = request_data::<Vec<Flag>>(&mut stream, Request::GetFlags);
            let logs = request_data::<Vec<Logs>>(&mut stream, Request::GetLogs);
            (Some(stream), Some((config, flags, logs)), None)
        }
        Err(error) => (
            None,
            None,
            Some(format!("Agent connection failed: {error}")),
        ),
    };
    let (config, flags, logs) = connection.unwrap_or((None, None, None));

    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1240.0), px(820.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                is_resizable: true,
                window_min_size: Some(size(px(860.0), px(600.0))),
                ..Default::default()
            },
            |_, cx| {
                cx.new(|cx| {
                    let ui = GuardOsUi {
                        page: Page::Overview,
                        config,
                        draft_config: None,
                        flags,
                        logs,
                        ipc,
                        connection_error,
                        focus_handle: cx.focus_handle(),
                        edit_field: None,
                        edit_buffer: String::new(),
                        edit_cursor: 0,
                        config_status: None,
                        config_errors: HashMap::new(),
                        editing_config: false,
                    };
                    cx.spawn(async move |this, cx| {
                        loop {
                            Timer::after(Duration::from_secs(120)).await;
                            if this
                                .update(cx, |ui: &mut GuardOsUi, cx: &mut Context<GuardOsUi>| {
                                    ui.refresh_data(cx)
                                })
                                .is_err()
                            {
                                break;
                            }
                        }
                    })
                    .detach();
                    ui
                })
            },
        )
        .unwrap();
        cx.activate(true);
    });
}

fn config_field_value(config: &AppConfig, field: ConfigField) -> String {
    match field {
        ConfigField::BatchMaxLogs => config.batch_max_logs.to_string(),
        ConfigField::BatchMaxFlags => config.batch_max_flags.to_string(),
        ConfigField::NetworkFilter => config.network_filter.clone(),
        ConfigField::AudioWaitTime => config.default_is_audio_active_wait_time.to_string(),
        ConfigField::RecordingInterval => config.default_recording_interval.to_string(),
        ConfigField::NetworkNotifThrottle => config.network_notif_throttle_secs.to_string(),
        ConfigField::UrlThreatThreshold => config.url_threat_threshold.to_string(),
        ConfigField::AuditDnsPorts => join_values(&config.audit_dns_ports),
        ConfigField::AudioThreatBehaviors => config.audio_threat_behaviors.join(", "),
        ConfigField::IgnoreDomains => config.ignore_domains.join(", "),
        ConfigField::LogsPath => config.resources_dir.logs.clone(),
        ConfigField::FlagsPath => config.resources_dir.flags.clone(),
        ConfigField::CompressedAudioPath => config.resources_dir.compressed_audios.clone(),
        ConfigField::RecordingsPath => config.resources_dir.recordings.clone(),
        ConfigField::CallsEnabled => config.enabled_alerts.calls.to_string(),
        ConfigField::NetworkTrafficEnabled => config.enabled_alerts.network_traffic.to_string(),
        ConfigField::ClipboardMonitoringEnabled => {
            config.enabled_alerts.clipboard_monitoring.to_string()
        }
        ConfigField::DebuggerSaveCooldown => config.debugger_save_cooldown.to_string(),
    }
}

fn audio_behavior_label(behavior: &str) -> String {
    let label = behavior
        .strip_prefix("preset:")
        .unwrap_or(behavior)
        .replace('_', " ");
    let mut characters = label.chars();
    match characters.next() {
        Some(first) => first.to_uppercase().collect::<String>() + characters.as_str(),
        None => label,
    }
}

fn set_config_field(
    config: &mut AppConfig,
    field: ConfigField,
    value: &str,
) -> Result<(), String> {
    let invalid = || format!("Invalid value for {}.", config_field_label(field));
    match field {
        ConfigField::BatchMaxLogs => {
            config.batch_max_logs = value.trim().parse().map_err(|_| invalid())?
        }
        ConfigField::BatchMaxFlags => {
            config.batch_max_flags = value.trim().parse().map_err(|_| invalid())?
        }
        ConfigField::NetworkFilter => config.network_filter = value.trim().to_string(),
        ConfigField::AudioWaitTime => {
            config.default_is_audio_active_wait_time = value.trim().parse().map_err(|_| invalid())?
        }
        ConfigField::RecordingInterval => {
            config.default_recording_interval = value.trim().parse().map_err(|_| invalid())?
        }
        ConfigField::NetworkNotifThrottle => {
            config.network_notif_throttle_secs = value.trim().parse().map_err(|_| invalid())?
        }
        ConfigField::UrlThreatThreshold => {
            config.url_threat_threshold = value.trim().parse().map_err(|_| invalid())?
        }
        ConfigField::AuditDnsPorts => {
            config.audit_dns_ports = parse_list(value).map_err(|_| invalid())?
        }
        ConfigField::AudioThreatBehaviors => {
            config.audio_threat_behaviors = split_list(value)
        }
        ConfigField::IgnoreDomains => config.ignore_domains = split_list(value),
        ConfigField::LogsPath => config.resources_dir.logs = value.trim().to_string(),
        ConfigField::FlagsPath => config.resources_dir.flags = value.trim().to_string(),
        ConfigField::CompressedAudioPath => {
            config.resources_dir.compressed_audios = value.trim().to_string()
        }
        ConfigField::RecordingsPath => {
            config.resources_dir.recordings = value.trim().to_string()
        }
        ConfigField::CallsEnabled => {
            config.enabled_alerts.calls = value.trim().parse().map_err(|_| invalid())?
        }
        ConfigField::NetworkTrafficEnabled => {
            config.enabled_alerts.network_traffic = value.trim().parse().map_err(|_| invalid())?
        }
        ConfigField::ClipboardMonitoringEnabled => {
            config.enabled_alerts.clipboard_monitoring =
                value.trim().parse().map_err(|_| invalid())?
        }
        ConfigField::DebuggerSaveCooldown => {
            config.debugger_save_cooldown = value.trim().parse().map_err(|_| invalid())?
        }
    }
    Ok(())
}

fn config_field_label(field: ConfigField) -> &'static str {
    match field {
        ConfigField::BatchMaxLogs => "maximum logs per batch",
        ConfigField::BatchMaxFlags => "maximum flags per batch",
        ConfigField::NetworkFilter => "network filter",
        ConfigField::AudioWaitTime => "audio wait time",
        ConfigField::RecordingInterval => "recording interval",
        ConfigField::NetworkNotifThrottle => "notification throttle",
        ConfigField::UrlThreatThreshold => "URL threat threshold",
        ConfigField::AuditDnsPorts => "DNS audit ports",
        ConfigField::AudioThreatBehaviors => "audio threat behaviors",
        ConfigField::IgnoreDomains => "ignored domains",
        ConfigField::LogsPath => "logs path",
        ConfigField::FlagsPath => "flags path",
        ConfigField::CompressedAudioPath => "compressed audio path",
        ConfigField::RecordingsPath => "recordings path",
        ConfigField::CallsEnabled => "call monitoring",
        ConfigField::NetworkTrafficEnabled => "network traffic monitoring",
        ConfigField::ClipboardMonitoringEnabled => "clipboard monitoring",
        ConfigField::DebuggerSaveCooldown => "debugger save cooldown",
    }
}

fn config_field_id(field: ConfigField) -> &'static str {
    match field {
        ConfigField::BatchMaxLogs => "config-batch-max-logs",
        ConfigField::BatchMaxFlags => "config-batch-max-flags",
        ConfigField::NetworkFilter => "config-network-filter",
        ConfigField::AudioWaitTime => "config-audio-wait-time",
        ConfigField::RecordingInterval => "config-recording-interval",
        ConfigField::NetworkNotifThrottle => "config-network-throttle",
        ConfigField::UrlThreatThreshold => "config-url-threshold",
        ConfigField::AuditDnsPorts => "config-audit-dns-ports",
        ConfigField::AudioThreatBehaviors => "config-audio-behaviors",
        ConfigField::IgnoreDomains => "config-ignore-domains",
        ConfigField::LogsPath => "config-logs-path",
        ConfigField::FlagsPath => "config-flags-path",
        ConfigField::CompressedAudioPath => "config-compressed-audio-path",
        ConfigField::RecordingsPath => "config-recordings-path",
        ConfigField::CallsEnabled => "config-calls-enabled",
        ConfigField::NetworkTrafficEnabled => "config-network-traffic-enabled",
        ConfigField::ClipboardMonitoringEnabled => "config-clipboard-monitoring-enabled",
        ConfigField::DebuggerSaveCooldown => "config-debugger-save-cooldown",
    }
}

fn config_field_type(field: ConfigField) -> &'static str {
    if is_boolean_field(field) {
        "Checkbox"
    } else if field == ConfigField::AuditDnsPorts {
        "Port list"
    } else if matches!(
        field,
        ConfigField::AudioThreatBehaviors | ConfigField::IgnoreDomains
    ) {
        "Comma-separated list"
    } else if is_numeric_field(field) {
        "Number"
    } else {
        "Text"
    }
}

fn is_numeric_field(field: ConfigField) -> bool {
    matches!(
        field,
        ConfigField::BatchMaxLogs
            | ConfigField::BatchMaxFlags
            | ConfigField::AudioWaitTime
            | ConfigField::RecordingInterval
            | ConfigField::NetworkNotifThrottle
            | ConfigField::UrlThreatThreshold
            | ConfigField::DebuggerSaveCooldown
    )
}

fn is_boolean_field(field: ConfigField) -> bool {
    matches!(
        field,
        ConfigField::CallsEnabled
            | ConfigField::NetworkTrafficEnabled
            | ConfigField::ClipboardMonitoringEnabled
    )
}

fn validate_all_config_fields(config: &AppConfig) -> HashMap<ConfigField, String> {
    let fields = [
        ConfigField::BatchMaxLogs,
        ConfigField::BatchMaxFlags,
        ConfigField::NetworkFilter,
        ConfigField::AudioWaitTime,
        ConfigField::RecordingInterval,
        ConfigField::NetworkNotifThrottle,
        ConfigField::UrlThreatThreshold,
        ConfigField::AuditDnsPorts,
        ConfigField::AudioThreatBehaviors,
        ConfigField::IgnoreDomains,
        ConfigField::LogsPath,
        ConfigField::FlagsPath,
        ConfigField::CompressedAudioPath,
        ConfigField::RecordingsPath,
        ConfigField::CallsEnabled,
        ConfigField::NetworkTrafficEnabled,
        ConfigField::ClipboardMonitoringEnabled,
        ConfigField::DebuggerSaveCooldown,
    ];
    fields
        .into_iter()
        .filter_map(|field| {
            validate_config_field(config, field).map(|message| (field, message))
        })
        .collect()
}

fn validate_config_field(config: &AppConfig, field: ConfigField) -> Option<String> {
    let error = match field {
        ConfigField::BatchMaxLogs if config.batch_max_logs < 1_000 => {
            Some("Must be at least 1,000.".to_string())
        }
        ConfigField::BatchMaxFlags if config.batch_max_flags < 1_000 => {
            Some("Must be at least 1,000.".to_string())
        }
        ConfigField::NetworkFilter if config.network_filter.trim().is_empty() => {
            Some("Network filter cannot be empty.".to_string())
        }
        ConfigField::RecordingInterval if config.default_recording_interval == 0 => {
            Some("Must be greater than zero.".to_string())
        }
        ConfigField::UrlThreatThreshold if config.url_threat_threshold > 100 => {
            Some("Must be between 0 and 100.".to_string())
        }
        ConfigField::AuditDnsPorts if config.audit_dns_ports.contains(&0) => {
            Some("Ports must be between 1 and 65,535.".to_string())
        }
        ConfigField::AudioThreatBehaviors
            if config
                .audio_threat_behaviors
                .iter()
                .any(|behavior| !crate::shared::utils::ALL_BEHAVIOR.contains(&behavior.as_str())) =>
        {
            Some("Contains an unsupported threat behavior.".to_string())
        }
        ConfigField::IgnoreDomains
            if config.ignore_domains.iter().any(|domain| {
                domain.is_empty()
                    || domain.trim() != domain
                    || url::Host::parse(domain).is_err()
            }) =>
        {
            Some("Enter valid host names, separated by commas.".to_string())
        }
        ConfigField::LogsPath if config.resources_dir.logs.trim().is_empty() => {
            Some("Path cannot be empty.".to_string())
        }
        ConfigField::FlagsPath if config.resources_dir.flags.trim().is_empty() => {
            Some("Path cannot be empty.".to_string())
        }
        ConfigField::CompressedAudioPath
            if config.resources_dir.compressed_audios.trim().is_empty() =>
        {
            Some("Path cannot be empty.".to_string())
        }
        ConfigField::RecordingsPath if config.resources_dir.recordings.trim().is_empty() => {
            Some("Path cannot be empty.".to_string())
        }
        ConfigField::DebuggerSaveCooldown if config.debugger_save_cooldown == 0 => {
            Some("Must be greater than zero.".to_string())
        }
        _ => None,
    };
    error
}

fn split_list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_string)
        .collect()
}

fn parse_list<T: std::str::FromStr>(value: &str) -> Result<Vec<T>, T::Err> {
    value
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::parse)
        .collect()
}

fn join_values<T: ToString>(values: &[T]) -> String {
    values
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

fn char_to_byte(value: &str, cursor: usize) -> usize {
    value
        .char_indices()
        .nth(cursor)
        .map(|(index, _)| index)
        .unwrap_or(value.len())
}

fn insert_cursor(value: &str, cursor: usize) -> String {
    let index = char_to_byte(value, cursor);
    format!("{}|{}", &value[..index], &value[index..])
}

fn request_data<T: for<'de> serde::Deserialize<'de>>(
    stream: &mut Ipcstream,
    request: Request,
) -> Option<T> {
    let mut buffer = String::new();
    let response: Response<T> = stream.make_req(request, &mut buffer);
    if response.success { response.data } else { None }
}
