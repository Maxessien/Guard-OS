use std::{
    fs::File, io::{BufReader, BufWriter, Error, Write},
};

use serde::{Deserialize, Serialize};

use crate::shared::utils::{resolve_resource_path, ALL_BEHAVIOR};

#[derive(Clone, Serialize, Deserialize)]
pub struct ResourcesDir {
    pub logs: String,
    pub flags: String,
    pub compressed_audios: String,
    pub recordings: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct EnabledAlerts {
    pub calls: bool,
    pub network_traffic: bool,
    pub clipboard_monitoring: bool,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub batch_max_logs: u32,
    pub batch_max_flags: u32,
    pub network_filter: String,
    pub default_is_audio_active_wait_time: u64,
    pub default_recording_interval: u64,
    pub network_notif_throttle_secs: u64,
    pub url_threat_threshold: u8,
    pub audit_dns_ports: Vec<u16>,
    pub audio_threat_behaviors: Vec<String>,
    pub ignore_domains: Vec<String>,
    pub resources_dir: ResourcesDir,
    pub enabled_alerts: EnabledAlerts,
    pub debugger_save_cooldown: u64,
}

impl Default for AppConfig {
    fn default() -> Self {
        AppConfig {
            batch_max_logs: 100_000,
            batch_max_flags: 100_000,
            network_filter: "outbound".to_string(),
            default_is_audio_active_wait_time: 15,
            default_recording_interval: 60,
            network_notif_throttle_secs: 45,
            url_threat_threshold: 45,
            audit_dns_ports: vec![53, 5353],
            debugger_save_cooldown: 60,
            audio_threat_behaviors: ALL_BEHAVIOR
                .iter()
                .map(|v| v.to_string())
                .collect::<Vec<String>>(),
            ignore_domains: Vec::new(),
            resources_dir: ResourcesDir {
                logs: format!("logs"),
                flags: format!("flags"),
                compressed_audios: format!("compressed"),
                recordings: format!("recordings"),
            },
            enabled_alerts: EnabledAlerts {
                calls: true,
                network_traffic: true,
                clipboard_monitoring: true,
            },
        }
    }
}

impl AppConfig {
    fn load() -> Result<Self, Error> {
        let path = resolve_resource_path("configs.json")?;
        
        if !path.exists() {
            File::create_new(path)?;
            let default = AppConfig::default();

            default.save()?;

            Ok(default)
        } else {
            let file = File::open(path)?;
            let rdr = BufReader::new(file);
            let parsed: Self = serde_json::from_reader(rdr)?;

            Ok(parsed)
        }
    }

    pub fn init()-> Self {
        match Self::load() {
            Ok(v)=> v,
            Err(_)=> AppConfig::default()
        }
    }

    pub fn save(&self)-> Result<(), Error> {
        let path = resolve_resource_path("configs.json")?;
        let file = File::create(path)?;

        let mut writer = BufWriter::new(file);
        serde_json::to_writer(&mut writer, &self)?;

        writer.flush()?;

        Ok(())
    }
}
