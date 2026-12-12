use serde::{Deserialize, Serialize};
use uuid::Uuid;
use std::{
    fs::{File, create_dir_all}, io::{Error, Write},
};

use crate::shared::{
    config::AppConfig,
    utils::{resolve_resource_path},
};

#[derive(Clone, Serialize, Deserialize)]
pub struct LogData {
    pub cause: String,
    pub file: String,
    pub line: u32,
    pub col: u32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Logs {
    pub log_type: LogType,
    pub data: LogData,
}

#[derive(Clone, Serialize, Deserialize)]
pub enum Audiostate {
    Recording,
    Compressing,
    Auditing,
    Idle,
}

#[derive(Clone, Serialize, Deserialize)]
pub enum FlagType {
    Audio,
    Url(String),
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Flag {
    pub flag_type: FlagType,
    pub date: u64,
}

pub struct Debugger {
    pub audio_state: Audiostate,
    pub logs: Vec<Logs>,
    pub flags: Vec<Flag>,
    pub logs_file: String,
    pub flags_file: String,
}

#[derive(Clone, Deserialize, Serialize)]
pub enum LogType {
    Errors,
    Infos,
    Warnings,
}

impl Default for Audiostate {
    fn default() -> Self {
        Self::Idle
    }
}

impl Default for Debugger {
    fn default() -> Self {
        Debugger {
            audio_state: Audiostate::Idle,
            logs: Vec::with_capacity(100_000 as usize),
            flags: Vec::with_capacity(100_000 as usize),
            logs_file: format!("logs-{}.json", Uuid::new_v4().to_string()),
            flags_file: format!("flags-{}.json", Uuid::new_v4().to_string()),
        }
    }
}

impl Debugger {
    pub fn save_logs(&self, config: &AppConfig) -> Result<(), Error> {
        let path = resolve_resource_path(&config.resources_dir.logs)?;

        if !path.exists() {create_dir_all(&path)?;}

        let new_path = path.join(&self.logs_file);
        let mut file = File::create(new_path)?;
        let parsed = serde_json::to_string(&self.logs)?;

        file.write_all(parsed.as_bytes())?;
        file.flush()?;

        Ok(())
    }
    
    pub fn save_flags(&self, config: &AppConfig) -> Result<(), Error> {
        let path = resolve_resource_path(&config.resources_dir.flags)?;

        if !path.exists() {create_dir_all(&path)?;}

        let mut file = File::create(path.join(&self.flags_file))?;
        let parsed = serde_json::to_string(&self.flags)?;

        file.write_all(parsed.as_bytes())?;
        file.flush()?;

        Ok(())
    }

    pub fn add_log(&mut self, config: &AppConfig, log_type: LogType, data: LogData) {
        if self.logs.len() >= config.batch_max_logs as usize {
            let _ = self.save_logs(config);
            self.logs.clear();
            self.logs_file = format!("logs-{}.json", Uuid::new_v4().to_string())
        }

        self.logs.push(Logs { log_type, data });
    }

    pub fn add_flag(&mut self, config: &AppConfig, flag: Flag) {
        if self.flags.len() >= config.batch_max_flags as usize {
            let _ = self.save_flags(config);
            self.flags.clear();
            self.flags_file = format!("flags-{}.json", Uuid::new_v4().to_string())
        }

        self.flags.push(flag);
    }
}
