use anyhow::Context;

#[derive(Debug, Clone)]
pub struct Config {
    pub port: u16,
    pub jwt_secret: String,
    pub cassandra_hosts: Vec<String>,
    pub mongodb_uri: String,
    pub neo4j_uri: String,
    pub neo4j_user: String,
    pub neo4j_pass: String,
    pub redis_url: String,
    pub kafka_brokers: String,
    pub qdrant_url: String,
    pub database_url: String,
    pub gemini_api_key: String,
    pub whatsapp_token: String,
    pub whatsapp_phone_id: String,
    pub vapid_private_key: String,
    pub vapid_public_key: String,
    pub ml_service_url: String,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Config {
            port: std::env::var("PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse()
                .context("PORT must be a number")?,
            jwt_secret: env("JWT_SECRET")?,
            cassandra_hosts: env("CASSANDRA_HOSTS")?
                .split(',')
                .map(String::from)
                .collect(),
            mongodb_uri: env("MONGODB_URI")?,
            neo4j_uri: env("NEO4J_URI")?,
            neo4j_user: env("NEO4J_USER")?,
            neo4j_pass: env("NEO4J_PASS")?,
            redis_url: env("REDIS_URL")?,
            kafka_brokers: env("KAFKA_BROKERS")?,
            qdrant_url: env("QDRANT_URL")?,
            database_url: env("DATABASE_URL")?,
            gemini_api_key: env("GEMINI_API_KEY")?,
            whatsapp_token: env("WHATSAPP_TOKEN").unwrap_or_default(),
            whatsapp_phone_id: env("WHATSAPP_PHONE_NUMBER_ID").unwrap_or_default(),
            vapid_private_key: env("VAPID_PRIVATE_KEY").unwrap_or_default(),
            vapid_public_key: env("VAPID_PUBLIC_KEY").unwrap_or_default(),
            ml_service_url: std::env::var("ML_SERVICE_URL")
                .unwrap_or_else(|_| "http://ml:8001".to_string()),
        })
    }
}

fn env(key: &str) -> anyhow::Result<String> {
    std::env::var(key).with_context(|| format!("missing env var: {}", key))
}
