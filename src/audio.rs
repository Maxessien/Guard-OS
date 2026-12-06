use std::{collections::VecDeque, fs::File, path::PathBuf, time::{Duration, Instant}};

use reqwest::{
    Client,
    header::{HeaderMap, HeaderValue},
    multipart::Form,
};
use tokio::{fs::{create_dir_all}};
use uuid::Uuid;
use wasapi::{AudioClient, Direction, SampleType, StreamMode, WaveFormat, initialize_mta};
use wav_io::{header::WavHeader, write_to_file};

use crate::{models::{ModulateChecker, ModulateReqConfig, ModulateResult}, utils};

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
        let dir = PathBuf::from("recordings");
    
        create_dir_all(&dir).await.map_err(|e| {format!("Error creating dir: {}", e)})?;

        let path = dir.join(audio_file_name);
    
        let mut  file = File::create_new(&path).map_err(|e|{
            format!("Error creating audio file - {}", e.to_string())
        })?;

        let raw_bytes: &[u8] = audio_deque.make_contiguous();
        
        let samples: Vec<f32> = raw_bytes
            .chunks_exact(4)
            .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .collect();
    
        write_to_file(&mut file, &WavHeader::new_stereo(), &samples).map_err(|e| {
            format!("Error writing wav file: {}", e)
        })?;
    
        Ok(path)
    }
}

