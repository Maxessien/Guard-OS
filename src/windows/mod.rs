pub mod audio;
pub mod notification;

mod call_monitor;
mod clipboard;
mod network;

use std::sync::{Arc, RwLock};

use crate::shared::{config::AppConfig, debugging::Debugger, utils::log_error};

pub async fn windows_main() {
    let configs = Arc::new(RwLock::new(AppConfig::default()));
    let default_config = AppConfig::default();
    let debugger = Arc::new(RwLock::new(Debugger::default()));

    let api_key = match call_monitor::load_modulate_api_key() {
        Ok(key) => key,
        Err(error) => {
            log_error(
                match &configs.read() {
                    Ok(value) => value,
                    Err(_) => &default_config,
                },
                &debugger,
                format!("Failed to load Modulate API key: {error}"),
            );
            return;
        }
    };

    network::run(configs, debugger, api_key).await;
}
