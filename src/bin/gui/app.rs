use gpui::{
    App, AppContext, Application, Bounds, Context, FontWeight, IntoElement, ParentElement, Render,
    Styled, Window, WindowBounds, WindowOptions, div, px, rgb, size,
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
}

impl Render for GuardOsUi {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page_content = match self.page {
            Page::Overview => pages::overview::render().into_any_element(),
            Page::Configuration => pages::configuration::render().into_any_element(),
            Page::Flags => pages::flags::render().into_any_element(),
            Page::Logs => pages::logs::render().into_any_element(),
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
                            .child(status_dot(GREEN))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child("Agent online"),
                            ),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(MUTED))
                            .child("Preview mode · sample data only"),
                    ),
            )
    }

    fn render_header(&self) -> impl IntoElement {
        let (title, subtitle) = match self.page {
            Page::Overview => (
                "Overview",
                "Security activity and agent health at a glance.",
            ),
            Page::Configuration => ("Configuration", "A read-only preview of app settings."),
            Page::Flags => (
                "Threat flags",
                "Sample detections raised by monitored surfaces.",
            ),
            Page::Logs => ("Event logs", "Recent sample events from the local agent."),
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
                    .child(status_dot(BLUE))
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(MUTED))
                            .child("UI DEMO · NOT CONNECTED"),
                    ),
            )
    }
}

pub(crate) fn run() {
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
                })
            },
        )
        .unwrap();
        cx.activate(true);
    });
}
