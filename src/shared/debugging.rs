use serde::{Deserialize, Serialize};
use std::{
    fs::File,
    io::{Error, Write},
    path::PathBuf,
};

use crate::shared::utils::{MAX_IN_MEM_LOG, get_epoch_timestamp};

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
            logs: Vec::with_capacity(MAX_IN_MEM_LOG as usize),
            flags: Vec::with_capacity(MAX_IN_MEM_LOG as usize),
            logs_file: format!("logs-{}.json", get_epoch_timestamp()),
            flags_file: format!("flags-{}.json", get_epoch_timestamp()),
        }
    }
}

impl Debugger {
    pub fn save_logs(&self, value: &str) -> Result<(), Error> {
        let path = PathBuf::from(value);

        let mut file = File::open(path)?;
        let parsed = serde_json::to_string(&self.logs)?;

        file.write_all(parsed.as_bytes())?;
        file.flush()?;

        Ok(())
    }

    pub fn add_log(&mut self, log_type: LogType, data: LogData) {
        if self.logs.len() >= MAX_IN_MEM_LOG as usize {
            let _ = self.save_logs(&self.logs_file);
            self.logs = Vec::with_capacity(MAX_IN_MEM_LOG as usize);
            self.logs_file = format!("logs-{}.json", get_epoch_timestamp())
        }

        self.logs.push(Logs { log_type, data });
    }
}
