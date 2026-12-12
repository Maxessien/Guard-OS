pub mod audio;
pub mod notification;

use std::{
    collections::{HashMap, HashSet},
    env::{self, VarError},
    path::PathBuf,
    sync::{Arc, RwLock},
    time::{Duration, Instant},
};

use clipboard_master::{CallbackResult, ClipboardHandler, Master};
use clipboard_win::get_clipboard_string;
use packet_parser::{LinkType, TransportDetails};
use phishnano::{load_default_model, predict_url_detailed};
use simple_dns::{Packet, QTYPE, TYPE};
use stun_types::message::Message;
use tokio::{fs, sync::RwLock as AsyncRwLock};
use url::Url;
use windivert::{WinDivert, prelude::WinDivertFlags};

use crate::{
    shared::{
        audio::check_audio,
        config::AppConfig,
        debugging::{Audiostate, Debugger, Flag, FlagType},
        models::{ModulateReqConfig, SttConfig},
        utils::{self, ALL_BEHAVIOR, get_epoch_secs, log_error},
    },
    windows::audio::{compress_audio, is_audio_devices_active, record_audio},
};

struct Handle {
    debugger: Arc<RwLock<Debugger>>,
    configs: Arc<RwLock<AppConfig>>,
}

impl ClipboardHandler for Handle {
    fn on_clipboard_change(&mut self) -> clipboard_master::CallbackResult {
        let def = AppConfig::default();
        if let Ok(clipboard_text) = get_clipboard_string()
            && match &self.configs.read() {
                Ok(v) => &v,
                Err(_) => &def,
            }
            .enabled_alerts
            .clipboard_monitoring
            && Url::parse(&clipboard_text).is_ok()
            && let Ok(model) = load_default_model()
        {
            let prediction = predict_url_detailed(&clipboard_text, &model);
            let domain = psl::domain_str(&clipboard_text).unwrap_or(&clipboard_text);
            if prediction.score >= 0.45 {
                let config_guard = self.configs.read();
                let config = match &config_guard {
                    Ok(value) => value,
                    Err(_) => &def,
                };
                self.debugger
                    .write()
                    .expect("debugger lock poisoned")
                    .add_flag(
                        &config,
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
                            Ok(v) => &v,
                            Err(_) => &def,
                        },
                        &self.debugger,
                        format!("Failed to show clipboard threat notification: {error}"),
                    );
                }
            }
        };
        CallbackResult::Next
    }
    fn on_clipboard_error(&mut self, _: std::io::Error) -> CallbackResult {
        CallbackResult::Next
    }
}

fn load_modulate_api_key() -> Result<String, String> {
    match env::var("MODULATE_API_KEY") {
        Ok(key) if !key.trim().is_empty() => return Ok(key),
        Ok(_) => return Err("MODULATE_API_KEY is empty".to_string()),
        Err(VarError::NotUnicode(_)) => {
            return Err("Invalid MODULATE_API_KEY environment variable".to_string());
        }
        Err(VarError::NotPresent) => {}
    }

    let local_app_data = env::var_os("LOCALAPPDATA")
        .ok_or_else(|| "LOCALAPPDATA environment variable is not present".to_string())?;
    let key_path = PathBuf::from(local_app_data)
        .join("Guard-OS")
        .join("modulate_api_key");
    let key = std::fs::read_to_string(&key_path)
        .map_err(|error| format!("Failed to read Modulate API key: {error}"))?;
    let key = key.trim().to_string();

    if key.is_empty() {
        return Err("Modulate API key file is empty".to_string());
    }

    Ok(key)
}

