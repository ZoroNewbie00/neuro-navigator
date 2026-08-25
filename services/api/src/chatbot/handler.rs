use anyhow::Result;
use serde_json::{json, Value};
use uuid::Uuid;
use redis::AsyncCommands;
use futures::TryStreamExt;
use mongodb::bson::doc;

use crate::db::AppState;

pub struct AgentResponse {
    pub text: String,
    pub tools_used: Vec<String>,
    pub location_ids: Vec<String>,
}

pub async fn agentic_loop(
    mut messages: Vec<Value>,
    system_prompt: String,
    tools: Vec<Value>,
    user_id: Uuid,
    state: &AppState,
) -> Result<AgentResponse> {
    let mut tools_used: Vec<String> = vec![];
    let mut location_ids: Vec<String> = vec![];
    let api_key = &state.config.gemini_api_key;

    // cap at 5 tool call rounds to avoid infinite loops
    for _round in 0..5 {
        let request_body = json!({
            "system_instruction": { "parts": [{ "text": system_prompt }] },
            "contents": messages,
            "tools": [{ "function_declarations": tools }],
            "tool_config": { "function_calling_config": { "mode": "AUTO" } },
            "generation_config": {
                "max_output_tokens": 1024,
                "temperature": 0.4
            }
        });

        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.0-flash:generateContent?key={}",
            api_key
        );

        let response = state.http
            .post(&url)
            .json(&request_body)
            .send()
            .await?
            .json::<Value>()
            .await?;

        let candidate = &response["candidates"][0]["content"];
        let parts = candidate["parts"].as_array().cloned().unwrap_or_default();

        // check if any part is a function call
        let has_function_calls = parts.iter().any(|p| p["functionCall"].is_object());

        // Gemini reports finishReason STOP on tool-call turns as well, so it
        // must not gate this branch — including it made the tool execution
        // below unreachable and the agent never touched the database.
        if !has_function_calls {
            // extract final text
            let text = parts.iter()
                .filter_map(|p| p["text"].as_str())
                .collect::<Vec<_>>()
                .join("");

            return Ok(AgentResponse {
                text: if text.is_empty() {
                    "I couldn't find any relevant places with recent data. Try adjusting your filters.".to_string()
                } else {
                    text
                },
                tools_used,
                location_ids,
            });
        }

        // add model response to history
        messages.push(json!({ "role": "model", "parts": parts }));

        // execute each function call
        let mut function_responses: Vec<Value> = vec![];

        for part in candidate["parts"].as_array().unwrap_or(&vec![]) {
            if let Some(fc) = part["functionCall"].as_object() {
                let name = fc["name"].as_str().unwrap_or("").to_string();
                let args = &fc["args"];

                tools_used.push(name.clone());

                let result = execute_tool(&name, args, user_id, state, &mut location_ids).await;

                function_responses.push(json!({
                    "functionResponse": {
                        "name": name,
                        "response": { "result": result }
                    }
                }));
            }
        }

        messages.push(json!({ "role": "user", "parts": function_responses }));
    }

    Ok(AgentResponse {
        text: "I hit my thinking limit on that one. Try a simpler query.".to_string(),
        tools_used,
        location_ids,
    })
}

