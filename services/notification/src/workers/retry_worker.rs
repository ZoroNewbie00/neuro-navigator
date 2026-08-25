use rdkafka::message::Headers;
use std::sync::Arc;
use rdkafka::consumer::StreamConsumer;
use rdkafka::Message;
use rdkafka::producer::{FutureProducer, FutureRecord};
use futures::StreamExt;
use std::time::Duration;

pub async fn run(consumer: StreamConsumer, producer: Arc<FutureProducer>) {
    let mut stream = consumer.stream();
    tracing::info!("retry worker listening on notifications.retry...");

    while let Some(msg_result) = stream.next().await {
        let msg = match msg_result {
            Ok(m) => m,
            Err(_) => continue,
        };

        let payload = match msg.payload() {
            Some(p) => p,
            None => continue,
        };

        // check backoff header — if not enough time has passed, re-queue
        let backoff = msg.headers()
            .and_then(|h| {
                (0..h.count()).find_map(|i| {
                    let header = h.get(i);
                    if header.key == "backoff-seconds" {
                        header.value.and_then(|v| std::str::from_utf8(v).ok())
                            .and_then(|s| s.parse::<u64>().ok())
                    } else { None }
                })
            })
            .unwrap_or(30);

        tokio::time::sleep(Duration::from_secs(backoff)).await;

        // re-publish to the original panic topic for re-processing
        let _ = producer.send(
            FutureRecord::to("alerts.panic")
                .key(msg.key().unwrap_or(b"retry"))
                .payload(payload),
            Duration::from_secs(3),
        ).await;
    }
}
