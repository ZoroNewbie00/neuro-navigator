use actix_web::{get, post, web, HttpResponse};
use chrono::Utc;
use redis::AsyncCommands;
use uuid::Uuid;
use serde::{Deserialize, Serialize};

use crate::db::AppState;
use crate::middleware::auth::AuthUser;
use crate::models::{LocationPing, PanicEvent};
use crate::metrics::PANIC_ALERTS_FIRED;

#[derive(Deserialize)]
pub struct SetupGuardianRequest {
    pub guardian_name: String,
    pub guardian_phone: String,
    pub permissions: Vec<String>,
}

#[derive(Serialize)]
struct LiveLocationResponse {
    lat: f64,
    lng: f64,
    accuracy_m: Option<f32>,
    updated_at: String,
    is_online: bool,
}

#[post("/guardian/location")]
pub async fn location_ping(
    body: web::Json<LocationPing>,
    auth: AuthUser,
    state: web::Data<AppState>,
) -> HttpResponse {
    // buffer pings in redis list, flushed to timescale every 30s by a bg task
    let buf_key = format!("gps_buffer:{}", auth.user_id);
    let live_key = format!("live_location:{}", auth.user_id);

    let ping_json = serde_json::to_string(&*body).unwrap_or_default();
    let mut redis = state.redis.clone();

    // push to buffer
    let _: redis::RedisResult<()> = redis.lpush(&buf_key, &ping_json).await;
    let _: redis::RedisResult<()> = redis.expire(&buf_key, 120).await;

    // live location with 35s TTL — if user goes offline this auto expires
    let _: redis::RedisResult<()> = redis.set_ex(&live_key, &ping_json, 35).await;

    // publish for guardian websocket subscribers
    state.publish(
        "guardian.location",
        &auth.user_id.to_string(),
        &ping_json,
    ).await;

    // if buffer has 10+ items, flush to timescale
    let buf_len: i64 = redis.llen(&buf_key).await.unwrap_or(0);
    if buf_len >= 10 {
        let pings_raw: Vec<String> = redis.lrange(&buf_key, 0, -1).await.unwrap_or_default();
        let _: redis::RedisResult<()> = redis.del(&buf_key).await;

        let state_clone = state.clone();
        let user_id = auth.user_id;
        tokio::spawn(async move {
            flush_gps_buffer(pings_raw, user_id, &state_clone).await;
        });
    }

    HttpResponse::Ok().finish()
}

#[post("/guardian/panic")]
pub async fn trigger_panic(
    auth: AuthUser,
    state: web::Data<AppState>,
) -> HttpResponse {
    let mut redis = state.redis.clone();

    let live_key = format!("live_location:{}", auth.user_id);
    let location: Option<LocationPing> = redis
        .get::<_, String>(&live_key)
        .await
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok());

    // get guardian info from neo4j
    let result = state.neo4j.execute(
        neo4rs::query(
            "MATCH (u:User {id: $uid})-[:HAS_GUARDIAN {active: true}]->(g:Guardian) \
             RETURN g.phone as phone, g.name as name, u.username as username"
        ).param("uid", auth.user_id.to_string())
    ).await;

    let (guardian_phone, guardian_name, user_name) = match result {
        Ok(mut rows) => {
            if let Ok(Some(row)) = rows.next().await {
                (
                    row.get::<String>("phone").unwrap_or_default(),
                    row.get::<String>("name").unwrap_or_default(),
                    row.get::<String>("username").unwrap_or_default(),
                )
            } else {
                ("".to_string(), "".to_string(), "User".to_string())
            }
        }
        Err(_) => ("".to_string(), "".to_string(), "User".to_string()),
    };

    if guardian_phone.is_empty() {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "no active guardian configured"
        }));
    }

    let maps_link = location.as_ref().map(|l| {
        format!("https://maps.google.com/?q={},{}", l.lat, l.lng)
    });

    let event = PanicEvent {
        user_id: auth.user_id,
        user_name,
        lat: location.as_ref().map(|l| l.lat),
        lng: location.as_ref().map(|l| l.lng),
        maps_link,
        guardian_phone,
        triggered_at: Utc::now(),
    };

    state.publish(
        "alerts.panic",
        &auth.user_id.to_string(),
        &serde_json::to_string(&event).unwrap(),
    ).await;

    PANIC_ALERTS_FIRED.inc();

    HttpResponse::Ok().json(serde_json::json!({ "status": "alert_sent" }))
}

