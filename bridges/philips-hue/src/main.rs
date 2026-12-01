mod config;
mod hue;

use anyhow::{Context, Result};
use axum::{
    Json, Router,
    extract::{Request, State},
    http::{HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use config::{Config, Protocol};
use hue::{Message, Worker};
use rumqttc::{
    AsyncClient, Event, EventLoop, MqttOptions, Outgoing, Packet, QoS, SubscribeFilterInput,
    SubscribeReasonCode, Transport,
};
use serde_json::json;
use std::{
    env,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use tokio::{
    net::TcpListener,
    signal::unix::{SignalKind, signal},
    sync::watch,
    time::{sleep, timeout},
};

#[derive(Clone)]
struct Health {
    ready: Arc<AtomicBool>,
    started: Instant,
}

async fn live(State(health): State<Health>) -> Json<serde_json::Value> {
    Json(json!({
        "status": "ok",
        "name": env!("CARGO_PKG_NAME"),
        "version": env!("CARGO_PKG_VERSION"),
        "uptime": health.started.elapsed().as_secs_f64()
    }))
}

async fn ready(State(health): State<Health>) -> impl IntoResponse {
    if health.ready.load(Ordering::Relaxed) {
        (StatusCode::OK, Json(json!({"status": "ok"})))
    } else {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({"status": "not_ready"})),
        )
    }
}

async fn preflight() -> impl IntoResponse {
    (
        StatusCode::NO_CONTENT,
        [
            (
                header::ACCESS_CONTROL_ALLOW_METHODS,
                "GET,HEAD,PUT,PATCH,POST,DELETE",
            ),
            (header::ACCESS_CONTROL_ALLOW_HEADERS, "*"),
        ],
    )
}

async fn cors(State(origin): State<HeaderValue>, request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    if origin != "*" {
        response
            .headers_mut()
            .append(header::VARY, HeaderValue::from_static("Origin"));
    }
    response
        .headers_mut()
        .insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, origin);
    response
}

fn mqtt_options(broker: config::Broker) -> Result<MqttOptions> {
    let id = if broker.client_id.is_empty() {
        uuid::Uuid::new_v4().to_string()
    } else {
        broker.client_id
    };
    let host = broker.host.trim_start_matches('[').trim_end_matches(']');
    let mut options = MqttOptions::new(id, (host, broker.port));
    options
        .set_keep_alive(broker.keep_alive_seconds)
        .set_request_channel_capacity(128)
        .set_max_packet_size(16 * 1024 * 1024, 16 * 1024 * 1024);
    match (broker.username, broker.password) {
        (username, Some(password)) => {
            options.set_credentials(username.unwrap_or_default(), password);
        }
        (Some(username), None) => {
            options.set_username(username);
        }
        (None, None) => (),
    }
    if matches!(broker.protocol, Protocol::Mqtts) {
        options.set_transport(Transport::try_tls_with_default_config()?);
    }
    Ok(options)
}