async fn execute_tool(
    name: &str,
    args: &Value,
    user_id: Uuid,
    state: &AppState,
    location_ids: &mut Vec<String>,
) -> String {
    match name {
        "query_nearby_locations" => {
            let categories: Vec<String> = args["categories"]
                .as_array()
                .unwrap_or(&vec![])
                .iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect();

            let max_score = args["max_sensory_score"].as_i64().unwrap_or(70) as i32;
            let radius_m = args["radius_km"].as_f64().unwrap_or(3.0) * 1000.0;

            // get user's last known location
            let (user_lat, user_lng) = get_user_coords(state, user_id).await;

            let mut filter = doc! {
                "coordinates": {
                    "$nearSphere": {
                        "$geometry": { "type": "Point", "coordinates": [user_lng, user_lat] },
                        "$maxDistance": radius_m as i64
                    }
                },
                "live_scores.overall": { "$lte": max_score }
            };

            if !categories.is_empty() {
                filter.insert("category", doc! { "$in": &categories });
            }

            let db = state.mongo.database("neuronavigator");
            let mut cursor = match db
                .collection::<crate::models::Location>("locations")
                .find(filter, mongodb::options::FindOptions::builder().limit(8).build())
                .await
            {
                Ok(c) => c,
                Err(e) => return format!("database error: {}", e),
            };

            let mut results = vec![];
            while let Ok(Some(loc)) = cursor.try_next().await {
                let id = loc.id.map(|o| o.to_hex()).unwrap_or_default();
                location_ids.push(id.clone());
                let [lng, lat] = loc.coordinates.coordinates;
                let dist = haversine_m(user_lat, user_lng, lat, lng);
                results.push(format!(
                    "• {} ({}): score {}/100 {} — {:.0}m away",
                    loc.name, loc.category, loc.live_scores.overall,
                    crate::models::score_to_label(loc.live_scores.overall),
                    dist
                ));
            }

            if results.is_empty() {
                return "No locations found matching those criteria nearby.".to_string();
            }

            results.join("\n")
        }

        "get_live_sensory_score" => {
            let name = args["location_name"].as_str().unwrap_or("");
            let db = state.mongo.database("neuronavigator");

            let loc = db.collection::<crate::models::Location>("locations")
                .find_one(
                    doc! { "name": { "$regex": name, "$options": "i" } },
                    None,
                )
                .await
                .ok()
                .flatten();

            match loc {
                Some(l) => {
                    if let Some(id) = &l.id {
                        location_ids.push(id.to_hex());
                    }
                    let last = l.live_scores.last_updated
                        .map(|t| {
                            let mins = (chrono::Utc::now() - t).num_minutes();
                            if mins < 60 { format!("{}m ago", mins) } else { format!("{}h ago", mins / 60) }
                        })
                        .unwrap_or_else(|| "unknown".to_string());

                    format!(
                        "{}: current score {}/100 ({}). Last updated {}.",
                        l.name, l.live_scores.overall,
                        crate::models::score_to_label(l.live_scores.overall),
                        last
                    )
                }
                None => format!("No location named '{}' found in the database.", name),
            }
        }

        "get_location_trend" => {
            let loc_name = args["location_name"].as_str().unwrap_or("");

            // call ml service
            let url = format!("{}/trends/by-name/{}", state.config.ml_service_url, 
                urlencoding::encode(loc_name));

            match state.http.get(&url).send().await {
                Ok(r) if r.status().is_success() => {
                    r.text().await.unwrap_or_else(|_| "trend data unavailable".to_string())
                }
                _ => "trend data not yet available for this location (needs more reports)".to_string()
            }
        }

        "get_user_favourites" => {
            let max_score = args["max_score_filter"].as_i64().map(|s| s as i32);
            let db = state.mongo.database("neuronavigator");

            let filter = doc! { "user_id": user_id.to_string() };
            let mut cursor = match db.collection::<crate::models::Favourite>("favourites")
                .find(filter, None).await
            {
                Ok(c) => c,
                Err(_) => return "couldn't load your favourites".to_string(),
            };

            let mut results = vec![];
            while let Ok(Some(fav)) = cursor.try_next().await {
                // get current score
                let score = if let Ok(oid) = mongodb::bson::oid::ObjectId::parse_str(&fav.location_id) {
                    db.collection::<crate::models::Location>("locations")
                        .find_one(doc! { "_id": oid }, None)
                        .await.ok().flatten()
                        .map(|l| l.live_scores.overall).unwrap_or(50)
                } else { 50 };

                if let Some(max) = max_score {
                    if score > max { continue; }
                }

                location_ids.push(fav.location_id.clone());
                results.push(format!(
                    "★ {} ({}): score {}/100 {}{}",
                    fav.location_name, fav.category, score,
                    crate::models::score_to_label(score),
                    fav.personal_note.map(|n| format!(" — note: {}", n)).unwrap_or_default()
                ));
            }

            if results.is_empty() {
                return "no starred locations yet".to_string();
            }
            results.join("\n")
        }

        "plan_quiet_route" => {
            let from = args["from_place"].as_str().unwrap_or("");
            let to   = args["to_place"].as_str().unwrap_or("");

            let url = format!(
                "{}/routes/quiet?from_place={}&to_place={}",
                state.config.ml_service_url,
                urlencoding::encode(from),
                urlencoding::encode(to)
            );

            match state.http.get(&url).send().await {
                Ok(r) if r.status().is_success() => {
                    let data: Value = r.json().await.unwrap_or_default();
                    format!(
                        "Quiet route from {} to {}: {}% quieter than direct path. Walk time ~{} min.",
                        from, to,
                        data["noise_saved_pct"].as_i64().unwrap_or(0),
                        data["duration_min"].as_i64().unwrap_or(0)
                    )
                }
                _ => format!("route planning between {} and {} unavailable right now", from, to)
            }
        }

        "get_calm_feed" => {
            let limit = args["limit"].as_i64().unwrap_or(5) as usize;
            let mut redis = state.redis.clone();

            let calm: Vec<(String, f64)> = redis::cmd("ZRANGEBYSCORE")
                .arg("calm_locations_live")
                .arg(0).arg(100)
                .arg("WITHSCORES")
                .arg("LIMIT").arg(0).arg(limit as i64)
                .query_async(&mut redis)
                .await
                .unwrap_or_default();

            if calm.is_empty() {
                return "no live check-ins yet — try again in a bit".to_string();
            }

            calm.iter().enumerate()
                .map(|(i, (id, score))| {
                    location_ids.push(id.clone());
                    format!("{}. location {} — score {:.0}/100", i + 1, id, score)
                })
                .collect::<Vec<_>>()
                .join("\n")
        }

        _ => format!("unknown tool: {}", name),
    }
}

async fn get_user_coords(state: &AppState, user_id: Uuid) -> (f64, f64) {
    let mut redis = state.redis.clone();
    let key = format!("live_location:{}", user_id);

    redis.get::<_, String>(&key)
        .await
        .ok()
        .and_then(|s| serde_json::from_str::<crate::models::LocationPing>(&s).ok())
        .map(|p| (p.lat, p.lng))
        // default to central Mumbai
        .unwrap_or((19.0760, 72.8777))
}

fn haversine_m(lat1: f64, lng1: f64, lat2: f64, lng2: f64) -> f64 {
    let r = 6371000.0_f64;
    let dlat = (lat2 - lat1).to_radians();
    let dlng = (lng2 - lng1).to_radians();
    let a = (dlat / 2.0).sin().powi(2)
        + lat1.to_radians().cos() * lat2.to_radians().cos() * (dlng / 2.0).sin().powi(2);
    r * 2.0 * a.sqrt().atan2((1.0 - a).sqrt())
}
