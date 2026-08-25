use actix_web::{get, post, put, web, HttpResponse};
use chrono::Utc;
use mongodb::bson::doc;
use uuid::Uuid;
use redis::AsyncCommands;

use crate::db::AppState;
use crate::middleware::auth::AuthUser;
use crate::models::{NewReportRequest, SensoryReport, SensoryReportEvent, compute_sensory_score};
use crate::metrics::REPORTS_SUBMITTED;

#[post("/reports")]
pub async fn create_report(
    body: web::Json<NewReportRequest>,
    auth: AuthUser,
    state: web::Data<AppState>,
) -> HttpResponse {
    let report_id = Uuid::new_v4();
    let now = Utc::now();
    let score = compute_sensory_score(
        &body.sound_level,
        &body.crowd_level,
        &body.lighting_type,
        &body.fragrance_level,
    );

    // write to cassandra
    let cql = "INSERT INTO sensory_reports \
        (location_id, report_date, reported_at, report_id, user_id, \
         sound_level, lighting_type, crowd_level, fragrance_level, sensory_score, notes) \
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)";

    if let Err(e) = state.cassandra.query(cql, (
        &body.location_id,
        now.date_naive().to_string(),
        now.timestamp_millis(),
        report_id,
        auth.user_id,
        &body.sound_level,
        &body.lighting_type,
        &body.crowd_level,
        &body.fragrance_level,
        score,
        body.notes.as_deref().unwrap_or(""),
    )).await {
        tracing::error!("cassandra insert failed: {}", e);
        return HttpResponse::InternalServerError().finish();
    }

    // update mongo live_scores and resolve the name for the kafka event
    let location_name = match mongodb::bson::oid::ObjectId::parse_str(&body.location_id) {
        Ok(oid) => {
            let _ = state.mongo
                .database("neuronavigator")
                .collection::<mongodb::bson::Document>("locations")
                .update_one(
                    doc! { "_id": oid },
                    doc! {
                        "$set": {
                            "live_scores.overall": score,
                            "live_scores.last_updated": now.to_rfc3339()
                        }
                    },
                    None,
                )
                .await;
            get_location_name(&state, &oid).await
        }
        Err(_) => {
            tracing::warn!("location_id {} is not a valid ObjectId", body.location_id);
            "Unknown Location".to_string()
        }
    };

    // neo4j edge
    let neo_query = neo4rs::query(
        "MATCH (u:User {id: $uid}) \
         MERGE (l:Location {id: $lid}) \
         MERGE (u)-[v:VISITED]->(l) \
         SET v.last_at = $now, v.visit_count = COALESCE(v.visit_count, 0) + 1 \
         CREATE (u)-[:REPORTED {score: $score, at: $now}]->(l)"
    )
    .param("uid", auth.user_id.to_string())
    .param("lid", body.location_id.clone())
    .param("now", now.to_rfc3339())
    .param("score", score);

    if let Err(e) = state.neo4j.run(neo_query).await {
        tracing::warn!("neo4j write failed (non-fatal): {}", e);
    }

    // publish to kafka — notification pipeline picks this up
    let event = SensoryReportEvent {
        report_id,
        location_id: body.location_id.clone(),
        user_id: auth.user_id,
        location_name,
        sensory_score: score,
        crowd_level: body.crowd_level.clone(),
        sound_level: body.sound_level.clone(),
        timestamp: now,
    };

    state.publish(
        "sensory.reports.new",
        &body.location_id,
        &serde_json::to_string(&event).unwrap(),
    ).await;

    REPORTS_SUBMITTED.inc();

    // invalidate location cache in redis
    let mut redis = state.redis.clone();
    // DEL takes literal keys, not patterns, so resolve the pattern first.
    // KEYS is acceptable here: the namespace is small and entries expire in 90s.
    let stale: Vec<String> = redis::cmd("KEYS")
        .arg("locs:*")
        .query_async(&mut redis)
        .await
        .unwrap_or_default();
    if !stale.is_empty() {
        let _: redis::RedisResult<()> = redis.del(stale).await;
    }

    HttpResponse::Created().json(serde_json::json!({
        "report_id": report_id,
        "sensory_score": score,
        "score_label": crate::models::score_to_label(score)
    }))
}

#[put("/reports/{id}/confirm")]
pub async fn confirm_report(
    path: web::Path<Uuid>,
    auth: AuthUser,
    state: web::Data<AppState>,
) -> HttpResponse {
    let report_id = path.into_inner();
    let vote_key = format!("vote:{}:{}", auth.user_id, report_id);

    let mut redis = state.redis.clone();

    // set_nx returns true only if key didn't exist — prevents double voting
    let voted: bool = redis::cmd("SET")
        .arg(&vote_key).arg(1)
        .arg("NX").arg("EX").arg(259200) // 3 days
        .query_async(&mut redis)
        .await
        .unwrap_or(false);

    if !voted {
        return HttpResponse::Conflict().json(serde_json::json!({
            "error": "already voted on this report"
        }));
    }

    let cql = "UPDATE sensory_reports SET confirmations = confirmations + 1 \
               WHERE report_id = ?";
    let _ = state.cassandra.query(cql, (report_id,)).await;

    HttpResponse::Ok().json(serde_json::json!({ "confirmed": true }))
}

#[get("/reports/{location_id}")]
pub async fn get_reports_for_location(
    path: web::Path<String>,
    state: web::Data<AppState>,
) -> HttpResponse {
    let location_id = path.into_inner();
    let now = Utc::now();
    let today = now.date_naive().to_string();

    let cql = "SELECT report_id, user_id, sound_level, lighting_type, crowd_level, \
               fragrance_level, sensory_score, notes, reported_at, confirmations \
               FROM sensory_reports \
               WHERE location_id = ? AND report_date = ? \
               LIMIT 20";

    match state.cassandra.query(cql, (location_id.as_str(), today)).await {
        Ok(result) => {
            let rows: Vec<serde_json::Value> = result.rows_typed_or_empty::<(
                Uuid, Uuid, String, String, String, String, i32, String, i64, i32
            )>()
            .filter_map(|r| r.ok())
            .map(|(rid, uid, sound, light, crowd, frag, score, notes, ts, confirms)| {
                let reported = chrono::DateTime::from_timestamp_millis(ts)
                    .map(|t: chrono::DateTime<Utc>| t.to_rfc3339())
                    .unwrap_or_default();
                serde_json::json!({
                    "report_id": rid,
                    "sound_level": sound,
                    "lighting_type": light,
                    "crowd_level": crowd,
                    "fragrance_level": frag,
                    "sensory_score": score,
                    "notes": notes,
                    "reported_at": reported,
                    "confirmations": confirms
                })
            })
            .collect();

            HttpResponse::Ok().json(rows)
        }
        Err(e) => {
            tracing::error!("get reports error: {}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

async fn get_location_name(state: &AppState, oid: &mongodb::bson::oid::ObjectId) -> String {
    state.mongo
        .database("neuronavigator")
        .collection::<mongodb::bson::Document>("locations")
        .find_one(doc! { "_id": oid }, None)
        .await
        .ok()
        .flatten()
        .and_then(|d| d.get_str("name").ok().map(String::from))
        .unwrap_or_else(|| "Unknown Location".to_string())
}
