use win32_notif::{
    notification::visual::{text::HintStyle, Text},
    notifier::ToastsNotifier,
    NotificationBuilder,
};

#[cfg(debug_assertions)]
const APP_ID: &str = "Microsoft.Windows.Explorer";
#[cfg(not(debug_assertions))]
const APP_ID: &str = "Guard-OS";

pub fn notify_prediction_block(url: &str, score: f32) -> Result<(), Box<dyn std::error::Error>> {
    let notifier = ToastsNotifier::new(Some(APP_ID))?;

    let notification = NotificationBuilder::new()
        .visual(
            Text::create(0, "Suspicious link detected")
                .with_style(HintStyle::Title)
                .with_wrap(true),
        )
        .visual(
            Text::create(1, &format!("Link: {url}"))
                .with_style(HintStyle::Body)
                .with_wrap(true),
        )
        .visual(
            Text::create(
                2,
                &format!(
                    "Guard-OS detected you want to access this link. Risk score: {:.0}%.",
                    score * 100.0
                ),
            )
            .with_style(HintStyle::CaptionSubtle)
            .with_wrap(true),
        )
        .build(1, &notifier, "clipboard-threat", "guard-os")?;

    notification.show()?;
    Ok(())
}
