use actix_web::{post, web, HttpResponse};
use serde::{Deserialize, Serialize};

use crate::db::AppState;

#[derive(Deserialize)]
pub struct NlSearchRequest {
    pub query: String,
    pub lat: f64,
    pub lng: f64,
}

#[derive(Deserialize)]
pub struct BriefingRequest {
    pub location_id: String,
    pub recent_reports: Vec<serde_json::Value>,
}

#[post("/ai/search")]
pub async fn nl_search(
    body: web::Json<NlSearchRequest>,
    state: web::Data<AppState>,
) -> HttpResponse {
    let api_key = &state.config.gemini_api_key;

    let prompt = format!(
        "Parse this sensory search query into structured filters. \
         Return ONLY valid JSON, no markdown, no explanation.\n\
         Schema: {{\"categories\": [\"cafe\"|\"park\"|\"library\"|\"mall\"|\"bookstore\"], \
         \"max_sensory_score\": 0-100, \
         \"interpreted_as\": \"brief human summary\"}}\n\
         Query: {}",
        body.query
    );

    let gemini_req = serde_json::json!({
        "contents": [{ "parts": [{ "text": prompt }] }],
        "generation_config": { "max_output_tokens": 300, "temperature": 0.1 }
    });

    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.0-flash:generateContent?key={}",
        api_key
    );

    let resp = match state.http.post(&url).json(&gemini_req).send().await {
        Ok(r) => r,
        Err(e) => {
            tracing::error!("gemini nl search error: {}", e);
            return HttpResponse::InternalServerError().finish();
        }
    };

    let data: serde_json::Value = resp.json().await.unwrap_or_default();
    let raw_text = data["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .unwrap_or("{}");

    let clean = raw_text
        .trim()
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim();

    let filters: serde_json::Value = serde_json::from_str(clean).unwrap_or_default();

    // now run the actual location query with parsed filters
    let max_score = filters["max_sensory_score"].as_i64().unwrap_or(60) as i32;
    let radius_m = 3000i64;
    let interpreted_as = filters["interpreted_as"].as_str().unwrap_or(&body.query).to_string();

    let filter = mongodb::bson::doc! {
        "coordinates": {
            "$nearSphere": {
                "$geometry": { "type": "Point", "coordinates": [body.lng, body.lat] },
                "$maxDistance": radius_m
            }
        },
        "live_scores.overall": { "$lte": max_score }
    };

    use futures::TryStreamExt;
    let mut cursor = state.mongo
        .database("neuronavigator")
        .collection::<crate::models::Location>("locations")
        .find(filter, mongodb::options::FindOptions::builder().limit(10).build())
        .await
        .unwrap();

    let mut locations = vec![];
    while let Ok(Some(loc)) = cursor.try_next().await {
        locations.push(serde_json::json!({
            "id": loc.id.map(|o| o.to_hex()),
            "name": loc.name,
            "category": loc.category,
            "lat": loc.coordinates.coordinates[1],
            "lng": loc.coordinates.coordinates[0],
            "current_score": loc.live_scores.overall,
            "score_label": crate::models::score_to_label(loc.live_scores.overall)
        }));
    }

    HttpResponse::Ok().json(serde_json::json!({
        "locations": locations,
        "interpreted_as": interpreted_as
    }))
}

#[post("/ai/briefing")]
pub async fn get_briefing(
    body: web::Json<BriefingRequest>,
    state: web::Data<AppState>,
) -> HttpResponse {
    let api_key = &state.config.gemini_api_key;

    let reports_summary = body.recent_reports.iter()
        .take(10)
        .map(|r| format!(
            "sound={}, crowd={}, lighting={}, score={}",
            r["sound_level"].as_str().unwrap_or("?"),
            r["crowd_level"].as_str().unwrap_or("?"),
            r["lighting_type"].as_str().unwrap_or("?"),
            r["sensory_score"].as_i64().unwrap_or(0)
        ))
        .collect::<Vec<_>>()
        .join("; ");

    let prompt = format!(
        "Write a 2-sentence sensory briefing for a neurodivergent person visiting this location. \
         Be specific and reassuring. No fluff or filler. Use plain language.\n\
         Recent reports: {}",
        if reports_summary.is_empty() { "no recent data".to_string() } else { reports_summary }
    );

    let gemini_req = serde_json::json!({
        "contents": [{ "parts": [{ "text": prompt }] }],
        "generation_config": { "max_output_tokens": 120, "temperature": 0.5 }
    });

    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.0-flash:generateContent?key={}",
        api_key
    );

    let resp = match state.http.post(&url).json(&gemini_req).send().await {
        Ok(r) => r,
        Err(_) => return HttpResponse::InternalServerError().finish(),
    };

    let data: serde_json::Value = resp.json().await.unwrap_or_default();
    let briefing = data["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .unwrap_or("No briefing available yet.")
        .to_string();

    HttpResponse::Ok().json(serde_json::json!({ "briefing": briefing }))
}
