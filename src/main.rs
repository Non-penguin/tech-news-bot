mod config;
mod discord;
mod ollama;
mod rss;

use chrono::Local;
use reqwest::Client;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cfg = config::AppConfig::load()?;

    let webhook_url = std::env::var("DISCORD_WEBHOOK_URL")
        .expect("DISCORD_WEBHOOK_URL is not set");
    let ollama_url = std::env::var("OLLAMA_URL")
        .expect("OLLAMA_URL is not set");

    let client = Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()?;

    let date = Local::now().format("%Y-%m-%d").to_string();
    let mut message = format!("## 📰 テックニュース {date}\n\n");

    for feed in &cfg.feeds {
        let articles = rss::fetch(&client, &feed.name, &feed.url, cfg.general.articles_per_feed).await;
        if articles.is_empty() {
            continue;
        }

        message.push_str(&format!("### {}\n", feed.name));

        for article in articles {
            let summary = ollama::summarize(
                &client,
                &ollama_url,
                &cfg.ollama.model,
                &article.title,
                &article.description,
            )
            .await;

            message.push_str(&format!(
                "**[{}]({})**\n{}\n\n",
                article.title, article.url, summary
            ));
        }
    }

    discord::post(&client, &webhook_url, &message).await?;
    println!("Posted successfully.");

    Ok(())
}
