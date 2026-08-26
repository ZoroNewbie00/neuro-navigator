use std::sync::Arc;
use rdkafka::consumer::StreamConsumer;
use rdkafka::Message;
use rdkafka::producer::{FutureProducer, FutureRecord};
use redis::AsyncCommands;
use futures::StreamExt;
use std::time::Duration;

use crate::whatsapp;

#[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
struct SensoryReportEvent {
    report_id: uuid::Uuid,
    location_id: String,
    user_id: uuid::Uuid,
    location_name: String,
    sensory_score: i32,
    crowd_level: String,
    sound_level: String,
    timestamp: chrono::DateTime<chrono::Utc>,
}

pub async fn run(
    consumer: StreamConsumer,
    neo4j: Arc<neo4rs::Graph>,
    redis: Arc<redis::aio::ConnectionManager>,
    mongo: Arc<mongodb::Client>,
    http: Arc<reqwest::Client>,
    producer: Arc<FutureProducer>,
) {
    let mut stream = consumer.stream();
    tracing::info!("report worker listening...");

    while let Some(msg_result) = stream.next().await {
        let msg = match msg_result {
            Ok(m) => m,
            Err(e) => { tracing::warn!("kafka error: {}", e); continue; }
        };

        let payload = match msg.payload() {
            Some(p) => p,
            None => continue,
        };

        let event: SensoryReportEvent = match serde_json::from_slice(payload) {
            Ok(e) => e,
            Err(e) => { tracing::warn!("deserialize error: {}", e); continue; }
        };

        // update redis calm feed sorted set
        {
            let mut r = (*redis).clone();
            let _: redis::RedisResult<()> = redis::cmd("ZADD")
                .arg("calm_locations_live")
                .arg(event.sensory_score as f64)
                .arg(event.location_id.to_string())
                .query_async(&mut r)
                .await;

            // TTL: remove stale entries older than 4 hours
            let _: redis::RedisResult<()> = redis::cmd("EXPIRE")
                .arg("calm_locations_live")
                .arg(14400i64)
                .query_async(&mut r)
                .await;
        }

        // check for crowd spike — if crowded or packed, alert frequent visitors
        if event.crowd_level == "crowded" || event.crowd_level == "packed" {
            let spike = serde_json::json!({
                "location_id": event.location_id,
                "location_name": event.location_name,
                "crowd_level": event.crowd_level,
                "sound_level": event.sound_level,
                "sensory_score": event.sensory_score
            });

            let _ = producer.send(
                FutureRecord::to("alerts.crowd.spike")
                    .key(&event.location_id.to_string())
                    .payload(&spike.to_string()),
                Duration::from_secs(3),
            ).await;
        }

        // check favourite alerts — find users who starred this location
        check_favourite_alerts(&event, &mongo, &redis, &neo4j, &http, &producer).await;
    }
}

async fn check_favourite_alerts(
    event: &SensoryReportEvent,
    mongo: &mongodb::Client,
    redis: &redis::aio::ConnectionManager,
    neo4j: &neo4rs::Graph,
    http: &reqwest::Client,
    _producer: &FutureProducer,
) {
    use futures::TryStreamExt;

    let db = mongo.database("neuronavigator");
    let filter = mongodb::bson::doc! {
        "location_id": event.location_id.to_string(),
        "$or": [
            { "alert_prefs.notify_if_crowd_above": { "$exists": true } },
            { "alert_prefs.notify_if_sound_above": { "$exists": true } }
        ]
    };

    let mut cursor = match db
        .collection::<mongodb::bson::Document>("favourites")
        .find(filter, None)
        .await
    {
        Ok(c) => c,
        Err(_) => return,
    };

    let mut r = (*redis).clone();

    while let Ok(Some(fav)) = cursor.try_next().await {
        let user_id = fav.get_str("user_id").unwrap_or("").to_string();
        let rate_key = format!("fav_alert:{}:{}", user_id, event.location_id);

        // rate limit: one alert per location per hour
        let already: bool = r.exists(&rate_key).await.unwrap_or(false);
        if already { continue; }

        // get guardian phone for this user
        if let Ok(mut rows) = neo4j.execute(
            neo4rs::query(
                "MATCH (u:User {id: $uid})-[:HAS_GUARDIAN {active: true}]->(g:Guardian) \
                 RETURN g.phone"
           ).param("uid", &*user_id)
        ).await {
            if let Ok(Some(row)) = rows.next().await {
                let phone = row.get::<String>("phone").unwrap_or_default();
                if !phone.is_empty() {
                    let msg = format!(
                        "📍 One of your starred places — {} — was just reported as {} and scoring {}/100. You may want to plan ahead.",
                        event.location_name, event.crowd_level, event.sensory_score
                    );
                    if let Err(e) = whatsapp::send(http, &phone, &msg).await {
                        tracing::warn!("favourite alert whatsapp send failed: {}", e);
                    }
                }
            }
        }

        let _: redis::RedisResult<()> = r.set_ex(&rate_key, 1i32, 3600).await;
    }
}