pub async fn windows_main() {
    let app_configs = Arc::new(RwLock::new(AppConfig::default()));
    let app_configs_default = AppConfig::default();
    let debugger = Arc::new(RwLock::new(Debugger::default()));

    let debugger_clone = debugger.clone();
    let mod_api_key = match load_modulate_api_key() {
        Ok(key) => key,
        Err(error) => {
            log_error(
                match &app_configs.read() {
                    Ok(v) => &v,
                    Err(_) => &app_configs_default,
                },
                &debugger,
                format!("Failed to load Modulate API key: {error}"),
            );
            return;
        }
    };

    let app = match WinDivert::network("outbound", 0, WinDivertFlags::new()) {
        Ok(app) => app,
        Err(error) => {
            log_error(
                match &app_configs.read() {
                    Ok(v) => &v,
                    Err(_) => &app_configs_default,
                },
                &debugger,
                error.to_string(),
            );
            return;
        }
    };
    let allow_list: HashSet<String> =
        HashSet::from_iter(utils::NON_USER_FACING_INFRA.iter().map(|v| v.to_string()));

    let mut buffer: Vec<u8> = vec![0u8; 65_535];

    let model = match load_default_model() {
        Ok(model) => model,
        Err(error) => {
            log_error(
                match &app_configs.read() {
                    Ok(v) => &v,
                    Err(_) => &app_configs_default,
                },
                &debugger,
                error.to_string(),
            );
            return;
        }
    };

    let clipboard_debugger = debugger.clone();
    let cl_configs = app_configs.clone();
    tokio::spawn(async move {
        let mut master = Master::new(Handle {
            debugger: clipboard_debugger,
            configs: cl_configs,
        })
        .expect("Handler failed");
        master.run().expect("Run failed");
    });

    let recording_active = Arc::new(AsyncRwLock::new(false));
    let mut notification_sent = HashMap::<String, Instant>::new();
    loop {
        let packet = match app.recv(Some(&mut buffer)) {
            Ok(packet) => packet,
            Err(error) => {
                log_error(
                    match &app_configs.read() {
                        Ok(v) => &v,
                        Err(_) => &app_configs_default,
                    },
                    &debugger_clone,
                    format!("Failed to receive outbound network packet: {error}"),
                );
                continue;
            }
        };

        match packet_parser::parse(LinkType::RAW, &packet.data) {
            Ok(parsed) => {
                if let Some(trans) = &parsed.transport
                    && match &app_configs.read() {
                        Ok(value) => &value,
                        Err(_) => &app_configs_default,
                    }
                    .enabled_alerts
                    .network_traffic
                    && let Some(dest) = trans.destination_port
                    && match &app_configs.read() {
                        Ok(value) => &value,
                        Err(_) => &app_configs_default,
                    }
                    .audit_dns_ports
                    .contains(&dest)
                    && let Some(pack) = trans.payload
                    && let Ok(lookup) = Packet::parse(pack)
                {
                    let url = lookup
                        .questions
                        .iter()
                        .filter(|v| {
                            v.qtype == QTYPE::TYPE(TYPE::A) || v.qtype == QTYPE::TYPE(TYPE::AAAA)
                        })
                        .map(|v| v.qname.to_string())
                        .collect::<Vec<String>>();
                    if let Some(first_url) = url.get(0) {
                        let domain = psl::domain_str(first_url).unwrap_or(first_url);
                        let suffix = psl::suffix_str(first_url).unwrap_or(first_url);
                        let prediction = predict_url_detailed(domain, &model);
                        if prediction.score >= 0.45
                            && !allow_list.contains(suffix)
                            && !allow_list.contains(domain)
                            && notification_sent.get(domain).map_or(true, |last_sent| {
                                last_sent.elapsed() > Duration::from_secs(45)
                            })
                        {
                            match notification::notify_prediction_block(
                                domain,
                                prediction.score as f32,
                            ) {
                                Err(error) => {
                                    log_error(
                                        match &app_configs.read() {
                                            Ok(v) => &v,
                                            Err(_) => &app_configs_default,
                                        },
                                        &debugger,
                                        error.to_string(),
                                    );
                                }
                                Ok(_) => {
                                    let config = app_configs.read();
                                    let mut writer =
                                        debugger_clone.write().expect("debugger lock poisoned");
                                    writer.add_flag(
                                        match &config {
                                            Ok(v) => &v,
                                            Err(_) => &app_configs_default,
                                        },
                                        Flag {
                                            date: get_epoch_secs(),
                                            flag_type: FlagType::Url(first_url.clone()),
                                        },
                                    );
                                    notification_sent.insert(domain.to_string(), Instant::now());
                                }
                            }
                        }
                    }
                }

                if let Some(trans) = parsed.transport
                    && match &app_configs.read() {
                        Ok(value) => &value,
                        Err(_) => &app_configs_default,
                    }
                    .enabled_alerts
                    .calls
                    && let Some(details) = trans.details
                {
                    match details {
                        TransportDetails::Udp(pack) => {
                            if Message::from_bytes(pack.payload).is_ok() {
                                let mut is_recording_active = recording_active.write().await;
                                if !*is_recording_active {
                                    *is_recording_active = true;
                                    drop(is_recording_active);

                                    let api_key = mod_api_key.clone();
                                    let recording_active_task = recording_active.clone();
                                    let debugger_clone = debugger_clone.clone();
                                    let configs_task = app_configs.clone();
                                    let configs_task_default = AppConfig::default();
                                    tokio::spawn(async move {
                                        let result: Result<(), String> = async {
                                            if !is_audio_devices_active(None).await? {
                                                return Ok(());
                                            }

                                            {
                                                debugger_clone
                                                    .write()
                                                    .expect("debugger lock poisoned")
                                                    .audio_state = Audiostate::Recording;
                                            };
                                            let path = record_audio(None).await?;
                                            {
                                                debugger_clone
                                                    .write()
                                                    .expect("debugger lock poisoned")
                                                    .audio_state = Audiostate::Compressing
                                            }
                                            let compressed_path = compress_audio(path.clone());
                                            {
                                                debugger_clone
                                                    .write()
                                                    .expect("debugger lock poisoned")
                                                    .audio_state = Audiostate::Auditing
                                            }
                                            let request = check_audio(
                                                api_key,
                                                compressed_path.to_string_lossy().into_owned(),
                                                ModulateReqConfig {
                                                    behaviors: &ALL_BEHAVIOR,
                                                    produce_summary: true,
                                                    stt: SttConfig {
                                                        emotion_signal: true,
                                                        speaker_diarization: false,
                                                    },
                                                },
                                            )
                                            .await;
                                            {
                                                debugger_clone
                                                    .write()
                                                    .expect("debugger lock poisoned")
                                                    .audio_state = Audiostate::Idle
                                            }

                                            if let Err(e) = fs::remove_file(&path).await {
                                                log_error(
                                                    match &configs_task.read() {
                                                        Ok(value) => value,
                                                        Err(_) => &configs_task_default,
                                                    },
                                                    &debugger_clone,
                                                    format!(
                                                        "Error deleting local file recording: {e}"
                                                    ),
                                                );
                                            }

                                            if let Err(e) = fs::remove_file(&compressed_path).await {
                                                log_error(
                                                    match &configs_task.read() {
                                                        Ok(value) => value,
                                                        Err(_) => &configs_task_default,
                                                    },
                                                    &debugger_clone,
                                                    format!(
                                                        "Error deleting local file recording: {e}"
                                                    ),
                                                );
                                            }

                                            let mod_res = request?;
                                            if let Err(error) =
                                                notification::notify_audio_fraud(&mod_res.behaviors)
                                            {
                                                log_error(
                                                    match &configs_task.read() {
                                                        Ok(value) => value,
                                                        Err(_) => &configs_task_default,
                                                    },
                                                    &debugger_clone,
                                                    format!(
                                                        "Failed to show audio fraud notification: {error}"
                                                    ),
                                                );
                                            }
                                            Ok(())
                                        }
                                        .await;

                                        if let Err(error) = result {
                                            log_error(
                                                match &configs_task.read() {
                                                    Ok(value) => value,
                                                    Err(_) => &configs_task_default,
                                                },
                                                &debugger_clone,
                                                format!("Audio processing failed: {error}"),
                                            );
                                        }

                                        *recording_active_task.write().await = false;
                                    });
                                } else {
                                    drop(is_recording_active);
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            Err(_) => {}
        };

        if let Err(error) = app.send(&packet) {
            log_error(
                match &app_configs.read() {
                    Ok(v) => &v,
                    Err(_) => &app_configs_default,
                },
                &debugger_clone,
                format!("Failed to reinject outbound network packet: {error}"),
            );
        }
    }
}
