use std::{collections::VecDeque, path::PathBuf, time::{Duration, Instant}};

use reqwest::{
    Client,
    header::{HeaderMap, HeaderValue},
    multipart::Form,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::{fs::File, io::AsyncWriteExt};
use uuid::Uuid;
use wasapi::{AudioClient, Direction, SampleType, StreamMode, WaveFormat, initialize_mta};

use crate::utils;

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

impl ModulateChecker {
    pub async fn check_audio<'a>(
        self,
        audio_file: String,
        config: ModulateReqConfig<'a>,
    ) -> Result<ModulateResult, String> {
        let mut headers = HeaderMap::new();
        let api_key = HeaderValue::from_str(&self.api_key)
            .map_err(|e| format!("Invalid Modulate API key header: {e}"))?;
        headers.insert("X-API-Key", api_key);

        let config_json = serde_json::to_string(&config)
            .map_err(|e| format!("Failed to serialize Modulate config: {e}"))?;

        let multipart_form = Form::new()
            .text("config", config_json)
            .file("upload_file", audio_file)
            .await
            .map_err(|e| format!("Failed to create Modulate request form: {e}"))?;

        Client::new()
            .post(utils::CHECK_URL)
            .headers(headers)
            .multipart(multipart_form)
            .send()
            .await
            .map_err(|e| format!("Modulate request failed: {e}"))?
            .error_for_status()
            .map_err(|e| format!("Modulate API returned an error: {e}"))?
            .json::<ModulateResult>()
            .await
            .map_err(|e| format!("Failed to parse Modulate response: {e}"))
    }
}

pub async fn record_audio(record_duration: Option<Duration>) -> Result<PathBuf, String> {
    if initialize_mta().is_err() {
        return Err(format!("Failed to init audio COM"));
    }

    let direction = Direction::Render;
    let duration = record_duration.unwrap_or(Duration::from_mins(5));

    let mut audio_cl = AudioClient::new_default_device_client(direction)
        .map_err(|e| format!("Error creating audio client - {}", e.to_string()))?;

    let (def_time, _) = audio_cl
        .get_device_period()
        .map_err(|e| format!("Error getting device period - {}", e.to_string()))?;

    let wavefmt = WaveFormat::new(16, 16, SampleType::Int, 44100, 2, None);

    let stream_mode = StreamMode::EventsShared {
        autoconvert: true,
        buffer_duration_hns: def_time,
    };

    audio_cl
        .initialize_client(&wavefmt, direction, stream_mode, None)
        .map_err(|e| format!("Error initializing audio client - {}", e.to_string()))?;

    let audio_capture_client = audio_cl
        .get_audiocaptureclient()
        .map_err(|e| format!("Error creating audio capture client - {}", e.to_string()))?;

    let mut audio_deque: VecDeque<u8> = VecDeque::new();

    let instant = Instant::now();

    while instant.elapsed() < duration {
        let _ = audio_capture_client.read_from_device_to_deque(&mut audio_deque).map_err(|e| {
            format!("Error reading audio device to deque - {}", e.to_string())
        })?;
    }

    let audio_file_name = Uuid::new_v4().to_string() + ".wav";
    let path = PathBuf::from("recordings").join(audio_file_name);

    let mut  file = File::create_new(&path).await.map_err(|e|{
        format!("Error creating audio file - {}", e.to_string())
    })?;

    file.write_all(audio_deque.make_contiguous()).await.map_err(|e|{
        format!("Error writing to audio file - {}", e.to_string())
    })?;

    let _ = file.flush().await;

    Ok(path)
}
