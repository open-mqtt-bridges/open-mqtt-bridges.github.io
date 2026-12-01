use anyhow::{Context, Result, ensure};
use std::{env, io, path::PathBuf, time::Duration};

pub struct Config {
    pub broker: String,
    pub protocol: String,
    pub port: u16,
    pub client_id: String,
    pub username: String,
    pub password: String,
    pub extra_ca: Option<PathBuf>,
    pub upstream: String,
    pub upstream_username: String,
    pub upstream_password: String,
    pub base: String,
    pub poll: Duration,
    pub timeout: Duration,
    pub backoff: Duration,
    pub whole_json: bool,
    pub flattened: bool,
    pub ready_port: Option<u16>,
}

fn required(key: &str) -> Result<String> {
    let value = env::var(key).with_context(|| format!("{key} is required"))?;
    ensure!(!value.is_empty(), "{key} must not be empty");
    Ok(value)
}

fn value(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_owned())
}

fn number(key: &str, default: &str) -> Result<f64> {
    let number: f64 = value(key, default)
        .parse()
        .map_err(|_| anyhow::anyhow!("{key} must be a nonnegative number"))?;
    ensure!(number.is_finite() && number >= 0.0, "{key} is out of range");
    Ok(number)
}

fn duration(key: &str, default: &str) -> Result<Duration> {
    Duration::try_from_secs_f64(number(key, default)? / 1000.0)
        .map_err(|_| anyhow::anyhow!("{key} is out of range"))
}

fn switch(key: &str) -> Result<bool> {
    match value(key, "true").as_str() {
        "true" | "1" | "yes" | "on" | "t" => Ok(true),
        "false" | "0" | "no" | "off" | "f" => Ok(false),
        _ => anyhow::bail!("{key} must be a boolean"),
    }
}

fn port(key: &str, value: &str) -> Result<u16> {
    let port: u16 = value
        .parse()
        .map_err(|_| anyhow::anyhow!("{key} must be a nonzero port"))?;
    ensure!(port != 0, "{key} must be a nonzero port");
    Ok(port)
}

pub fn ready_port() -> Result<Option<u16>> {
    env::var("BRIDGE_READY_PORT")
        .ok()
        .map(|value| port("BRIDGE_READY_PORT", &value))
        .transpose()
}

impl Config {
    pub fn from_env() -> Result<Self> {
        // Node only reads this variable from the process environment at startup.
        let extra_ca = env::var_os("NODE_EXTRA_CA_CERTS")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from);
        match dotenvy::from_path(".env") {
            Ok(()) => (),
            Err(dotenvy::Error::Io(error)) if error.kind() == io::ErrorKind::NotFound => (),
            Err(_) => anyhow::bail!("could not read .env"),
        }
        Ok(Self {
            broker: required("MQTT_HOST")?,
            protocol: value("MQTT_PROTOCOL", "mqtt"),
            port: port("MQTT_PORT", &value("MQTT_PORT", "1883"))?,
            client_id: env::var("MQTT_CLIENTID")
                .unwrap_or_else(|_| uuid::Uuid::new_v4().to_string()),
            username: required("MQTT_USERNAME")?,
            password: env::var("MQTT_PASSWORD").context("MQTT_PASSWORD is required")?,
            extra_ca,
            upstream: required("ADGUARD_HOST")?,
            upstream_username: required("ADGUARD_USERNAME")?,
            upstream_password: required("ADGUARD_PASSWORD")?,
            base: value("ADGUARD_TOPIC", "adguard"),
            poll: duration("ADGUARD_POLL_INTERVAL", "1000")?,
            timeout: duration("ADGUARD_TIMEOUT", "30000")?,
            backoff: duration("ADGUARD_TIMEOUT_DURATION", "30000")?,
            whole_json: switch("PUSH_JSON_OBJECT")?,
            flattened: switch("PUSH_JSON_KEYS")?,
            ready_port: ready_port()?,
        })
    }
}
