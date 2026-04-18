use config::{Config, ConfigError, File};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct AppConfig {
    pub general: General,
    pub ollama: Ollama,
    pub feeds: Vec<Feed>,
}

#[derive(Debug, Deserialize)]
pub struct General {
    pub articles_per_feed: usize,
}

#[derive(Debug, Deserialize)]
pub struct Ollama {
    pub model: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Feed {
    pub name: String,
    pub url: String,
}

impl AppConfig {
    pub fn load() -> Result<Self, ConfigError> {
        Config::builder()
            .add_source(File::with_name("config.toml"))
            .build()?
            .try_deserialize()
    }
}
