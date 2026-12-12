use std::sync::{Arc, RwLock};

use clipboard_master::{CallbackResult, ClipboardHandler, Master};
use clipboard_win::get_clipboard_string;
use phishnano::{load_default_model, predict_url_detailed};
use url::Url;

use crate::{
    shared::{
        config::AppConfig,
        debugging::{Debugger, Flag, FlagType},
        utils::{get_epoch_secs, log_error},
    },
    windows::notification,
};

struct Handle {
    debugger: Arc<RwLock<Debugger>>,
    configs: Arc<RwLock<AppConfig>>,
}

impl ClipboardHandler for Handle {
    fn on_clipboard_change(&mut self) -> CallbackResult {
        let default_config = AppConfig::default();
        if let Ok(clipboard_text) = get_clipboard_string()
            && match &self.configs.read() {
                Ok(value) => value,
                Err(_) => &default_config,
            }
            .enabled_alerts
            .clipboard_monitoring
            && Url::parse(&clipboard_text).is_ok()
            && let Ok(model) = load_default_model()
        {
            let prediction = predict_url_detailed(&clipboard_text, &model);
            let domain = psl::domain_str(&clipboard_text).unwrap_or(&clipboard_text);
            let config_guard = self.configs.read();
            let config = match &config_guard {
                Ok(value) => value,
                Err(_) => &default_config,
            };
            if prediction.score >= f32::from(config.url_threat_threshold) / 100.0 {
                self.debugger
                    .write()
                    .expect("debugger lock poisoned")
                    .add_flag(
                        config,
                        Flag {
                            date: get_epoch_secs(),
                            flag_type: FlagType::Url(clipboard_text.clone()),
                        },
                    );

                if let Err(error) =
                    notification::notify_prediction_block(domain, prediction.score as f32)
                {
                    log_error(
                        match &self.configs.read() {
                            Ok(value) => value,
                            Err(_) => &default_config,
                        },
                        &self.debugger,
                        format!("Failed to show clipboard threat notification: {error}"),
                    );
                }
            }
        }

        CallbackResult::Next
    }

    fn on_clipboard_error(&mut self, _: std::io::Error) -> CallbackResult {
        CallbackResult::Next
    }
}

pub fn start(debugger: Arc<RwLock<Debugger>>, configs: Arc<RwLock<AppConfig>>) {
    tokio::spawn(async move {
        let mut master = Master::new(Handle { debugger, configs }).expect("Handler failed");
        master.run().expect("Run failed");
    });
}
