mod config;
mod mqtt;

use anyhow::{Context, Result, ensure};
use config::Config;
use reqwest::{Client, Url};
use rumqttc::{AsyncClient, Event, EventLoop, Packet, PublishOptions, QoS, SubscribeReasonCode};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    sync::Arc,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    signal::unix::{SignalKind, signal},
    sync::Semaphore,
    time::{Instant, sleep, timeout},
};

#[derive(Deserialize)]
#[serde(tag = "cmd", rename_all = "kebab-case")]
enum Command {
    PushStatus,
    PushStats,
    SetProtection { value: Protection },
}

#[derive(Deserialize)]
struct Protection {
    enabled: bool,
    #[serde(default = "zero")]
    duration: serde_json::Number,
}

fn zero() -> serde_json::Number {
    0.into()
}

struct Bridge {
    mqtt: AsyncClient,
    config: Config,
    http: Client,
    upstream: Url,
    command_topic: String,
}

impl Bridge {
    async fn publish(&self, topic: String, payload: impl Into<String>) {
        if self
            .mqtt
            .publish(topic, payload.into(), PublishOptions::at_most_once())
            .await
            .is_err()
        {
            tracing::warn!("could not enqueue MQTT publication");
        }
    }

    async fn snapshot(&self, section: &str) -> Result<()> {
        let response = self
            .http
            .get(self.upstream.join(section)?)
            .basic_auth(
                &self.config.upstream_username,
                Some(&self.config.upstream_password),
            )
            .send()
            .await?
            .error_for_status()?
            .json::<Value>()
            .await?;
        let topic = format!("{}/{section}", self.config.base);
        if self.config.whole_json {
            self.publish(topic.clone(), response.to_string()).await;
        }
        if self.config.flattened {
            let mut paths = Vec::new();
            flatten(&response, &topic, &mut paths);
            for (topic, value) in paths {
                self.publish(topic, value).await;
            }
        }
        Ok(())
    }

    async fn command(&self, command: Command) -> Result<()> {
        match command {
            Command::PushStatus => self.snapshot("status").await,
            Command::PushStats => self.snapshot("stats").await,
            Command::SetProtection { value } => {
                self.http
                    .post(self.upstream.join("protection")?)
                    .basic_auth(
                        &self.config.upstream_username,
                        Some(&self.config.upstream_password),
                    )
                    .json(&json!({"enabled": value.enabled, "duration": value.duration}))
                    .send()
                    .await?
                    .error_for_status()?;
                self.snapshot("status").await
            }
        }
    }

    async fn online(&self, online: bool) {
        self.publish(format!("{}/online", self.config.base), online.to_string())
            .await;
    }

    async fn poll(&self) {
        let mut failure_since: Option<Instant> = None;
        loop {
            let delay = if failure_since.is_some_and(|start| start.elapsed() >= self.config.timeout)
            {
                self.config.backoff
            } else {
                self.config.poll
            };
            sleep(delay).await;
            let result = async {
                self.snapshot("status").await?;
                self.snapshot("stats").await
            }
            .await;
            if result.is_ok() {
                failure_since = None;
            } else {
                failure_since.get_or_insert_with(Instant::now);
                tracing::warn!("AdGuard polling failed");
            }
            self.online(result.is_ok()).await;
        }
    }
}

fn flatten(value: &Value, topic: &str, paths: &mut Vec<(String, String)>) {
    if let Some(fields) = value.as_object() {
        for (key, value) in fields {
            flatten(value, &format!("{topic}/{key}"), paths);
        }
    } else if !value.is_null() {
        let payload = value
            .as_str()
            .map_or_else(|| value.to_string(), str::to_owned);
        paths.push((topic.to_owned(), payload));
    }
}

