use std::{
    collections::VecDeque,
    fs::{File, create_dir_all},
    path::PathBuf,
    process::Command,
    thread,
    time::{Duration, Instant},
};

use reqwest::{
    Client,
    header::{HeaderMap, HeaderValue},
    multipart::Form,
};
use uuid::Uuid;
use wasapi::{
    AudioCaptureClient, AudioClient, DeviceEnumerator, Direction, SampleType, SessionState,
    StreamMode, WaveFormat, initialize_mta,
};
use wav_io::{header::WavHeader, write_to_file};

use crate::{
    models::{ModulateReqConfig, ModulateResult},
    utils,
};

pub async fn check_audio<'a>(
    api_key: String,
    audio_file: String,
    config: ModulateReqConfig<'a>,
) -> Result<ModulateResult, String> {
    println!("Checking...");
    let mut headers = HeaderMap::new();
    let api_key = HeaderValue::from_str(&api_key)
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

fn get_audio_client(
    endpoint_direction: Direction,
    stream_direction: Direction,
) -> Result<(AudioClient, AudioCaptureClient), String> {
    if initialize_mta().is_err() {
        return Err(format!("Failed to init audio COM"));
    }

    let mut audio_cl = AudioClient::new_default_device_client(endpoint_direction)
        .map_err(|e| format!("Error creating audio client - {}", e.to_string()))?;

    let (def_time, _) = audio_cl
        .get_device_period()
        .map_err(|e| format!("Error getting device period - {}", e.to_string()))?;

    let wavefmt = WaveFormat::new(32, 32, SampleType::Float, 44100, 2, None);

    let stream_mode = StreamMode::PollingShared {
        autoconvert: true,
        buffer_duration_hns: def_time,
    };

    audio_cl
        .initialize_client(&wavefmt, stream_direction, stream_mode, None)
        .map_err(|e| format!("Error initializing audio client - {}", e.to_string()))?;

    audio_cl
        .start_stream()
        .map_err(|e| format!("Error starting audio stream - {}", e))?;

    let audio_capture_client = audio_cl
        .get_audiocaptureclient()
        .map_err(|e| format!("Error creating audio capture client - {}", e.to_string()))?;

    Ok((audio_cl, audio_capture_client))
}

pub async fn record_audio(record_duration: Option<Duration>) -> Result<PathBuf, String> {
    let duration = record_duration.unwrap_or(Duration::from_mins(1));

    tokio::task::spawn_blocking(move || record_audio_blocking(duration))
        .await
        .map_err(|e| format!("Audio recording task failed: {e}"))?
}

fn record_audio_blocking(duration: Duration) -> Result<PathBuf, String> {
    println!("Recording...");
    let mut audio_deque: VecDeque<u8> = VecDeque::new();

    let (audio_client, audio_capture_client) =
        get_audio_client(Direction::Render, Direction::Capture)?;

    let instant = Instant::now();

    while instant.elapsed() < duration {
        if matches!(
            audio_capture_client
                .get_next_packet_size()
                .map_err(|e| format!("Error checking audio packet size - {e}"))?,
            Some(frames) if frames > 0
        ) {
            audio_capture_client
                .read_from_device_to_deque(&mut audio_deque)
                .map_err(|e| format!("Error reading audio device to deque - {}", e.to_string()))?;
        } else {
            thread::sleep(Duration::from_millis(5));
        }
    }

    audio_client
        .stop_stream()
        .map_err(|e| format!("Error stopping audio stream - {e}"))?;

    let audio_file_name = Uuid::new_v4().to_string() + ".wav";
    let dir = PathBuf::from("recordings");

    create_dir_all(&dir).map_err(|e| format!("Error creating dir: {}", e))?;

    let path = dir.join(audio_file_name);

    let mut file = File::create_new(&path)
        .map_err(|e| format!("Error creating audio file - {}", e.to_string()))?;

    let raw_bytes: &[u8] = audio_deque.make_contiguous();

    let samples: Vec<f32> = raw_bytes
        .chunks_exact(4)
        .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .collect();

    write_to_file(&mut file, &WavHeader::new_stereo(), &samples)
        .map_err(|e| format!("Error writing wav file: {}", e))?;

    println!("Recording ended");

    Ok(path)
}

pub fn compress_audio(file_path: PathBuf) -> PathBuf {
    println!("Compressing...");
    let new_path_dir = PathBuf::from("compressed");
    if create_dir_all(&new_path_dir).is_err() {
        return file_path;
    }

    let new_path = new_path_dir.join(format!("{}.mp3", Uuid::new_v4()));

    let status = Command::new("ffmpeg")
        .arg("-y") // Overwrite if needed without hanging
        .arg("-i")
        .arg(&file_path)
        .args(["-b:a", "128k"])
        .arg(&new_path)
        .status(); // Streams live logs to your terminal

    match status {
        Ok(s) if s.success() => new_path, // Return the new MP3 path on success
        _ => file_path,                   // Fall back to original on failure
    }
}

pub async fn is_audio_devices_active(wait_time: Option<Duration>) -> Result<bool, String> {
    let delay = wait_time.unwrap_or(Duration::from_secs(15));

    tokio::task::spawn_blocking(move || is_audio_devices_active_blocking(delay))
        .await
        .map_err(|e| format!("Audio device check task failed: {e}"))?
}

fn is_audio_devices_active_blocking(delay: Duration) -> Result<bool, String> {
    if initialize_mta().is_err() {
        return Err(format!("Failed to init audio COM"));
    }

    let mic_sess_mngr = DeviceEnumerator::new()
        .map_err(|e| format!("Error creating device enumerator: {}", e))?
        .get_default_device(Direction::Capture)
        .map_err(|e| format!("Error getting default device: {}", e))?
        .get_iaudiosessionmanager()
        .map_err(|e| format!("Error getting audio session manager: {}", e))?;

    let speaker_sess_mngr = DeviceEnumerator::new()
        .map_err(|e| format!("Error creating device enumerator: {}", e))?
        .get_default_device(Direction::Render)
        .map_err(|e| format!("Error getting default device: {}", e))?
        .get_iaudiosessionmanager()
        .map_err(|e| format!("Error getting audio session manager: {}", e))?;

    let elapsed = Instant::now();

    while elapsed.elapsed() < delay {
        if let Ok(mic_enumerator) = mic_sess_mngr.get_audiosessionenumerator()
            && let Ok(speaker_enumerator) = speaker_sess_mngr.get_audiosessionenumerator()
        {
            let mut active = (false, false);

            for e_item in mic_enumerator.into_iter() {
                if let Ok(e_val) = e_item
                    && let Ok(state) = e_val.get_state()
                    && let SessionState::Active = state
                {
                    active.0 = true;
                    break;
                }
            }

            for e_item in speaker_enumerator.into_iter() {
                if let Ok(e_val) = e_item
                    && let Ok(state) = e_val.get_state()
                    && let SessionState::Active = state
                {
                    active.1 = true;
                    break;
                }
            }
            if active.0 && active.1 {
                return Ok(true);
            }
        }

        thread::sleep(Duration::from_millis(100));
    }

    Ok(false)
}
