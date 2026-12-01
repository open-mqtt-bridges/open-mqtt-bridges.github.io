use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::{collections::HashSet, env, fs, io, path::PathBuf, time::Duration};

pub fn env_value(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_owned())
}

pub fn load_dotenv() -> Result<()> {
    match dotenvy::from_path(".env") {
        Ok(()) => Ok(()),
        Err(dotenvy::Error::Io(error)) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(_) => anyhow::bail!("could not read .env"),
    }
}

pub fn http_port() -> Result<u16> {
    env_value("PORT", "3000")
        .parse()
        .context("PORT must be a valid port")
}

#[derive(Deserialize)]
pub struct Config {
    pub mqtt: Broker,
    pub instances: Vec<Instance>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Broker {
    pub host: String,
    pub client_id: String,
    pub username: Option<String>,
    pub password: Option<String>,
    #[serde(default = "mqtt_port")]
    pub port: u16,
    #[serde(default)]
    pub protocol: Protocol,
    #[serde(default = "keep_alive")]
    pub keep_alive_seconds: u16,
    #[serde(default = "reconnect_delay")]
    pub reconnect_delay_ms: u64,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    #[default]
    Mqtt,
    Mqtts,
}

#[derive(Deserialize)]
pub struct Instance {
    pub id: String,
    pub host: String,
    pub username: String,
    pub topic: String,
    #[serde(default = "enabled")]
    pub enabled: bool,
    #[serde(default = "interval")]
    interval: f64,
}

fn mqtt_port() -> u16 {
    1883
}
fn keep_alive() -> u16 {
    30
}
fn reconnect_delay() -> u64 {
    5000
}
fn interval() -> f64 {
    10000.0
}
fn enabled() -> bool {
    true
}

impl Instance {
    pub fn interval(&self) -> Result<Duration> {
        let duration = Duration::try_from_secs_f64(self.interval / 1000.0)
            .context("invalid Hue polling interval")?;
        ensure!(self.interval > 0.0, "Hue polling interval must be positive");
        Ok(duration.max(Duration::from_millis(1)))
    }
}

impl Config {
    pub fn load(args: &[String]) -> Result<Self> {
        let explicit = args
            .iter()
            .position(|arg| arg == "--config")
            .and_then(|index| args.get(index + 1));
        let path = env::var_os("CONFIG_FILE")
            .map(PathBuf::from)
            .or_else(|| explicit.map(PathBuf::from))
            .unwrap_or_else(|| PathBuf::from("config/config.yml"));
        let source = fs::read_to_string(path).context("could not read Hue configuration")?;
        Self::parse(&source)
    }

    fn parse(source: &str) -> Result<Self> {
        let config: Self = yaml_serde::from_str(source).map_err(|error| {
            anyhow::anyhow!("invalid Hue YAML configuration at {:?}", error.location())
        })?;
        ensure!(!config.mqtt.host.is_empty(), "mqtt.host is required");
        ensure!(
            config.mqtt.port > 0
                && config.mqtt.keep_alive_seconds > 0
                && config.mqtt.reconnect_delay_ms > 0,
            "MQTT port, keepalive and reconnect delay must be positive"
        );
        ensure!(
            !config.instances.is_empty(),
            "at least one Hue instance is required"
        );
        let (mut ids, mut topics) = (HashSet::new(), HashSet::new());
        for instance in &config.instances {
            ensure!(
                !instance.id.is_empty()
                    && !instance.id.contains('/')
                    && !instance.id.chars().any(char::is_whitespace),
                "invalid Hue instance id"
            );
            ensure!(
                !instance.host.is_empty()
                    && !instance.username.is_empty()
                    && !instance.topic.is_empty(),
                "Hue host, username and topic are required"
            );
            ensure!(
                ids.insert(&instance.id) && topics.insert(&instance.topic),
                "duplicate Hue instance id or topic"
            );
            instance.interval()?;
        }
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_legacy_yaml_shape() {
        let config =
            Config::parse(include_str!("../tests/fixtures/config-compatibility.yml")).unwrap();
        assert_eq!(config.mqtt.port, 1883);
        assert_eq!(config.mqtt.password.as_deref(), Some(""));
        assert_eq!(
            config.instances[0].interval().unwrap(),
            Duration::from_micros(1_250_500)
        );
        assert_eq!(config.instances[0].username, "yes");
        assert!(!config.instances[1].enabled);
        assert_eq!(
            config.instances[1].interval().unwrap(),
            config.instances[0].interval().unwrap()
        );
    }

    #[test]
    fn rejects_duplicate_ids_even_when_disabled() {
        let fixture = include_str!("../tests/fixtures/config-compatibility.yml");
        assert!(Config::parse(&fixture.replace("id: disabled", "id: main")).is_err());
        assert!(
            Config::parse(&fixture.replace("topic: fixture/disabled", "topic: fixture/main"))
                .is_err()
        );
    }
}
