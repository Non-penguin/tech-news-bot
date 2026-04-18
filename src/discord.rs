use reqwest::Client;
use serde::Serialize;

#[derive(Serialize)]
struct WebhookPayload {
    content: String,
}

pub async fn post(client: &Client, webhook_url: &str, message: &str) -> anyhow::Result<()> {
    // Discord message limit is 2000 chars; split if needed
    for chunk in split_message(message, 2000) {
        client
            .post(webhook_url)
            .json(&WebhookPayload { content: chunk })
            .send()
            .await?
            .error_for_status()?;
    }
    Ok(())
}

fn split_message(text: &str, limit: usize) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut current = String::new();

    for line in text.lines() {
        if current.len() + line.len() + 1 > limit {
            if !current.is_empty() {
                chunks.push(current.trim_end().to_string());
                current = String::new();
            }
        }
        current.push_str(line);
        current.push('\n');
    }
    if !current.trim().is_empty() {
        chunks.push(current.trim_end().to_string());
    }
    chunks
}
