use anyhow::Result;
use scylla::SessionBuilder;
use mongodb::Client as MongoClient;
use neo4rs::Graph;
use redis::aio::ConnectionManager;
use sqlx::PgPool;
use rdkafka::producer::{FutureProducer, FutureRecord};
use std::time::Duration;
use std::sync::Arc;

use crate::config::Config;

pub mod cassandra;
pub mod mongo;
pub mod redis_db;

pub struct AppState {
    pub cassandra: Arc<scylla::Session>,
    pub mongo: MongoClient,
    pub neo4j: Graph,
    pub redis: ConnectionManager,
    pub pg: PgPool,
    pub kafka: FutureProducer,
    pub http: reqwest::Client,
    pub config: Config,
}

impl AppState {
    pub async fn init(cfg: &Config) -> Result<Self> {
        tracing::info!("connecting to cassandra...");
        let cassandra = SessionBuilder::new()
            .known_nodes(&cfg.cassandra_hosts)
            .build()
            .await?;
        cassandra
            .query("USE neuronavigator", &[])
            .await
            .unwrap_or_default();

        tracing::info!("connecting to mongodb...");
        let mongo = MongoClient::with_uri_str(&cfg.mongodb_uri).await?;

        tracing::info!("connecting to neo4j...");
        let neo4j = Graph::new(&cfg.neo4j_uri, &cfg.neo4j_user, &cfg.neo4j_pass).await?;

        tracing::info!("connecting to redis...");
        let redis_client = redis::Client::open(cfg.redis_url.as_str())?;
        let redis = ConnectionManager::new(redis_client).await?;

        tracing::info!("connecting to timescale...");
        let pg = PgPool::connect(&cfg.database_url).await?;

        tracing::info!("connecting to kafka...");
        let kafka: FutureProducer = rdkafka::config::ClientConfig::new()
            .set("bootstrap.servers", &cfg.kafka_brokers)
            .set("message.timeout.ms", "5000")
            .set("queue.buffering.max.ms", "5")
            .create()?;

        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()?;

        Ok(AppState {
            cassandra: Arc::new(cassandra),
            mongo,
            neo4j,
            redis,
            pg,
            kafka,
            http,
            config: cfg.clone(),
        })
    }

    pub async fn publish(&self, topic: &str, key: &str, payload: &str) {
        let record = FutureRecord::to(topic)
            .key(key)
            .payload(payload);

        if let Err(e) = self.kafka.send(record, Duration::from_secs(5)).await {
            tracing::error!("kafka publish failed for topic {}: {:?}", topic, e);
        }
    }
}