async fn run_mqtt(bridge: Arc<Bridge>, mut events: EventLoop, ready: Arc<AtomicBool>) {
    let command_slot = Arc::new(Semaphore::new(1));
    let mut subscribed = false;
    loop {
        match events.poll().await {
            Ok(Event::Incoming(Packet::ConnAck(ack))) => {
                subscribed &= ack.session_present;
                ready.store(subscribed, Ordering::Relaxed);
                if !subscribed
                    && bridge
                        .mqtt
                        .try_subscribe(bridge.command_topic.clone(), QoS::AtMostOnce)
                        .is_err()
                {
                    tracing::warn!("could not enqueue command subscription");
                }
            }
            Ok(Event::Incoming(Packet::SubAck(ack))) => {
                subscribed = ack
                    .return_codes
                    .iter()
                    .any(|code| matches!(code, SubscribeReasonCode::Success(_)));
                ready.store(subscribed, Ordering::Relaxed);
                if !subscribed {
                    tracing::warn!("broker rejected command subscription");
                    sleep(Duration::from_secs(1)).await;
                    let _ = bridge
                        .mqtt
                        .try_subscribe(bridge.command_topic.clone(), QoS::AtMostOnce);
                }
            }
            Ok(Event::Incoming(Packet::Publish(message)))
                if message.topic == bridge.command_topic && !message.payload.is_empty() =>
            {
                let Ok(command) = serde_json::from_slice::<Command>(&message.payload) else {
                    tracing::warn!("ignoring invalid AdGuard command");
                    continue;
                };
                let Ok(permit) = command_slot.clone().try_acquire_owned() else {
                    tracing::warn!("ignoring command while another command is running");
                    let _ = bridge.mqtt.try_publish(
                        bridge.command_topic.clone(),
                        "",
                        PublishOptions::at_most_once(),
                    );
                    continue;
                };
                let bridge = bridge.clone();
                tokio::spawn(async move {
                    let _permit = permit;
                    if bridge.command(command).await.is_err() {
                        tracing::warn!("AdGuard command failed");
                        bridge.online(false).await;
                    }
                    bridge.publish(bridge.command_topic.clone(), "").await;
                });
            }
            Ok(_) => {}
            Err(_) => {
                ready.store(false, Ordering::Relaxed);
                tracing::warn!("MQTT connection error");
                sleep(Duration::from_secs(1)).await;
            }
        }
    }
}

async fn readiness(listener: TcpListener, ready: Arc<AtomicBool>) -> Result<()> {
    loop {
        let (mut client, _) = listener.accept().await?;
        let byte = if ready.load(Ordering::Relaxed) {
            b"1"
        } else {
            b"0"
        };
        let _ = timeout(Duration::from_secs(1), client.write_all(byte)).await;
    }
}

async fn readycheck() -> Result<()> {
    let port = config::ready_port()?.context("BRIDGE_READY_PORT is not set")?;
    timeout(Duration::from_secs(2), async {
        let mut client = TcpStream::connect(("127.0.0.1", port)).await?;
        ensure!(client.read_u8().await? == b'1', "bridge is not ready");
        Ok(())
    })
    .await
    .context("readiness probe timed out")?
}

#[tokio::main]
async fn main() -> Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("--readycheck") => return readycheck().await,
        Some("--version") => {
            println!("adguard-mqtt-bridge {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        Some(_) => anyhow::bail!("expected --readycheck or --version"),
        None => (),
    }
    tracing_subscriber::fmt().init();
    let _ = rustls::crypto::ring::default_provider().install_default();
    let config = Config::from_env()?;
    let upstream = Url::parse(&format!(
        "{}/control/",
        config.upstream.trim_end_matches('/')
    ))
    .map_err(|_| anyhow::anyhow!("invalid ADGUARD_HOST"))?;
    ensure!(
        matches!(upstream.scheme(), "http" | "https"),
        "invalid ADGUARD_HOST scheme"
    );
    let (mqtt, events) = AsyncClient::builder(mqtt::options(&config)?).build();
    let listener = if let Some(port) = config.ready_port {
        Some(
            TcpListener::bind(("127.0.0.1", port))
                .await
                .context("could not bind readiness port")?,
        )
    } else {
        None
    };
    let bridge = Arc::new(Bridge {
        mqtt,
        command_topic: format!("{}/cmd", config.base),
        config,
        http: Client::builder().timeout(Duration::from_secs(30)).build()?,
        upstream,
    });
    let ready = Arc::new(AtomicBool::new(false));
    let mqtt = run_mqtt(bridge.clone(), events, ready.clone());
    let poll = async {
        if !bridge.config.poll.is_zero() {
            bridge.poll().await;
        } else {
            std::future::pending::<()>().await;
        }
    };
    let probe = async {
        if let Some(listener) = listener {
            readiness(listener, ready).await
        } else {
            std::future::pending().await
        }
    };
    let mut terminate = signal(SignalKind::terminate())?;
    tokio::select! {
        _ = mqtt => Ok(()),
        _ = poll => Ok(()),
        result = probe => result,
        _ = terminate.recv() => Ok(()),
        result = tokio::signal::ctrl_c() => Ok(result?),
    }
}
