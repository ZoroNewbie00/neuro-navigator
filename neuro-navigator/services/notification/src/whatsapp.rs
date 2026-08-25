pub async fn send(http: &reqwest::Client, to: &str, message: &str) -> anyhow::Result<()> {
    let token = std::env::var("WHATSAPP_TOKEN").unwrap_or_default();
    let phone_id = std::env::var("WHATSAPP_PHONE_NUMBER_ID").unwrap_or_default();

    if token.is_empty() || phone_id.is_empty() {
        // during dev, just log it
        tracing::info!("[WHATSAPP MOCK] to={}: {}", to, message);
        return Ok(());
    }

    let url = format!(
        "https://graph.facebook.com/v18.0/{}/messages",
        phone_id
    );

    let body = serde_json::json!({
        "messaging_product": "whatsapp",
        "to": to,
        "type": "text",
        "text": { "body": message, "preview_url": false }
    });

    let resp = http
        .post(&url)
        .bearer_auth(&token)
        .json(&body)
        .send()
        .await?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        anyhow::bail!("whatsapp api error {}: {}", status, body);
    }

    Ok(())
}