async fn mqtt_loop(
    mqtt: AsyncClient,
    mut events: EventLoop,
    workers: Vec<Worker>,
    readiness: Arc<AtomicBool>,
    reconnect: Duration,
) -> Result<()> {
    let filters: Vec<_> = workers
        .iter()
        .flat_map(|worker| {
            [
                format!("{}/bridge/command/refresh", worker.base),
                format!("{}/lights/+/command/json", worker.base),
            ]
        })
        .collect();
    let subscribe = || {
        mqtt.try_subscribe_many(
            filters
                .iter()
                .map(|filter| SubscribeFilterInput::new(filter, QoS::AtMostOnce)),
        )
    };
    let mut subscription = None;
    loop {
        match events.poll().await {
            Ok(Event::Incoming(Packet::ConnAck(_))) => {
                subscription = None;
                readiness.store(filters.is_empty(), Ordering::Relaxed);
                if !filters.is_empty() {
                    subscribe()?;
                }
            }
            Ok(Event::Outgoing(Outgoing::Subscribe(id))) => subscription = Some(id),
            Ok(Event::Incoming(Packet::SubAck(ack))) if subscription == Some(ack.pkid) => {
                let accepted = ack.return_codes.len() == filters.len()
                    && ack
                        .return_codes
                        .iter()
                        .all(|code| matches!(code, SubscribeReasonCode::Success(_)));
                readiness.store(accepted, Ordering::Relaxed);
                if !accepted {
                    tracing::warn!("broker rejected at least one Hue command filter");
                    sleep(reconnect).await;
                    subscribe()?;
                }
            }
            Ok(Event::Incoming(Packet::Publish(message))) if !message.payload.is_empty() => {
                let Ok(topic) = std::str::from_utf8(&message.topic) else {
                    continue;
                };
                for worker in &workers {
                    if topic
                        .strip_prefix(&worker.base)
                        .is_some_and(|suffix| suffix.starts_with('/'))
                        && worker
                            .requests
                            .try_send(Message {
                                topic: topic.to_owned(),
                                payload: message.payload.to_vec(),
                            })
                            .is_err()
                    {
                        tracing::warn!("could not queue Hue command");
                    }
                }
            }
            Ok(Event::Outgoing(Outgoing::Disconnect)) => return Ok(()),
            Err(_) => {
                readiness.store(false, Ordering::Relaxed);
                tracing::warn!("MQTT connection error");
                sleep(reconnect).await;
            }
            _ => (),
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt().init();
    let _ = rustls::crypto::ring::default_provider().install_default();
    let args: Vec<_> = env::args().skip(1).collect();
    if args.first().is_some_and(|arg| arg == "--healthcheck") {
        let response = reqwest::Client::builder()
            .timeout(Duration::from_secs(2))
            .build()?
            .get(format!("http://127.0.0.1:{}/health", config::http_port()?))
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;
        println!("{response}");
        return Ok(());
    }
    config::load_dotenv()?;
    let config = Config::load(&args)?;
    let origin = HeaderValue::from_str(&config::env_value("CORS_ORIGIN", "*"))
        .context("invalid CORS_ORIGIN")?;
    let listener = TcpListener::bind((
        config::env_value("HOST", "0.0.0.0").as_str(),
        config::http_port()?,
    ))
    .await
    .context("could not bind Hue health listener")?;
    let reconnect = Duration::from_millis(config.mqtt.reconnect_delay_ms);
    let (mqtt, events) = AsyncClient::builder(mqtt_options(config.mqtt)?).build();
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()?;
    let (stop, shutdown) = watch::channel(false);
    let mut workers = Vec::new();
    let mut tasks = Vec::new();
    for instance in config
        .instances
        .into_iter()
        .filter(|instance| instance.enabled)
    {
        let (worker, task) = hue::start(instance, mqtt.clone(), http.clone(), shutdown.clone())?;
        workers.push(worker);
        tasks.push(task);
    }
    let health = Health {
        ready: Arc::new(AtomicBool::new(false)),
        started: Instant::now(),
    };
    let router = Router::new()
        .route("/health", get(live).options(preflight))
        .route("/readyz", get(ready).options(preflight))
        .with_state(health.clone())
        .layer(middleware::from_fn_with_state(origin, cors));
    let mut broker = tokio::spawn(mqtt_loop(
        mqtt.clone(),
        events,
        workers,
        health.ready,
        reconnect,
    ));
    let mut terminate = signal(SignalKind::terminate())?;
    tokio::select! {
        result = &mut broker => return result?,
        result = async { axum::serve(listener, router).await } => return Ok(result?),
        _ = terminate.recv() => (),
        result = tokio::signal::ctrl_c() => result?,
    }
    let _ = stop.send(true);
    let _ = timeout(Duration::from_secs(2), async {
        for task in tasks {
            let _ = task.await;
        }
        let _ = mqtt.disconnect().await;
        let _ = broker.await;
    })
    .await;
    Ok(())
}
