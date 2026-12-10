use std::{fs::File, io::{BufReader, Error}, path::PathBuf};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
struct LogData {
    cause: String,
    file: String,
    line: String,
    col: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct Logs {
    errors: Vec<LogData>,
    infos: Vec<LogData>,
    warnings: Vec<LogData>,
}

#[derive(Clone, Serialize, Deserialize)]
enum Audiostate {
    Recording,
    Compressing,
    Auditing,
    Idle,
}

#[derive(Clone, Serialize, Deserialize)]
enum FlagType {
    Audio,
    Url(String),
}

#[derive(Clone, Serialize, Deserialize)]
struct Flag {
    flag_type: FlagType,
    date: usize,
}

#[derive(Clone, Serialize, Deserialize)]
struct Debugger {
    audio_state: Audiostate,
    network_packets_state: u8,
    logs: Logs,
    flags: Vec<Flag>,
}

impl Default for Debugger {
    fn default() -> Self {
        Debugger {
            audio_state: Audiostate::Idle,
            network_packets_state: 0,
            logs: Logs {
                errors: Vec::new(),
                infos: Vec::new(),
                warnings: Vec::new(),
            },
            flags: Vec::new(),
        }
    }
}

impl Debugger {
    fn load(&self, value: &str) -> Result<Self, Error> {
        let path = PathBuf::from(value);
        if !path.exists() {return Ok(self::Debugger::default());}
        
        let file = File::open(path)?;
        let rdr = BufReader::new(file);
        let parsed = serde_json::from_reader::<_, Debugger>(rdr)?;

        Ok(parsed)
    }

    fn save() {
        
    }
}