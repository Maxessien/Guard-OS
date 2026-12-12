use std::{
    env::{self, VarError},
    path::PathBuf,
    sync::{Arc, RwLock},
    time::Duration,
};

use tokio::{fs, sync::RwLock as AsyncRwLock};

use crate::shared::{
    audio::check_audio,
    config::AppConfig,
    debugging::{Audiostate, Debugger},
    models::{ModulateReqConfig, SttConfig},
    utils::{self, log_error},
};

pub fn load_modulate_api_key() -> Result<String, String> {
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

pub struct CallMonitor {
    recording_active: Arc<AsyncRwLock<bool>>,
}

impl CallMonitor {
    pub fn new() -> Self {
        Self {
            recording_active: Arc::new(AsyncRwLock::new(false)),
        }
    }

    pub async fn start_if_idle(
        &self,
        api_key: String,
        debugger: Arc<RwLock<Debugger>>,
        configs: Arc<RwLock<AppConfig>>,
    ) {
        let mut active = self.recording_active.write().await;
        if *active {
            return;
        }
        *active = true;
        drop(active);

        let recording_active = self.recording_active.clone();
        tokio::spawn(async move {
            let default_config = AppConfig::default();
            let config = match configs.read() {
                Ok(value) => value.clone(),
                Err(_) => default_config.clone(),
            };
            let result: Result<(), String> = async {
                if !super::audio::is_audio_devices_active(Duration::from_secs(
                    config.default_is_audio_active_wait_time,
                ))
                .await?
                {
                    return Ok(());
                }

                debugger
                    .write()
                    .expect("debugger lock poisoned")
                    .audio_state = Audiostate::Recording;
                let path = super::audio::record_audio(
                    Duration::from_secs(config.default_recording_interval),
                    utils::resolve_resource_path(&config.resources_dir.recordings)
                        .map_err(|error| error.to_string())?,
                )
                .await?;
                debugger
                    .write()
                    .expect("debugger lock poisoned")
                    .audio_state = Audiostate::Compressing;
                let compressed_path = super::audio::compress_audio(
                    path.clone(),
                    utils::resolve_resource_path(&config.resources_dir.compressed_audios)
                        .map_err(|error| error.to_string())?,
                );
                debugger
                    .write()
                    .expect("debugger lock poisoned")
                    .audio_state = Audiostate::Auditing;
                let behaviors = config
                    .audio_threat_behaviors
                    .iter()
                    .map(String::as_str)
                    .collect::<Vec<_>>();
                let request = check_audio(
                    api_key,
                    compressed_path.to_string_lossy().into_owned(),
                    ModulateReqConfig {
                        behaviors: &behaviors,
                        produce_summary: true,
                        stt: SttConfig {
                            emotion_signal: true,
                            speaker_diarization: false,
                        },
                    },
                )
                .await;
                debugger
                    .write()
                    .expect("debugger lock poisoned")
                    .audio_state = Audiostate::Idle;

                if let Err(error) = fs::remove_file(&path).await {
                    log_error(
                        match &configs.read() {
                            Ok(value) => value,
                            Err(_) => &default_config,
                        },
                        &debugger,
                        format!("Error deleting local file recording: {error}"),
                    );
                }

                if let Err(error) = fs::remove_file(&compressed_path).await {
                    log_error(
                        match &configs.read() {
                            Ok(value) => value,
                            Err(_) => &default_config,
                        },
                        &debugger,
                        format!("Error deleting local file recording: {error}"),
                    );
                }

                let response = request?;
                if let Err(error) = super::notification::notify_audio_fraud(&response.behaviors) {
                    log_error(
                        match &configs.read() {
                            Ok(value) => value,
                            Err(_) => &default_config,
                        },
                        &debugger,
                        format!("Failed to show audio fraud notification: {error}"),
                    );
                }
                Ok(())
            }
            .await;

            if let Err(error) = result {
                log_error(
                    match &configs.read() {
                        Ok(value) => value,
                        Err(_) => &default_config,
                    },
                    &debugger,
                    format!("Audio processing failed: {error}"),
                );
            }

            *recording_active.write().await = false;
        });
    }
}
