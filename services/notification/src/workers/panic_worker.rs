use rdkafka::message::Headers;
use std::sync::Arc;
use rdkafka::consumer::StreamConsumer;
use rdkafka::Message;
use rdkafka::producer::{FutureProducer, FutureRecord};
use redis::AsyncCommands;
use futures::StreamExt;
use std::time::Duration;

use crate::whatsapp;

#[derive(serde::Deserialize, Debug)]
struct PanicEvent {
    user_id: uuid::Uuid,
    user_name: String,
    lat: Option<f64>,
    lng: Option<f64>,
    maps_link: Option<String>,
    guardian_phone: String,
    triggered_at: chrono::DateTime<chrono::Utc>,
}

pub async fn run(
    consumer: StreamConsumer,
    _neo4j: Arc<neo4rs::Graph>,
    redis: Arc<redis::aio::ConnectionManager>,
    http: Arc<reqwest::Client>,
    producer: Arc<FutureProducer>,
) {
    let mut stream = consumer.stream();
    tracing::info!("panic worker listening...");

    while let Some(msg_result) = stream.next().await {
        let msg = match msg_result {
            Ok(m) => m,
            Err(e) => { tracing::warn!("kafka error: {}", e); continue; }
        };

        let payload = match msg.payload() {
            Some(p) => p,
            None => continue,
        };

        let event: PanicEvent = match serde_json::from_slice(payload) {
            Ok(e) => e,
            Err(e) => { tracing::warn!("panic deserialize error: {}", e); continue; }
        };

        if event.guardian_phone.is_empty() {
            tracing::warn!("panic event has no guardian phone for user {}", event.user_id);
            continue;
        }

        let location_info = match &event.maps_link {
            Some(link) => format!("📍 Location: {}", link),
            None => "📍 Location: not available (GPS may be off)".to_string(),
        };

        let message = format!(
            "🆘 *URGENT — {} needs help right now*\n\n\
             They pressed the SOS button on Neuro Navigator.\n\
             {}\n\
             🕐 At: {}\n\n\
             Please check on them immediately.",
            event.user_name,
            location_info,
            event.triggered_at.format("%I:%M %p on %A")
        );

        let retry_count = get_retry_count(&msg);

        match whatsapp::send(&http, &event.guardian_phone, &message).await {
            Ok(_) => {
                tracing::info!("panic alert sent to guardian for user {}", event.user_id);
                let mut r = (*redis).clone();
                let _: redis::RedisResult<()> = r.set_ex(
                    format!("panic_sent:{}", event.user_id),
                    1i32,
                    300,
                ).await;
            }
            Err(e) if retry_count < 3 => {
                tracing::warn!("panic send failed (attempt {}): {}", retry_count + 1, e);
                let backoff = 2u64.pow(retry_count) * 15;
                let mut headers = rdkafka::message::OwnedHeaders::new();
                headers = headers.insert(rdkafka::message::Header {
                    key: "retry-count",
                    value: Some((retry_count + 1).to_string().as_bytes()),
                });
                headers = headers.insert(rdkafka::message::Header {
                    key: "backoff-seconds",
                    value: Some(backoff.to_string().as_bytes()),
                });

                let _ = producer.send(
                    FutureRecord::to("notifications.retry")
                        .key(&event.user_id.to_string())
                        .payload(payload)
                        .headers(headers),
                    Duration::from_secs(3),
                ).await;
            }
            Err(e) => {
                tracing::error!("panic alert exhausted retries for {}: {}", event.user_id, e);
                let _ = producer.send(
                    FutureRecord::to("notifications.dlq")
                        .key(&event.user_id.to_string())
                        .payload(payload),
                    Duration::from_secs(3),
                ).await;
            }
        }
    }
}

fn get_retry_count(msg: &rdkafka::message::BorrowedMessage) -> u32 {
    msg.headers()
        .and_then(|h| {
            (0..h.count()).find_map(|i| {
                let header = h.get(i);
                if header.key == "retry-count" {
                    header.value.and_then(|v| std::str::from_utf8(v).ok())
                        .and_then(|s| s.parse().ok())
                } else {
                    None
                }
            })
        })
        .unwrap_or(0)
}
