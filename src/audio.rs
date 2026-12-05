use std::{io::ErrorKind, str::FromStr};

use reqwest::{
    Client, StatusCode,
    header::{AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderName, HeaderValue},
    multipart::{Form, Part},
};

use crate::utils;

struct ModulateResult {
    behavior_name: String,
    reasoning: String,
}

pub struct ModulateChecker {
    pub api_key: String,
}

pub struct SttConfig {
    pub speaker_diarization: bool,
    pub emotion_signal: bool,
}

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
    ) -> Result<Vec<ModulateResult>, String> {
        let mut headers = HeaderMap::new();
        let key = HeaderValue::from_str(&self.api_key);

        if let Ok(api_key) = key {
            headers.insert("X-API-Key", api_key);
        };
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

        let config_json = stringify!(config);

        let multipart_form = Form::new()
            .text("config", config_json)
            .file("", audio_file)
            .await
            .map_err(|e| {
                eprintln!("Error creating form - {}", e.to_string());
                e.to_string()
            })?;

        let client = Client::new()
            .get(utils::CHECK_URL)
            .headers(headers)
            .multipart(multipart_form)
            .send()
            .await
            .map_err(|e| {
                eprintln!("Error sending request - {}", e.to_string());
                if e.is_body() {
                    format!("Error from res/req body")
                } else if e.is_connect() {
                    format!("Error trying to connect")
                } else if e.is_status() {
                    format!(
                        "status error from server - {}",
                        e.status().unwrap_or(StatusCode::INTERNAL_SERVER_ERROR)
                    )
                }
                else if e.is_timeout() {format!("Request timed out")}
                else {format!("Request failed")}
            })?.json::<>();
        
        Ok(vec![])
    }
}
