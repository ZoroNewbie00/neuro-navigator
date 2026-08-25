use scylla::Session;
use std::sync::Arc;
use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::models::SensoryReport;

pub struct CassandraDb {
    pub session: Arc<Session>,
}

impl CassandraDb {
    pub fn new(session: Arc<Session>) -> Self {
        CassandraDb { session }
    }

    pub async fn get_recent_reports(
        &self,
        location_id: Uuid,
        hours_back: i64,
    ) -> anyhow::Result<Vec<serde_json::Value>> {
        let now = Utc::now();
        let today = now.date_naive().to_string();

        let cql = "SELECT report_id, sound_level, lighting_type, crowd_level, \
                   fragrance_level, sensory_score, notes, reported_at, confirmations \
                   FROM sensory_reports \
                   WHERE location_id = ? AND report_date = ? \
                   LIMIT 20";

        let result = self.session.query(cql, (location_id, today)).await?;

        let rows = result
            .rows_typed_or_empty::<(Uuid, String, String, String, String, i32, String, i64, i32)>()
            .filter_map(|r| r.ok())
            .map(|(rid, sound, light, crowd, frag, score, notes, ts, confirms)| {
                let mins_ago = (now.timestamp_millis() - ts) / 60_000;
                let time_ago = if mins_ago < 60 {
                    format!("{}m ago", mins_ago)
                } else {
                    format!("{}h ago", mins_ago / 60)
                };

                serde_json::json!({
                    "report_id": rid,
                    "sound_level": sound,
                    "lighting_type": light,
                    "crowd_level": crowd,
                    "fragrance_level": frag,
                    "sensory_score": score,
                    "notes": if notes.is_empty() { serde_json::Value::Null } else { serde_json::json!(notes) },
                    "reported_at": time_ago,
                    "confirmations": confirms
                })
            })
            .filter(|r| {
                // only return reports within hours_back window
                let ts = r["reported_at"].as_str().map(|s| {
                    s.trim_end_matches(" ago")
                        .trim_end_matches('h')
                        .trim_end_matches('m')
                        .parse::<i64>()
                        .unwrap_or(999)
                }).unwrap_or(999);
                ts < hours_back * 60 // convert hours to minutes
            })
            .collect();

        Ok(rows)
    }
}
