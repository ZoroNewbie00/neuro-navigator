use actix_web::{post, web, HttpResponse};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use redis::AsyncCommands;

use crate::db::AppState;
use crate::middleware::auth::AuthUser;

#[derive(Deserialize)]
pub struct ChatRequest {
    pub message: String,
    pub history: Vec<HistoryMessage>,
}

#[derive(Deserialize, Serialize, Clone)]
pub struct HistoryMessage {
    pub role: String,
    pub content: String,
}

#[derive(Serialize)]
pub struct ChatResponse {
    pub message: String,
    pub tool_calls_made: Vec<String>,
    pub location_ids: Vec<String>,
}

#[post("/chat")]
pub async fn chat_message(
    body: web::Json<ChatRequest>,
    auth: AuthUser,
    state: web::Data<AppState>,
) -> HttpResponse {
    let user_profile = get_user_profile(&state, auth.user_id).await;
    let user_location = get_user_location(&state, auth.user_id).await;
    let system_prompt = build_system_prompt(&user_profile, user_location);

    let mut messages: Vec<serde_json::Value> = body.history.iter().map(|m| {
        serde_json::json!({
            "role": m.role,
            "parts": [{ "text": m.content }]
        })
    }).collect();

    messages.push(serde_json::json!({
        "role": "user",
        "parts": [{ "text": body.message }]
    }));

    let tools = crate::chatbot::tools::get_tool_declarations();

    let response = crate::chatbot::handler::agentic_loop(
        messages,
        system_prompt,
        tools,
        auth.user_id,
        &state,
    ).await;

    match response {
        Ok(r) => HttpResponse::Ok().json(ChatResponse {
            message: r.text,
            tool_calls_made: r.tools_used,
            location_ids: r.location_ids,
        }),
        Err(e) => {
            tracing::error!("chat error: {}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "message": "I'm having trouble right now. Please try again in a moment.",
                "tool_calls_made": [],
                "location_ids": []
            }))
        }
    }
}

async fn get_user_profile(state: &AppState, user_id: Uuid) -> serde_json::Value {
    let mut redis = state.redis.clone();
    let cache_key = format!("profile:{}", user_id);

    if let Ok(raw) = redis.get::<_, String>(&cache_key).await {
        if let Ok(v) = serde_json::from_str(&raw) {
            return v;
        }
    }

    let profile = state.mongo
        .database("neuronavigator")
        .collection::<mongodb::bson::Document>("users")
        .find_one(mongodb::bson::doc! { "id": user_id.to_string() }, None)
        .await
        .ok()
        .flatten()
        .and_then(|d| mongodb::bson::to_document(&d).ok())
        .map(|d| serde_json::to_value(d).unwrap_or_default())
        .unwrap_or(serde_json::json!({
            "username": "there",
            "sensory_preferences": {
                "avoid": [],
                "prefer": [],
                "sensitivities": []
            }
        }));

    let _ = redis.set_ex::<_, _, ()>(
        &cache_key,
        serde_json::to_string(&profile).unwrap_or_default(),
        300,
    ).await;

    profile
}

async fn get_user_location(state: &AppState, user_id: Uuid) -> Option<(f64, f64)> {
    let mut redis = state.redis.clone();
    let key = format!("live_location:{}", user_id);

    redis.get::<_, String>(&key)
        .await
        .ok()
        .and_then(|s| serde_json::from_str::<crate::models::LocationPing>(&s).ok())
        .map(|p| (p.lat, p.lng))
}

fn build_system_prompt(profile: &serde_json::Value, location: Option<(f64, f64)>) -> String {
    let username = profile["username"].as_str().unwrap_or("there");
    let avoid = profile["sensory_preferences"]["avoid"]
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>().join(", "))
        .unwrap_or_default();
    let prefer = profile["sensory_preferences"]["prefer"]
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>().join(", "))
        .unwrap_or_default();

    let loc_str = location
        .map(|(lat, lng)| format!("({:.4}, {:.4})", lat, lng))
        .unwrap_or_else(|| "Mumbai (approximate)".to_string());

    let now = chrono::Local::now();

    format!(
        "You are the Neuro Navigator assistant — a calm, supportive guide \
helping neurodivergent users (Autism, ADHD, PTSD, SPD) plan their outings \
in a way that avoids sensory overload. Be warm but concise. Short sentences. \
Never overwhelming.

User: {}
Location: {}
Time: {} ({})
Avoid: {}
Prefer: {}

Always use real tool data — never guess about locations or sensory scores. \
Call tools first, then answer from what they return. \
For multi-stop plans check scores for ALL stops before confirming. \
Keep responses under 130 words. Use bullets for itineraries. \
Mention the sensory score when recommending somewhere. \
If a place scores above 60, flag it gently.",
        username,
        loc_str,
        now.format("%I:%M %p"),
        now.format("%A"),
        if avoid.is_empty() { "nothing specified".to_string() } else { avoid },
        if prefer.is_empty() { "nothing specified".to_string() } else { prefer },
    )
}
