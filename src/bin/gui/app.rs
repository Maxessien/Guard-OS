use gpui::{
    App, AppContext, Application, Bounds, Context, FontWeight, IntoElement, ParentElement, Render,
    Styled, Window, WindowBounds, WindowOptions, div, px, rgb, size,
};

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

struct GuardOsUi {
    page: Page,
    config: Option<AppConfig>,
    flags: Option<Vec<Flag>>,
    logs: Option<Vec<Logs>>,
    connection_error: Option<String>,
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
            Page::Configuration => {
                pages::configuration::render(self.config.as_ref()).into_any_element()
            }
            Page::Flags => pages::flags::render(self.flags.as_deref()).into_any_element(),
            Page::Logs => pages::logs::render(self.logs.as_deref()).into_any_element(),
        };

        div()
            .size_full()
            .flex()
            .bg(rgb(BACKGROUND))
            .text_color(rgb(TEXT))
            .child(self.render_sidebar(cx))
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .flex_col()
                    .p_8()
                    .gap_6()
                    .child(self.render_header())
                    .child(page_content),
            )
    }
}

impl GuardOsUi {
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

    fn render_header(&self) -> impl IntoElement {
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
            )
    }
}

pub(crate) fn run() {
    let (connection, connection_error) = match Ipcstream::connect() {
        Ok(mut stream) => {
            let config = request_data::<AppConfig>(&mut stream, Request::GetAppConfig);
            let flags = request_data::<Vec<Flag>>(&mut stream, Request::GetFlags);
            let logs = request_data::<Vec<Logs>>(&mut stream, Request::GetLogs);
            (Some((config, flags, logs)), None)
        }
        Err(error) => (None, Some(format!("Agent connection failed: {error}"))),
    };
    let (config, flags, logs) = connection.unwrap_or((None, None, None));

    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1240.0), px(820.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| {
                cx.new(|_| GuardOsUi {
                    page: Page::Overview,
                    config,
                    flags,
                    logs,
                    connection_error,
                })
            },
        )
        .unwrap();
        cx.activate(true);
    });
}

fn request_data<T: for<'de> serde::Deserialize<'de>>(
    stream: &mut Ipcstream,
    request: Request,
) -> Option<T> {
    let mut buffer = String::new();
    let response: Response<T> = stream.make_req(request, &mut buffer);
    if response.success { response.data } else { None }
}
