use win32_notif::{
    NotificationBuilder,
    notification::visual::{Text, text::HintStyle},
    notifier::ToastsNotifier,
};

use crate::models::ModulateBehavior;

#[cfg(debug_assertions)]
const APP_ID: &str = "Microsoft.Windows.Explorer";
#[cfg(not(debug_assertions))]
const APP_ID: &str = "Guard-OS";

const AUDIO_FRAUD_BEHAVIORS: &[&str] = &[
    "vishing",
    "account_impersonation",
    "return_fraud_attempt",
    "coercion_manipulation",
    "bargaining_manipulation",
    "ai_agent_manipulation",
];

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

pub fn notify_audio_fraud(
    behaviors: &[ModulateBehavior],
) -> Result<(), Box<dyn std::error::Error>> {
    let detected_behaviors: Vec<&str> = behaviors
        .iter()
        .filter(|behavior| behavior.detected && is_audio_fraud_behavior(&behavior.behavior_name))
        .map(|behavior| behavior.behavior_name.as_str())
        .collect();

    if detected_behaviors.is_empty() {
        return Ok(());
    }

    let notifier = ToastsNotifier::new(Some(APP_ID))?;
    let notification = NotificationBuilder::new()
        .visual(
            Text::create(0, "Potential audio fraud detected")
                .with_style(HintStyle::Title)
                .with_wrap(true),
        )
        .visual(
            Text::create(
                1,
                &format!("Detected behavior: {}", detected_behaviors.join(", ")),
            )
            .with_style(HintStyle::Body)
            .with_wrap(true),
        )
        .visual(
            Text::create(
                2,
                "Guard-OS detected possible vishing or social-engineering behavior.",
            )
            .with_style(HintStyle::CaptionSubtle)
            .with_wrap(true),
        )
        .build(1, &notifier, "audio-fraud", "guard-os")?;

    notification.show()?;
    Ok(())
}

fn is_audio_fraud_behavior(name: &str) -> bool {
    let normalized = name
        .trim()
        .to_ascii_lowercase()
        .trim_start_matches("preset:")
        .replace(' ', "_")
        .replace('-', "_");

    AUDIO_FRAUD_BEHAVIORS.contains(&normalized.as_str())
}

#[cfg(test)]
mod tests {
    use super::is_audio_fraud_behavior;

    #[test]
    fn identifies_audio_fraud_behaviors() {
        assert!(is_audio_fraud_behavior("Vishing"));
        assert!(is_audio_fraud_behavior("preset:account_impersonation"));
        assert!(!is_audio_fraud_behavior("complaints"));
    }
}
