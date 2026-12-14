use std::{
    fs::File,
    io::{BufReader, BufWriter, Error, Write},
    path::Path,
};

use serde::{Deserialize, Serialize};

use crate::shared::utils::{ALL_BEHAVIOR, resolve_resource_path};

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

    pub fn validate(&self) -> bool {
        self.has_valid_batch_sizes()
            && self.has_valid_network_settings()
            && self.has_valid_audio_settings()
            && self.has_valid_domain_list()
            && self.has_valid_resource_paths()
    }

    fn has_valid_batch_sizes(&self) -> bool {
        const MIN_BATCH_SIZE: u32 = 1_000;

        self.batch_max_logs >= MIN_BATCH_SIZE && self.batch_max_flags >= MIN_BATCH_SIZE
    }

    fn has_valid_network_settings(&self) -> bool {
        !self.network_filter.trim().is_empty()
            && self.url_threat_threshold <= 100
            && self.audit_dns_ports.iter().all(|port| *port != 0)
    }

    fn has_valid_audio_settings(&self) -> bool {
        self.default_recording_interval > 0
            && self.debugger_save_cooldown > 0
            && self
                .audio_threat_behaviors
                .iter()
                .all(|behavior| ALL_BEHAVIOR.contains(&behavior.as_str()))
    }

    fn has_valid_domain_list(&self) -> bool {
        self.ignore_domains.iter().all(|domain| {
            !domain.is_empty() && domain.trim() == domain && url::Host::parse(domain).is_ok()
        })
    }

    fn has_valid_resource_paths(&self) -> bool {
        [
            &self.resources_dir.logs,
            &self.resources_dir.flags,
            &self.resources_dir.compressed_audios,
            &self.resources_dir.recordings,
        ]
        .iter()
        .all(|path| !path.trim().is_empty() && !Path::new(path).as_os_str().is_empty())
    }

    pub fn init() -> Self {
        match Self::load() {
            Ok(v) => v,
            Err(_) => AppConfig::default(),
        }
    }

    pub fn save(&self) -> Result<(), Error> {
        let path = resolve_resource_path("configs.json")?;
        let file = File::create(path)?;

        let mut writer = BufWriter::new(file);
        serde_json::to_writer(&mut writer, &self)?;

        writer.flush()?;

        Ok(())
    }
}
