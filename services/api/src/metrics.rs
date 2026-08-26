use actix_web::HttpResponse;
use lazy_static::lazy_static;
use prometheus::{Counter, Encoder, Histogram, HistogramOpts, IntGauge, Registry, TextEncoder};

lazy_static! {
    pub static ref REGISTRY: Registry = Registry::new();

    pub static ref REPORTS_SUBMITTED: Counter = Counter::new(
        "neuro_reports_submitted_total",
        "Total sensory reports submitted"
    ).unwrap();

    pub static ref PANIC_ALERTS_FIRED: Counter = Counter::new(
        "neuro_panic_alerts_total",
        "Total SOS panic alerts triggered"
    ).unwrap();

    pub static ref API_LATENCY: Histogram = Histogram::with_opts(
        HistogramOpts::new("neuro_api_response_seconds", "API response latency")
            .buckets(vec![0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5])
    ).unwrap();

    pub static ref KAFKA_LAG: IntGauge = IntGauge::new(
        "neuro_kafka_consumer_lag",
        "Kafka consumer group lag"
    ).unwrap();

    pub static ref CHAT_REQUESTS: Counter = Counter::new(
        "neuro_chat_requests_total",
        "Total chatbot requests"
    ).unwrap();
}

pub fn register_all() {
    REGISTRY.register(Box::new(REPORTS_SUBMITTED.clone())).unwrap();
    REGISTRY.register(Box::new(PANIC_ALERTS_FIRED.clone())).unwrap();
    REGISTRY.register(Box::new(API_LATENCY.clone())).unwrap();
    REGISTRY.register(Box::new(KAFKA_LAG.clone())).unwrap();
    REGISTRY.register(Box::new(CHAT_REQUESTS.clone())).unwrap();
}

pub async fn scrape() -> HttpResponse {
    let encoder = TextEncoder::new();
    let metric_families = REGISTRY.gather();
    let mut buf = vec![];
    encoder.encode(&metric_families, &mut buf).unwrap_or_default();
    HttpResponse::Ok()
        .content_type("text/plain; version=0.0.4")
        .body(buf)
}
