use actix_web::{get, web, HttpRequest, HttpResponse};
use redis::AsyncCommands;
use tokio::sync::broadcast;
use std::sync::Arc;
use actix_ws::Message;

pub struct Broadcaster {
    tx: broadcast::Sender<String>,
}

impl Broadcaster {
    pub fn new() -> Arc<Self> {
        let (tx, _) = broadcast::channel(256);
        Arc::new(Broadcaster { tx })
    }

    pub fn broadcast(&self, msg: String) {
        let _ = self.tx.send(msg);
    }

    pub fn subscribe(&self) -> broadcast::Receiver<String> {
        self.tx.subscribe()
    }
}

#[get("/ws/dashboard")]
pub async fn dashboard_ws(
    req: HttpRequest,
    stream: web::Payload,
    state: web::Data<crate::db::AppState>,
) -> Result<HttpResponse, actix_web::Error> {
    let (res, mut session, _msg_stream) = actix_ws::handle(&req, stream)?;

    let mut redis = state.redis.clone();

    tokio::spawn(async move {
        // send current top-10 calm locations from Redis sorted set
        let calm: Vec<(String, f64)> = redis::cmd("ZRANGEBYSCORE")
            .arg("calm_locations_live")
            .arg(0i64)
            .arg(100i64)
            .arg("WITHSCORES")
            .arg("LIMIT")
            .arg(0i64)
            .arg(10i64)
            .query_async(&mut redis)
            .await
            .unwrap_or_default();

        let initial = serde_json::json!({
            "type": "initial",
            "locations": calm.iter().map(|(id, score)| {
                serde_json::json!({ "id": id, "score": score })
            }).collect::<Vec<_>>()
        });

        let _ = session.text(initial.to_string()).await;

        // keep alive ping every 30s
        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(30));
        loop {
            interval.tick().await;
            if session.ping(b"").await.is_err() {
                break;
            }
        }
    });

    Ok(res)
}
