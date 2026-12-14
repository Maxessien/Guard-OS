pub mod audio;
pub mod notification;

mod call_monitor;
mod clipboard;
mod network;

use std::{
    sync::{Arc, RwLock},
    time::Duration,
};

use tokio::time::sleep;

use crate::shared::{config::AppConfig, debugging::Debugger, ipc::IpcListener, utils::log_error};

pub async fn windows_main() {
    let configs = Arc::new(RwLock::new(AppConfig::init()));
    let default_config = AppConfig::default();
    let debugger = Arc::new(RwLock::new(Debugger::default()));
    let listener = match IpcListener::connect() {
        Ok(ls) => Some(ls),
        Err(e) => {
            if let Ok(cf) = &configs.read() {
                log_error(cf, &debugger, e.to_string());
            }
            None
        }
    };
    
    let debugger_clone = debugger.clone();
    let configs_clone = configs.clone();

    // Run periodic saves of debugger logs and flags
    tokio::task::spawn(async move {
        let default = AppConfig::default();
        loop {
            if let Ok(db) = debugger_clone.read()
                && let Ok(cf) = configs_clone.read()
            {
                let _ = db.save_flags(&cf);
                let _ = db.save_logs(&cf);
            }

            let cooldown = match &configs_clone.read() {
                Ok(cf) => cf,
                Err(_) => &default,
            }
            .debugger_save_cooldown;

            sleep(Duration::from_secs(cooldown)).await;
        }
    });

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

    if let Some(mut listen) = listener {
        let ls_db_clone = debugger.clone();
        let ls_cf_clone = configs.clone();
    
        tokio::task::spawn_blocking(move || {
            loop {
                listen.estblish_comm(ls_db_clone.clone(), ls_cf_clone.clone());
            }
        });
    }
    
    network::run(configs, debugger, api_key).await;
}
