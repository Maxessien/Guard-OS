use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Deserialize)]
pub struct ModulateResult {
    pub duration_ms: u64,
    pub clips: Vec<ModulateClip>,
    pub conversation_type_pick: Option<Value>,
    #[serde(default)]
    pub participant_role_picks: Vec<Value>,
    pub behaviors: Vec<ModulateBehavior>,
    pub model_version: String,
    #[serde(default)]
    pub topics: Vec<String>,
    #[serde(default)]
    pub topic_sentiments: Vec<Value>,
    pub summary: Option<String>,
    pub speakers: Option<Value>,
    pub conversation_dynamics: Option<Value>,
    pub assessments: Option<Value>,
    pub deepfake_summary: Option<Value>,
}

#[derive(Debug, Deserialize)]
pub struct ModulateClip {
    pub clip_uuid: String,
    pub text: String,
    pub start_ms: u64,
    pub duration_ms: u64,
    pub speaker_label: String,
    pub language: String,
    pub emotion: Option<String>,
    pub accent: Option<String>,
    pub deepfake_score: Option<f64>,
    pub deepfake: Option<Value>,
    pub audio_quality: Option<Value>,
}

#[derive(Debug, Deserialize)]
pub struct ModulateBehavior {
    pub behavior_uuid: String,
    pub behavior_name: String,
    pub speaker_label: Option<String>,
    pub detected: bool,
    pub confidence: Option<f64>,
    #[serde(default)]
    pub evidence_clip_uuids: Vec<String>,
    pub definitive_clip_uuid: Option<String>,
    pub reasoning: Option<String>,
    pub occurrence_index: u32,
    pub occurrence_count: u32,
    pub truncated: bool,
    pub trigger_limit: Option<u32>,
}

pub struct ModulateChecker {
    pub api_key: String,
}

#[derive(Serialize)]
pub struct SttConfig {
    pub speaker_diarization: bool,
    pub emotion_signal: bool,
}

#[derive(Serialize)]
pub struct ModulateReqConfig<'a> {
    pub behaviors: &'a [&'a str],
    pub stt: SttConfig,
    pub produce_summary: bool,
}