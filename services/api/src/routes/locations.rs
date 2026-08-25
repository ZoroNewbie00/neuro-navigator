use actix_web::{get, web, HttpResponse};
use mongodb::bson::doc;
use serde::{Deserialize, Serialize};
use futures::TryStreamExt;
use redis::AsyncCommands;

use crate::db::AppState;
use crate::models::{Location, score_to_label};

#[derive(Deserialize)]
pub struct NearbyQuery {
    pub lat: f64,
    pub lng: f64,
    pub radius_km: Option<f64>,
    pub sound: Option<String>,
    pub lighting: Option<String>,
    pub crowd: Option<String>,
    pub max_score: Option<i32>,
    pub category: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct LocationResponse {
    id: String,
    name: String,
    category: String,
    lat: f64,
    lng: f64,
    address: Option<String>,
    current_score: i32,
    score_label: String,
    active_tags: Vec<SensoryTag>,
    distance_m: Option<f64>,
    last_report_ago: Option<String>,
    ai_briefing: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct SensoryTag {
    icon: String,
    label: String,
}

#[get("/locations")]
pub async fn get_locations(
    query: web::Query<NearbyQuery>,
    state: web::Data<AppState>,
) -> HttpResponse {
    let radius_m = query.radius_km.unwrap_or(2.5) * 1000.0;
    let max_score = query.max_score.unwrap_or(100);

    // cache key based on rough geohash + filters
    let cache_key = format!(
        "locs:{:.3}:{:.3}:{}:{}:{}:{}:{}",
        query.lat, query.lng,
        query.radius_km.unwrap_or(2.5),
        query.sound.as_deref().unwrap_or(""),
        query.lighting.as_deref().unwrap_or(""),
        query.crowd.as_deref().unwrap_or(""),
        max_score
    );

    let mut redis = state.redis.clone();

    if let Ok(cached) = redis.get::<_, String>(&cache_key).await {
        if let Ok(v) = serde_json::from_str::<Vec<LocationResponse>>(&cached) {
            return HttpResponse::Ok().json(v);
        }
    }

    let mut filter = doc! {
        "coordinates": {
            "$nearSphere": {
                "$geometry": {
                    "type": "Point",
                    "coordinates": [query.lng, query.lat]
                },
                "$maxDistance": radius_m as i64
            }
        },
        "live_scores.overall": { "$lte": max_score }
    };

    if let Some(cat) = &query.category {
        filter.insert("category", cat.as_str());
    }

    let locations_col = state.mongo
        .database("neuronavigator")
        .collection::<Location>("locations");

    let mut cursor = match locations_col.find(filter, None).await {
        Ok(c) => c,
        Err(e) => {
            tracing::error!("mongo query failed: {}", e);
            return HttpResponse::InternalServerError().finish();
        }
    };

    let mut results: Vec<LocationResponse> = vec![];

    while let Ok(Some(loc)) = cursor.try_next().await {
        let id = loc.id.map(|o| o.to_hex()).unwrap_or_default();
        let [lng, lat] = loc.coordinates.coordinates;
        let score = loc.live_scores.overall;

        // compute distance
        let dist = haversine_m(query.lat, query.lng, lat, lng);

        let tags = build_tags(&loc.live_scores);

        results.push(LocationResponse {
            id,
            name: loc.name,
            category: loc.category,
            lat,
            lng,
            address: loc.address,
            current_score: score,
            score_label: score_to_label(score).to_string(),
            active_tags: tags,
            distance_m: Some(dist),
            last_report_ago: loc.live_scores.last_updated.map(|t| {
                let mins = (chrono::Utc::now() - t).num_minutes();
                if mins < 60 { format!("{}m ago", mins) }
                else { format!("{}h ago", mins / 60) }
            }),
            ai_briefing: None,
        });
    }

    // sort by distance
    results.sort_by(|a, b| {
        a.distance_m.unwrap_or(f64::MAX)
            .partial_cmp(&b.distance_m.unwrap_or(f64::MAX))
            .unwrap()
    });

    let _ = redis.set_ex::<_, _, ()>(
        &cache_key,
        serde_json::to_string(&results).unwrap_or_default(),
        90,
    ).await;

    HttpResponse::Ok().json(results)
}

#[get("/locations/{id}")]
pub async fn get_location_by_id(
    path: web::Path<String>,
    state: web::Data<AppState>,
) -> HttpResponse {
    let id = path.into_inner();
    let oid = match mongodb::bson::oid::ObjectId::parse_str(&id) {
        Ok(o) => o,
        Err(_) => return HttpResponse::BadRequest().finish(),
    };

    let col = state.mongo
        .database("neuronavigator")
        .collection::<Location>("locations");

    match col.find_one(doc! { "_id": oid }, None).await {
        Ok(Some(loc)) => HttpResponse::Ok().json(loc),
        Ok(None) => HttpResponse::NotFound().finish(),
        Err(e) => {
            tracing::error!("get location error: {}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

fn haversine_m(lat1: f64, lng1: f64, lat2: f64, lng2: f64) -> f64 {
    let r = 6371000.0_f64;
    let dlat = (lat2 - lat1).to_radians();
    let dlng = (lng2 - lng1).to_radians();
    let a = (dlat / 2.0).sin().powi(2)
        + lat1.to_radians().cos() * lat2.to_radians().cos() * (dlng / 2.0).sin().powi(2);
    r * 2.0 * a.sqrt().atan2((1.0 - a).sqrt())
}

fn build_tags(scores: &crate::models::LiveScores) -> Vec<SensoryTag> {
    let mut tags = vec![];
    if scores.sound <= 2.0 {
        tags.push(SensoryTag { icon: "🔇".into(), label: "Quiet".into() });
    } else if scores.sound >= 4.0 {
        tags.push(SensoryTag { icon: "🔊".into(), label: "Loud".into() });
    }
    if scores.lighting <= 1.5 {
        tags.push(SensoryTag { icon: "☀️".into(), label: "Natural light".into() });
    } else if scores.lighting >= 3.5 {
        tags.push(SensoryTag { icon: "💡".into(), label: "Bright".into() });
    }
    if scores.crowd <= 2.0 {
        tags.push(SensoryTag { icon: "🧘".into(), label: "Uncrowded".into() });
    } else if scores.crowd >= 4.0 {
        tags.push(SensoryTag { icon: "👥".into(), label: "Crowded".into() });
    }
    tags
}
