use actix_web::{get, post, web, HttpResponse};
use mongodb::bson::doc;
use serde::{Deserialize, Serialize};

use crate::db::AppState;
use crate::middleware::auth::AuthUser;

#[derive(Deserialize)]
pub struct UpsertProfileRequest {
    pub username: String,
    pub email: String,
    pub sensory_preferences: crate::models::SensoryPreferences,
}

#[derive(Deserialize)]
pub struct PushSubscribeRequest {
    pub endpoint: String,
    pub keys: serde_json::Value,
}

#[post("/users/profile")]
pub async fn upsert_profile(
    body: web::Json<UpsertProfileRequest>,
    auth: AuthUser,
    state: web::Data<AppState>,
) -> HttpResponse {
    let doc = doc! {
        "$set": {
            "id": auth.user_id.to_string(),
            "clerk_id": &auth.clerk_id,
            "username": &body.username,
            "email": &body.email,
            "sensory_preferences": {
                "avoid": &body.sensory_preferences.avoid,
                "prefer": &body.sensory_preferences.prefer,
                "sensitivities": &body.sensory_preferences.sensitivities
            }
        }
    };

    let _ = state.mongo
        .database("neuronavigator")
        .collection::<mongodb::bson::Document>("users")
        .update_one(
            doc! { "clerk_id": &auth.clerk_id },
            doc,
            mongodb::options::UpdateOptions::builder().upsert(true).build(),
        )
        .await;

    // also ensure neo4j User node exists
    let _ = state.neo4j.run(
        neo4rs::query("MERGE (u:User {id: $uid}) SET u.username = $name")
            .param("uid", auth.user_id.to_string())
            .param("name", body.username.clone()),
    ).await;

    // invalidate cache
    let mut redis = state.redis.clone();
    let _: redis::RedisResult<()> = redis::cmd("DEL")
        .arg(format!("profile:{}", auth.user_id))
        .query_async(&mut redis)
        .await;

    HttpResponse::Ok().json(serde_json::json!({ "updated": true }))
}

#[get("/users/profile")]
pub async fn get_profile(
    auth: AuthUser,
    state: web::Data<AppState>,
) -> HttpResponse {
    let doc = state.mongo
        .database("neuronavigator")
        .collection::<mongodb::bson::Document>("users")
        .find_one(doc! { "clerk_id": &auth.clerk_id }, None)
        .await
        .ok()
        .flatten();

    match doc {
        Some(d) => HttpResponse::Ok().json(d),
        None => HttpResponse::NotFound().json(serde_json::json!({ "error": "profile not found" })),
    }
}

#[post("/users/push-subscribe")]
pub async fn subscribe_push(
    body: web::Json<PushSubscribeRequest>,
    auth: AuthUser,
    state: web::Data<AppState>,
) -> HttpResponse {
    let sub_doc = doc! {
        "user_id": auth.user_id.to_string(),
        "endpoint": &body.endpoint,
        "keys": mongodb::bson::to_bson(&body.keys).unwrap_or_default(),
        "created_at": chrono::Utc::now().to_rfc3339()
    };

    let _ = state.mongo
        .database("neuronavigator")
        .collection::<mongodb::bson::Document>("push_subscriptions")
        .replace_one(
            doc! { "user_id": auth.user_id.to_string() },
            sub_doc,
            mongodb::options::ReplaceOptions::builder().upsert(true).build(),
        )
        .await;

    HttpResponse::Ok().json(serde_json::json!({ "subscribed": true }))
}