#[post("/guardian/setup")]
pub async fn setup_guardian(
    body: web::Json<SetupGuardianRequest>,
    auth: AuthUser,
    state: web::Data<AppState>,
) -> HttpResponse {
    let query = neo4rs::query(
        "MERGE (u:User {id: $uid}) \
         MERGE (g:Guardian {phone: $phone}) \
         SET g.name = $name \
         MERGE (u)-[r:HAS_GUARDIAN]->(g) \
         SET r.active = true, r.permissions = $perms, r.opted_in_at = datetime()"
    )
    .param("uid", auth.user_id.to_string())
    .param("phone", body.guardian_phone.clone())
    .param("name", body.guardian_name.clone())
    .param("perms", body.permissions.join(","));

    match state.neo4j.run(query).await {
        Ok(_) => HttpResponse::Ok().json(serde_json::json!({ "setup": true })),
        Err(e) => {
            tracing::error!("guardian setup neo4j error: {}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

#[get("/guardian/live/{user_id}")]
pub async fn get_live_location(
    path: web::Path<Uuid>,
    _auth: AuthUser,
    state: web::Data<AppState>,
) -> HttpResponse {
    let user_id = path.into_inner();
    let mut redis = state.redis.clone();
    let key = format!("live_location:{}", user_id);

    match redis.get::<_, String>(&key).await {
        Ok(raw) => {
            if let Ok(ping) = serde_json::from_str::<LocationPing>(&raw) {
                let ago = (Utc::now() - ping.timestamp).num_seconds();
                HttpResponse::Ok().json(LiveLocationResponse {
                    lat: ping.lat,
                    lng: ping.lng,
                    accuracy_m: ping.accuracy_m,
                    updated_at: ping.timestamp.to_rfc3339(),
                    is_online: ago < 30,
                })
            } else {
                HttpResponse::Ok().json(serde_json::json!({ "is_online": false }))
            }
        }
        Err(_) => HttpResponse::Ok().json(serde_json::json!({ "is_online": false })),
    }
}

#[get("/guardian/route/{user_id}")]
pub async fn get_todays_route(
    path: web::Path<Uuid>,
    _auth: AuthUser,
    state: web::Data<AppState>,
) -> HttpResponse {
    let user_id = path.into_inner();

    // Runtime-checked (not the query! macro): the api Docker build has no
    // network access to a live Postgres and no .sqlx offline cache is
    // checked in, so the compile-time-checked macro fails every build.
    use sqlx::Row;
    let rows = sqlx::query(
        "SELECT lat, lng, pinged_at FROM guardian_location_pings \
         WHERE user_id = $1 \
           AND pinged_at >= date_trunc('day', NOW()) \
         ORDER BY pinged_at ASC \
         LIMIT 500",
    )
    .bind(user_id)
    .fetch_all(&state.pg)
    .await;

    match rows {
        Ok(r) => {
            let points: Vec<[f64; 2]> = r.iter().map(|row| {
                let lat: f64 = row.get("lat");
                let lng: f64 = row.get("lng");
                [lng, lat]
            }).collect();
            HttpResponse::Ok().json(serde_json::json!({
                "type": "LineString",
                "coordinates": points
            }))
        }
        Err(e) => {
            tracing::error!("get route error: {}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

async fn flush_gps_buffer(pings_raw: Vec<String>, user_id: Uuid, state: &AppState) {
    let pings: Vec<LocationPing> = pings_raw
        .iter()
        .filter_map(|s| serde_json::from_str(s).ok())
        .collect();

    if pings.is_empty() {
        return;
    }

    for ping in pings {
        let _ = sqlx::query(
            "INSERT INTO guardian_location_pings (user_id, session_id, pinged_at, lat, lng, accuracy_m) \
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(user_id)
        .bind(ping.session_id)
        .bind(ping.timestamp)
        .bind(ping.lat)
        .bind(ping.lng)
        .bind(ping.accuracy_m.map(|a| a as f64))
        .execute(&state.pg)
        .await;
    }
}
