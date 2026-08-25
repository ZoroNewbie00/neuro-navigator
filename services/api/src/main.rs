mod config;
mod db;
mod middleware;
mod models;
mod routes;
mod chatbot;
mod metrics;

use actix_web::{web, App, HttpServer, middleware::Logger};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    metrics::register_all();

    let cfg = config::Config::from_env()?;
    let state = db::AppState::init(&cfg).await?;

    tracing::info!("neuro-navigator api starting on port {}", cfg.port);

    let state = web::Data::new(state);

    HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .app_data(web::JsonConfig::default().limit(1_048_576))
            .wrap(Logger::default())
            .wrap(actix_web::middleware::Compress::default())
            .configure(routes::configure)
            .route("/health", web::get().to(health))
            .route("/metrics", web::get().to(metrics::scrape))
    })
    .bind(("0.0.0.0", cfg.port))?
    .run()
    .await?;

    Ok(())
}

async fn health() -> impl actix_web::Responder {
    actix_web::HttpResponse::Ok().json(serde_json::json!({ "status": "ok" }))
}
