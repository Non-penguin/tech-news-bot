use reqwest::Client;
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct GenerateRequest<'a> {
    model: &'a str,
    prompt: String,
    stream: bool,
}

#[derive(Deserialize)]
struct GenerateResponse {
    response: String,
}

pub async fn summarize(client: &Client, ollama_url: &str, model: &str, title: &str, description: &str) -> String {
    let prompt = format!(
        "必ず日本語のみで回答してください。\n以下のニュース記事を3行以内で要約してください：\n\nタイトル: {title}\n\n{description}"
    );

    let req = GenerateRequest {
        model,
        prompt,
        stream: false,
    };

    let url = format!("{ollama_url}/api/generate");
    match client.post(&url).json(&req).send().await {
        Ok(resp) => match resp.json::<GenerateResponse>().await {
            Ok(body) => body.response.trim().to_string(),
            Err(e) => {
                eprintln!("Failed to parse Ollama response: {e}");
                "要約の取得に失敗しました。".to_string()
            }
        },
        Err(e) => {
            eprintln!("Failed to call Ollama: {e}");
            "要約の取得に失敗しました。".to_string()
        }
    }
}
