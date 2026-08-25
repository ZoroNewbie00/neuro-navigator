use actix_web::{delete, get, post, web, HttpResponse};
use chrono::Utc;
use mongodb::bson::doc;
use futures::TryStreamExt;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::AppState;
use crate::middleware::auth::AuthUser;
use crate::models::{Favourite, AlertPrefs};

#[derive(Deserialize)]
pub struct AddFavouriteRequest {
    pub location_id: String,
    pub personal_note: Option<String>,
    pub alert_prefs: Option<AlertPrefs>,
}

#[derive(Serialize)]
struct FavouriteWithScore {
    location_id: String,
    location_name: String,
    category: String,
    lat: f64,
    lng: f64,
    current_score: i32,
    score_label: String,
    personal_note: Option<String>,
    typical_quiet_window: Option<String>,
    added_at: String,
}

#[post("/favourites")]
pub async fn add_favourite(
    body: web::Json<AddFavouriteRequest>,
    auth: AuthUser,
    state: web::Data<AppState>,
) -> HttpResponse {
    let db = state.mongo.database("neuronavigator");

    // get location info first
    let oid = match mongodb::bson::oid::ObjectId::parse_str(&body.location_id) {
        Ok(o) => o,
        Err(_) => return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "invalid location id"
        })),
    };

    let loc = db.collection::<crate::models::Location>("locations")
        .find_one(doc! { "_id": oid }, None)
        .await
        .ok()
        .flatten();

    let (location_name, category) = match loc {
        Some(l) => (l.name, l.category),
        None => return HttpResponse::NotFound().json(serde_json::json!({
            "error": "location not found"
        })),
    };

    let fav = mongodb::bson::to_document(&Favourite {
        user_id: auth.user_id,
        location_id: body.location_id.clone(),
        location_name,
        category,
        personal_note: body.personal_note.clone(),
        alert_prefs: body.alert_prefs.clone().unwrap_or_default(),
        added_at: Utc::now(),
    }).unwrap_or_default();

    match db.collection::<mongodb::bson::Document>("favourites")
        .replace_one(
            doc! { "user_id": auth.user_id.to_string(), "location_id": &body.location_id },
            fav,
            mongodb::options::ReplaceOptions::builder().upsert(true).build(),
        )
        .await
    {
        Ok(_) => {
            // kafka event so neo4j can track FAVOURITED edge
            state.publish(
                "favourites.events",
                &auth.user_id.to_string(),
                &serde_json::json!({
                    "user_id": auth.user_id,
                    "location_id": body.location_id,
                    "action": "add"
                }).to_string(),
            ).await;

            HttpResponse::Created().json(serde_json::json!({ "favourited": true }))
        }
        Err(e) => {
            tracing::error!("add favourite error: {}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

#[delete("/favourites/{location_id}")]
pub async fn remove_favourite(
    path: web::Path<String>,
    auth: AuthUser,
    state: web::Data<AppState>,
) -> HttpResponse {
    let location_id = path.into_inner();

    let _ = state.mongo.database("neuronavigator")
        .collection::<mongodb::bson::Document>("favourites")
        .delete_one(
            doc! { "user_id": auth.user_id.to_string(), "location_id": &location_id },
            None,
        )
        .await;

    state.publish(
        "favourites.events",
        &auth.user_id.to_string(),
        &serde_json::json!({
            "user_id": auth.user_id,
            "location_id": location_id,
            "action": "remove"
        }).to_string(),
    ).await;

    HttpResponse::Ok().json(serde_json::json!({ "removed": true }))
}

#[get("/favourites")]
pub async fn get_favourites(
    auth: AuthUser,
    state: web::Data<AppState>,
) -> HttpResponse {
    let db = state.mongo.database("neuronavigator");

    let mut cursor = match db
        .collection::<Favourite>("favourites")
        .find(
            doc! { "user_id": auth.user_id.to_string() },
            mongodb::options::FindOptions::builder()
                .sort(doc! { "added_at": -1 })
                .build(),
        )
        .await
    {
        Ok(c) => c,
        Err(e) => {
            tracing::error!("get favourites error: {}", e);
            return HttpResponse::InternalServerError().finish();
        }
    };

    let mut results: Vec<FavouriteWithScore> = vec![];

    while let Ok(Some(fav)) = cursor.try_next().await {
        // get current live score from mongo
        let (score, lat, lng) = if let Ok(oid) = mongodb::bson::oid::ObjectId::parse_str(&fav.location_id) {
            db.collection::<crate::models::Location>("locations")
                .find_one(doc! { "_id": oid }, None)
                .await
                .ok()
                .flatten()
                .map(|l| (l.live_scores.overall, l.coordinates.coordinates[1], l.coordinates.coordinates[0]))
                .unwrap_or((50, 0.0, 0.0))
        } else {
            (50, 0.0, 0.0)
        };

        results.push(FavouriteWithScore {
            location_id: fav.location_id,
            location_name: fav.location_name,
            category: fav.category,
            lat,
            lng,
            current_score: score,
            score_label: crate::models::score_to_label(score).to_string(),
            personal_note: fav.personal_note,
            typical_quiet_window: None, // populated by ML service if needed
            added_at: fav.added_at.to_rfc3339(),
        });
    }

    // sort calmest first
    results.sort_by_key(|r| r.current_score);

    HttpResponse::Ok().json(results)
}
