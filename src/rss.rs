use feed_rs::parser;
use reqwest::Client;

#[derive(Debug, Clone)]
pub struct Article {
    pub title: String,
    pub url: String,
    pub description: String,
}

pub async fn fetch(client: &Client, feed_name: &str, feed_url: &str, limit: usize) -> Vec<Article> {
    let Ok(resp) = client.get(feed_url).send().await else {
        eprintln!("Failed to fetch feed: {feed_name}");
        return vec![];
    };
    let Ok(bytes) = resp.bytes().await else {
        return vec![];
    };
    let Ok(feed) = parser::parse(&bytes[..]) else {
        eprintln!("Failed to parse feed: {feed_name}");
        return vec![];
    };

    feed.entries
        .into_iter()
        .take(limit)
        .filter_map(|entry| {
            let title = entry.title.map(|t| t.content).unwrap_or_default();
            let url = entry.links.into_iter().next().map(|l| l.href).unwrap_or_default();
            let description = entry
                .summary
                .map(|s| s.content)
                .or_else(|| entry.content.and_then(|c| c.body))
                .unwrap_or_default();

            if title.is_empty() || url.is_empty() {
                return None;
            }

            Some(Article {
                title,
                url,
                description: truncate(&description, 500),
            })
        })
        .collect()
}

fn truncate(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        s.chars().take(max_chars).collect::<String>() + "..."
    }
}
