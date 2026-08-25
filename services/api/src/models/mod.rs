use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SensoryReport {
    pub report_id: Uuid,
    pub location_id: String,
    pub user_id: Uuid,
    pub sound_level: String,
    pub lighting_type: String,
    pub crowd_level: String,
    pub fragrance_level: String,
    pub sensory_score: i32,
    pub notes: Option<String>,
    pub reported_at: DateTime<Utc>,
    pub confirmations: i32,
    pub disputes: i32,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NewReportRequest {
    pub location_id: String,
    pub sound_level: String,
    pub lighting_type: String,
    pub crowd_level: String,
    pub fragrance_level: String,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Location {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<mongodb::bson::oid::ObjectId>,
    pub name: String,
    pub category: String,
    pub coordinates: GeoPoint,
    pub address: Option<String>,
    pub attributes: serde_json::Value,
    pub live_scores: LiveScores,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GeoPoint {
    #[serde(rename = "type")]
    pub geo_type: String,
    pub coordinates: [f64; 2],
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LiveScores {
    pub sound: f64,
    pub crowd: f64,
    pub lighting: f64,
    pub overall: i32,
    pub last_updated: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UserProfile {
    pub id: Uuid,
    pub clerk_id: String,
    pub username: String,
    pub email: String,
    pub sensory_preferences: SensoryPreferences,
    pub guardian_settings: Option<GuardianSettings>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct SensoryPreferences {
    pub avoid: Vec<String>,
    pub prefer: Vec<String>,
    pub sensitivities: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GuardianSettings {
    pub enabled: bool,
    pub guardian_name: String,
    pub guardian_phone: String,
    pub permissions: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Favourite {
    pub user_id: Uuid,
    pub location_id: String,
    pub location_name: String,
    pub category: String,
    pub personal_note: Option<String>,
    pub alert_prefs: AlertPrefs,
    pub added_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct AlertPrefs {
    pub notify_if_crowd_above: Option<String>,
    pub notify_if_sound_above: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LocationPing {
    pub session_id: Uuid,
    pub lat: f64,
    pub lng: f64,
    pub accuracy_m: Option<f32>,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SensoryReportEvent {
    pub report_id: Uuid,
    pub location_id: String,
    pub user_id: Uuid,
    pub location_name: String,
    pub sensory_score: i32,
    pub crowd_level: String,
    pub sound_level: String,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PanicEvent {
    pub user_id: Uuid,
    pub user_name: String,
    pub lat: Option<f64>,
    pub lng: Option<f64>,
    pub maps_link: Option<String>,
    pub guardian_phone: String,
    pub triggered_at: DateTime<Utc>,
}

pub fn compute_sensory_score(sound: &str, crowd: &str, lighting: &str, fragrance: &str) -> i32 {
    let sound_score = match sound {
        "silent" => 0,
        "quiet" => 10,
        "low_hum" => 20,
        "moderate" => 40,
        "loud" => 65,
        "sudden_noises" => 80,
        _ => 30,
    };
    let crowd_score = match crowd {
        "empty" => 0,
        "spaced" => 10,
        "moderate" => 25,
        "crowded" => 50,
        "packed" => 70,
        _ => 20,
    };
    let lighting_score = match lighting {
        "natural" => 0,
        "dim" => 5,
        "bright" => 20,
        "fluorescent" => 35,
        "flickering" => 50,
        _ => 15,
    };
    let fragrance_score = match fragrance {
        "none" => 0,
        "mild" => 5,
        "moderate" => 15,
        "strong" => 30,
        "overwhelming" => 45,
        _ => 10,
    };

    ((sound_score + crowd_score + lighting_score + fragrance_score) as f32 / 4.0 * 1.2)
        .min(100.0) as i32
}

pub fn score_to_label(score: i32) -> &'static str {
    match score {
        0..=25 => "Very Calm",
        26..=45 => "Calm",
        46..=65 => "Moderate",
        66..=80 => "Busy",
        _ => "Overwhelming",
    }
}
