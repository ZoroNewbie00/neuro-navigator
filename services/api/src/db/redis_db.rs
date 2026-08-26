use redis::{aio::ConnectionManager, AsyncCommands};
use serde::{de::DeserializeOwned, Serialize};
use std::time::Duration;

pub struct RedisDb {
    pub conn: ConnectionManager,
}

impl RedisDb {
    pub fn new(conn: ConnectionManager) -> Self {
        RedisDb { conn }
    }

    pub async fn get_json<T: DeserializeOwned>(&mut self, key: &str) -> Option<T> {
        self.conn
            .get::<_, String>(key)
            .await
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
    }

    pub async fn set_json<T: Serialize>(
        &mut self,
        key: &str,
        value: &T,
        ttl: Duration,
    ) -> redis::RedisResult<()> {
        let json = serde_json::to_string(value).unwrap_or_default();
        self.conn
            .set_ex(key, json, ttl.as_secs())
            .await
    }

    pub async fn rate_limited(&mut self, key: &str, ttl_secs: u64) -> bool {
        let result: bool = redis::cmd("SET")
            .arg(key)
            .arg(1i32)
            .arg("NX")
            .arg("EX")
            .arg(ttl_secs)
            .query_async(&mut self.conn)
            .await
            .unwrap_or(false);

        !result // true = already exists = rate limited
    }

    pub async fn zadd_with_ttl(
        &mut self,
        key: &str,
        member: &str,
        score: f64,
        ttl_secs: u64,
    ) -> redis::RedisResult<()> {
        redis::cmd("ZADD")
            .arg(key)
            .arg(score)
            .arg(member)
            .query_async::<()>(&mut self.conn)
            .await?;
        self.conn.expire(key, ttl_secs as i64).await
    }

    pub async fn get_calm_top(
        &mut self,
        limit: usize,
    ) -> Vec<(String, f64)> {
        redis::cmd("ZRANGEBYSCORE")
            .arg("calm_locations_live")
            .arg(0i64)
            .arg(100i64)
            .arg("WITHSCORES")
            .arg("LIMIT")
            .arg(0i64)
            .arg(limit as i64)
            .query_async(&mut self.conn)
            .await
            .unwrap_or_default()
    }
}
