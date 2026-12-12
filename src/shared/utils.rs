use std::{
    panic::Location,
    path::{Path, PathBuf},
    sync::RwLock,
    time::{Duration, SystemTime},
};

use crate::shared::{config::AppConfig, debugging::{Debugger, LogData, LogType}};

pub fn resolve_resource_path(path: impl AsRef<Path>) -> Result<PathBuf, std::io::Error> {
    let path = path.as_ref();
    if path.is_absolute() {
        return Ok(path.to_path_buf());
    }

    #[cfg(debug_assertions)]
    let parent = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    #[cfg(not(debug_assertions))]
    let parent = std::env::current_exe()?
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "executable directory is unavailable",
            )
        })?;

    Ok(parent.join(path))
}


pub const CHECK_URL: &'static str = "https://platform.modulate.ai/api/velma-2-batch";

pub const ALL_BEHAVIOR: [&'static str; 18] = [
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

pub const NON_USER_FACING_INFRA: &[&str] = &[
    // --- Google & Chrome Background Telemetry / APIs ---
    "googleapis.com",
    "gstatic.com",
    "googleusercontent.com",
    "gvt1.com",
    "gvt2.com",
    "gvt3.com",
    "1e100.net",
    "googlesyndication.com",
    "doubleclick.net",
    "googletagmanager.com",
    "google-analytics.com",
    "googleadservices.com",
    "googlevideo.com",
    "ytimg.com",
    "ggpht.com",
    "recaptcha.net",
    "urchin.com",

    // --- Microsoft & Windows OS Telemetry / Updates ---
    "msftncsi.com",
    "msftconnecttest.com",
    "windowsupdate.com",
    "trafficmanager.net",
    "msedge.net",
    "msecnd.net",
    "sfx.ms",
    "aka.ms",
    "skypeassets.com",
    "licdn.com",

    // --- Apple & iOS/macOS Background Services ---
    "apple-dns.net",
    "mzstatic.com",
    "cdn-apple.com",
    "icloud-content.com",
    "aaplimg.com",

    // --- Mozilla & Browser Infrastructure ---
    "mozilla.net",
    "firefoxusercontent.com",
    "mozilla.com",

    // --- Social & App Media CDNs (Private/Single-Tenant) ---
    "fbcdn.net",
    "fbsbx.com",
    "cdninstagram.com",
    "whatsapp.net",
    "twimg.com",
    "tiktokcdn.com",
    "byteoversea.com",
    "sc-cdn.net",
    "redditmedia.com",
    "redditstatic.com",
    "discordapp.com",
    "pinimg.com",
    "nflxvideo.net",
    "nflximg.net",
    "scdn.co",
    "byspotify.com",
    "ttvnw.net",
    "yimg.com",
    "oaistatic.com",
    "oaiusercontent.com",
    "slack-edge.com",
    "dropboxstatic.com",
    "media-amazon.com",
    "ssl-images-amazon.com",
    "paypalobjects.com",

    // --- Core Infrastructure CDNs & DNS ---
    "akamaiedge.net",
    "akadns.net",
    "akamaihd.net",
    "akamaitechnologies.com",
    "edgekey.net",
    "edgesuite.net",
    "fastly.net",
    "fastlylb.net",
    "cloudflare-dns.com",
    "cloudflareinsights.com",
    "jsdelivr.net",
    "unpkg.com",
    "cdnjs.com",
    "wsimg.com",

    // --- Time Sync, SSL/TLS Certificates & Analytics Pixels ---
    "ntp.org",
    "digicert.com",
    "letsencrypt.org",
    "sectigo.com",
    "globalsign.com",
    "verisign.com",
    "identrust.com",
    "entrust.net",
    "quantserve.com",
    "quantcount.com",
    "scorecardresearch.com",
    "crwdcntrl.net",
    "criteo.com",
    "criteo.net",
    "demdex.net",
    "omtrdc.net",
    "nr-data.net",
    "newrelic.com",
    "sentry.io",
    "datadoghq.com",
    "bugsnag.com",
];

pub fn get_epoch_secs()-> u64 {
    SystemTime::UNIX_EPOCH.elapsed().unwrap_or(Duration::from_secs(0)).as_secs()
}

pub fn get_epoch_timestamp()-> String {
    humantime::format_rfc3339_millis(SystemTime::UNIX_EPOCH).to_string()
}

#[track_caller]
pub fn log_error(config: &AppConfig, debugger: &RwLock<Debugger>, cause: impl Into<String>) {
    let location = Location::caller();
    debugger.write().expect("debugger lock poisoned").add_log(
        config,
        LogType::Errors,
        LogData {
            cause: cause.into(),
            file: location.file().to_string(),
            line: location.line(),
            col: location.column(),
        },
    );
}

#[cfg(test)]
mod tests {
    use super::resolve_resource_path;
    #[cfg(debug_assertions)]
    use std::path::PathBuf;

    #[test]
    fn resolves_relative_paths_from_build_or_executable_parent() {
        let resolved = resolve_resource_path("configs.json").unwrap();

        #[cfg(debug_assertions)]
        let parent = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

        #[cfg(not(debug_assertions))]
        let parent = std::env::current_exe()
            .unwrap()
            .parent()
            .unwrap()
            .to_path_buf();

        assert_eq!(resolved, parent.join("configs.json"));
    }
}