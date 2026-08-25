mod workers;
mod whatsapp;

use rdkafka::consumer::{Consumer, StreamConsumer};
use rdkafka::ClientConfig;
use std::sync::Arc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let brokers = std::env::var("KAFKA_BROKERS").unwrap_or_else(|_| "kafka:9092".to_string());
    let redis_url = std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://redis:6379".to_string());
    let neo4j_uri = std::env::var("NEO4J_URI").unwrap_or_default();
    let neo4j_user = std::env::var("NEO4J_USER").unwrap_or_default();
    let neo4j_pass = std::env::var("NEO4J_PASS").unwrap_or_default();
    let mongo_uri = std::env::var("MONGODB_URI").unwrap_or_default();

    let neo4j = Arc::new(neo4rs::Graph::new(&neo4j_uri, &neo4j_user, &neo4j_pass).await?);
    let mongo = Arc::new(mongodb::Client::with_uri_str(&mongo_uri).await?);
    let redis_client = redis::Client::open(redis_url.as_str())?;
    let redis: Arc<redis::aio::ConnectionManager> = Arc::new(redis::aio::ConnectionManager::new(redis_client).await?);
    let http = Arc::new(reqwest::Client::new());

    tracing::info!("notification workers starting...");

    let report_consumer: StreamConsumer = ClientConfig::new()
        .set("group.id", "notification-report-worker")
        .set("bootstrap.servers", &brokers)
        .set("auto.offset.reset", "latest")
        .set("enable.auto.commit", "true")
        .create()?;
    report_consumer.subscribe(&["sensory.reports.new", "alerts.crowd.spike"])?;

    let panic_consumer: StreamConsumer = ClientConfig::new()
        .set("group.id", "notification-panic-worker")
        .set("bootstrap.servers", &brokers)
        .set("auto.offset.reset", "latest")
        .set("enable.auto.commit", "true")
        .create()?;
    panic_consumer.subscribe(&["alerts.panic"])?;

    let retry_consumer: StreamConsumer = ClientConfig::new()
        .set("group.id", "notification-retry-worker")
        .set("bootstrap.servers", &brokers)
        .set("auto.offset.reset", "earliest")
        .set("enable.auto.commit", "true")
        .create()?;
    retry_consumer.subscribe(&["notifications.retry"])?;

    let retry_producer: rdkafka::producer::FutureProducer = ClientConfig::new()
        .set("bootstrap.servers", &brokers)
        .set("message.timeout.ms", "5000")
        .create()?;
    let retry_producer = Arc::new(retry_producer);

    let (n1, r1, m1, h1) = (neo4j.clone(), redis.clone(), mongo.clone(), http.clone());
    let (rp1) = (retry_producer.clone());
    let report_handle = tokio::spawn(async move {
        workers::report_worker::run(report_consumer, n1, r1, m1, h1, rp1).await;
    });

    let (n2, r2, h2, rp2) = (neo4j.clone(), redis.clone(), http.clone(), retry_producer.clone());
    let panic_handle = tokio::spawn(async move {
        workers::panic_worker::run(panic_consumer, n2, r2, h2, rp2).await;
    });

    let retry_handle = tokio::spawn(async move {
        workers::retry_worker::run(retry_consumer, retry_producer).await;
    });

    tracing::info!("all workers running");
    let _ = tokio::join!(report_handle, panic_handle, retry_handle);
    Ok(())
}
