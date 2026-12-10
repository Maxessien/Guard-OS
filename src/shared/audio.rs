use reqwest::{
    Client,
    header::{HeaderMap, HeaderValue},
    multipart::Form,
};

use crate::{
    shared::models::{ModulateReqConfig, ModulateResult},
    shared::utils,
};

pub async fn check_audio<'a>(
    api_key: String,
    audio_file: String,
    config: ModulateReqConfig<'a>,
) -> Result<ModulateResult, String> {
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