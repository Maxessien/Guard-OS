use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, RwLock},
    time::{Duration, Instant},
};

use packet_parser::{LinkType, TransportDetails};
use phishnano::{load_default_model, predict_url_detailed};
use simple_dns::{Packet, QTYPE, TYPE};
use stun_types::message::Message;
use windivert::{WinDivert, prelude::WinDivertFlags};

use crate::shared::{
    config::AppConfig,
    debugging::{Debugger, Flag, FlagType},
    utils::{self, get_epoch_secs, log_error},
};

use super::{call_monitor::CallMonitor, clipboard, notification};

pub async fn run(
    configs: Arc<RwLock<AppConfig>>,
    debugger: Arc<RwLock<Debugger>>,
    api_key: String,
) {
    let default_config = AppConfig::default();
    let app = match WinDivert::network(
        match &configs.read() {
            Ok(v) => &v.network_filter,
            Err(_) => &default_config.network_filter,
        },
        0,
        WinDivertFlags::new(),
    ) {
        Ok(app) => app,
        Err(error) => {
            log_error(
                match &configs.read() {
                    Ok(value) => value,
                    Err(_) => &default_config,
                },
                &debugger,
                error.to_string(),
            );
            return;
        }
    };
    let mut ignore = match &configs.read() {
        Ok(v) => &v,
        Err(_) => &default_config,
    }
    .ignore_domains
    .clone();

    ignore.extend_from_slice(
        &utils::NON_USER_FACING_INFRA
            .iter()
            .map(|v| v.to_string())
            .collect::<Vec<String>>(),
    );
    let allow_list: HashSet<String> = HashSet::from_iter(ignore.iter().map(|v| v.to_string()));
    drop(ignore);

    let model = match load_default_model() {
        Ok(model) => model,
        Err(error) => {
            log_error(
                match &configs.read() {
                    Ok(value) => value,
                    Err(_) => &default_config,
                },
                &debugger,
                error.to_string(),
            );
            return;
        }
    };

    clipboard::start(debugger.clone(), configs.clone());

    let call_monitor = CallMonitor::new();
    let mut buffer = vec![0u8; 65_535];
    let mut notification_sent = HashMap::<String, Instant>::new();
    loop {
        let packet = match app.recv(Some(&mut buffer)) {
            Ok(packet) => packet,
            Err(error) => {
                log_error(
                    match &configs.read() {
                        Ok(value) => value,
                        Err(_) => &default_config,
                    },
                    &debugger,
                    format!("Failed to receive outbound network packet: {error}"),
                );
                continue;
            }
        };

        match packet_parser::parse(LinkType::RAW, &packet.data) {
            Ok(parsed) => {
                if let Some(transport) = &parsed.transport
                    && match &configs.read() {
                        Ok(value) => value,
                        Err(_) => &default_config,
                    }
                    .enabled_alerts
                    .network_traffic
                    && let Some(destination_port) = transport.destination_port
                    && match &configs.read() {
                        Ok(value) => value,
                        Err(_) => &default_config,
                    }
                    .audit_dns_ports
                    .contains(&destination_port)
                    && let Some(payload) = transport.payload
                    && let Ok(lookup) = Packet::parse(payload)
                {
                    let domains = lookup
                        .questions
                        .iter()
                        .filter(|question| {
                            question.qtype == QTYPE::TYPE(TYPE::A)
                                || question.qtype == QTYPE::TYPE(TYPE::AAAA)
                        })
                        .map(|question| question.qname.to_string())
                        .collect::<Vec<String>>();

                    if let Some(domain_name) = domains.first() {
                        let domain = psl::domain_str(domain_name).unwrap_or(domain_name);
                        let suffix = psl::suffix_str(domain_name).unwrap_or(domain_name);
                        let prediction = predict_url_detailed(domain, &model);
                        let (url_threat_threshold, network_notif_throttle_secs) =
                            match configs.read() {
                                Ok(value) => (
                                    value.url_threat_threshold,
                                    value.network_notif_throttle_secs,
                                ),
                                Err(_) => (
                                    default_config.url_threat_threshold,
                                    default_config.network_notif_throttle_secs,
                                ),
                            };
                        if prediction.score >= f32::from(url_threat_threshold) / 100.0
                            && !allow_list.contains(suffix)
                            && !allow_list.contains(domain)
                            && notification_sent.get(domain).map_or(true, |last_sent| {
                                last_sent.elapsed()
                                    > Duration::from_secs(network_notif_throttle_secs)
                            })
                        {
                            match notification::notify_prediction_block(
                                domain,
                                prediction.score as f32,
                            ) {
                                Err(error) => {
                                    log_error(
                                        match &configs.read() {
                                            Ok(value) => value,
                                            Err(_) => &default_config,
                                        },
                                        &debugger,
                                        error.to_string(),
                                    );
                                }
                                Ok(_) => {
                                    let config = configs.read();
                                    debugger.write().expect("debugger lock poisoned").add_flag(
                                        match &config {
                                            Ok(value) => value,
                                            Err(_) => &default_config,
                                        },
                                        Flag {
                                            date: get_epoch_secs(),
                                            flag_type: FlagType::Url(domain_name.clone()),
                                        },
                                    );
                                    notification_sent.insert(domain.to_string(), Instant::now());
                                }
                            }
                        }
                    }
                }

                if let Some(transport) = parsed.transport
                    && match &configs.read() {
                        Ok(value) => value,
                        Err(_) => &default_config,
                    }
                    .enabled_alerts
                    .calls
                    && let Some(TransportDetails::Udp(packet)) = transport.details
                    && Message::from_bytes(packet.payload).is_ok()
                {
                    call_monitor
                        .start_if_idle(api_key.clone(), debugger.clone(), configs.clone())
                        .await;
                }
            }
            Err(_) => {}
        };

        if let Err(error) = app.send(&packet) {
            log_error(
                match &configs.read() {
                    Ok(value) => value,
                    Err(_) => &default_config,
                },
                &debugger,
                format!("Failed to reinject outbound network packet: {error}"),
            );
        }
    }
}
