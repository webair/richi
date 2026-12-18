use std::env;
use std::env::VarError;
use std::sync::OnceLock;

use anyhow::{Result, anyhow};

pub struct Config {
    pub app_url: String,
    pub api_url: String,
    pub mqtt_host: String,
    pub mqtt_username: String,
    pub mqtt_password: String,
    pub nuki_lock_ids: Vec<String>,
    pub jwks_url: String,
}

impl Config {
    fn try_new() -> Result<Self> {
        let nuki_lock_ids = env_var("RICHI_NUKI_LOCK_IDS")?
            .split(',')
            .map(|id| id.trim().to_string())
            .filter(|id| !id.is_empty())
            .collect();
        Ok(Self {
            app_url: env_var("RICHI_APP_URL")?,
            api_url: env_var("RICHI_API_URL")?,
            mqtt_host: env_var("RICHI_MQTT_HOST")?,
            mqtt_username: env_var("RICHI_MQTT_USERNAME")?,
            mqtt_password: env_var("RICHI_MQTT_PASSWORD")?,
            nuki_lock_ids,
            jwks_url: env_var("RICHI_JWKS_URL")?,
        })
    }
}

static CONFIG: OnceLock<Config> = OnceLock::new();

pub fn init_config() -> Result<()> {
    let config = Config::try_new()?;
    CONFIG.set(config).or(Ok(()))
}

pub fn config() -> &'static Config {
    CONFIG
        .get()
        .expect("Config not initialzed, init_config() must be invoked once")
}

fn env_var(name: &str) -> Result<String> {
    match env::var(name) {
        Ok(value) if value.trim().is_empty() => {
            Err(anyhow!("environment variable '{name}' is empty"))
        }
        Ok(value) => Ok(value),
        Err(VarError::NotPresent) => Err(anyhow!("environment variable '{name}' missing")),
        Err(VarError::NotUnicode(_)) => {
            Err(anyhow!("environment variable '{name}' is not unicode data"))
        }
    }
}
