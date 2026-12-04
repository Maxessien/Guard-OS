use std::str::FromStr;

use reqwest::{
    Client,
    header::{AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderName, HeaderValue},
};

struct ModulateResult {
    behavior_name: String,
    reasoning: String,
}

const CHECK_URL: &'static str = "https://platform.modulate.ai/api/velma-2-batch";
const ALL_BEHAVIOR: [&'static str; 18] = [
    "preset:complaints",
    "preset:vishing",
    "preset:account_impersonation",
    "preset:action_plan_created",
    "preset:cancelled_order",
    "preset:service_churn",
    "preset:coercion_manipulation",
    "preset:return_fraud_attempt",
    "preset:feigned_ignorance",
    "preset:storytelling",
    "preset:bargaining_manipulation",
    "preset:ai_agent_manipulation",
    "preset:refund_or_credit_issued",
    "preset:issue_not_resolved",
    "preset:inappropriate_speech",
    "preset:issue_resolved",
    "preset:threat_based_harassment",
    "preset:sexual_harassment",
];

pub struct ModulateChecker {
    pub api_key: String,
}

pub struct SttConfig {
    speaker_diarization: bool,
    emotion_signal: bool
}

pub struct ModulateReqConfig<'a> {
    behaviors: &'a [&'a str],
    stt: SttConfig,
    produce_summary: bool
}

impl ModulateChecker {
    pub async fn check_audio<'a>(self, audio_file: String, config: ModulateReqConfig<'a>) -> Vec<ModulateResult> {
        let mut headers = HeaderMap::new();
        let key = HeaderValue::from_str(&self.api_key);

        if let Ok(api_key) = key {
            headers.insert("X-API-Key", api_key);
        };
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

        // let multipartForm = reqwest::;

        // let client = Client::new().get(CHECK_URL).headers(headers).body(body);
        vec![]
    }
}
