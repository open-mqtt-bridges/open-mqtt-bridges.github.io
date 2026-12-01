use crate::config::Instance;
use anyhow::{Result, ensure};
use reqwest::{Client, Url};
use rumqttc::{AsyncClient, PublishOptions};
use serde::Deserialize;
use serde_json::{Map, Value};
use std::{
    collections::{HashMap, HashSet},
    future::pending,
};
use tokio::{
    sync::{mpsc, watch},
    task::{AbortHandle, JoinHandle, JoinSet},
    time::{Instant, MissedTickBehavior, interval_at},
};

pub struct Message {
    pub topic: String,
    pub payload: Vec<u8>,
}

pub struct Worker {
    pub base: String,
    pub requests: mpsc::Sender<Message>,
}

#[derive(Deserialize)]
struct Command {
    state: Map<String, Value>,
}

fn topic_segment(value: &str) -> bool {
    !value.is_empty() && !value.contains('/')
}

fn command(payload: &[u8]) -> Option<Map<String, Value>> {
    let state = serde_json::from_slice::<Command>(payload).ok()?.state;
    (!state.is_empty()
        && state.iter().all(|(key, value)| {
            !key.is_empty()
                && (value.is_boolean()
                    || value.is_number()
                    || value.is_string()
                    || value
                        .as_array()
                        .is_some_and(|values| values.iter().all(Value::is_number)))
        }))
    .then_some(state)
}

async fn publish(mqtt: &AsyncClient, topic: String, payload: impl Into<String>) {
    if mqtt
        .publish(topic, payload.into(), PublishOptions::at_most_once())
        .await
        .is_err()
    {
        tracing::warn!("could not enqueue Hue publication");
    }
}

fn start_refresh(
    current: &mut Option<JoinHandle<reqwest::Result<Map<String, Value>>>>,
    http: &Client,
    endpoint: &Url,
) {
    if let Some(task) = current.take() {
        task.abort();
    }
    let http = http.clone();
    let endpoint = endpoint.clone();
    *current = Some(tokio::spawn(async move {
        http.get(endpoint)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }));
}

async fn refresh_result(
    current: &mut Option<JoinHandle<reqwest::Result<Map<String, Value>>>>,
) -> Option<Map<String, Value>> {
    if let Some(task) = current {
        task.await.ok().and_then(Result::ok)
    } else {
        pending().await
    }
}

async fn publish_lights(
    mqtt: &AsyncClient,
    base: &str,
    lights: Map<String, Value>,
) -> HashSet<String> {
    let mut ids = HashSet::new();
    for (id, value) in lights {
        let Value::Object(mut info) = value else {
            continue;
        };
        if !topic_segment(&id) {
            continue;
        }
        let state = info
            .remove("state")
            .and_then(|state| match state {
                Value::Object(fields) => Some(fields),
                _ => None,
            })
            .unwrap_or_default();
        for (section, fields) in [("info", info), ("state", state)] {
            let topic = format!("{base}/lights/{id}/{section}");
            publish(
                mqtt,
                format!("{topic}/json"),
                Value::Object(fields.clone()).to_string(),
            )
            .await;
            for (key, value) in fields {
                if topic_segment(&key)
                    && (value.is_string() || value.is_number() || value.is_boolean())
                {
                    let value = value
                        .as_str()
                        .map_or_else(|| value.to_string(), str::to_owned);
                    publish(mqtt, format!("{topic}/{key}"), value).await;
                }
            }
        }
        ids.insert(id);
    }
    ids
}

pub fn start(
    instance: Instance,
    mqtt: AsyncClient,
    http: Client,
    shutdown: watch::Receiver<bool>,
) -> Result<(Worker, JoinHandle<()>)> {
    let mut lights = Url::parse(&format!("http://{}", instance.host))
        .map_err(|_| anyhow::anyhow!("invalid Hue instance host"))?;
    ensure!(lights.host().is_some(), "invalid Hue instance host");
    lights
        .path_segments_mut()
        .map_err(|_| anyhow::anyhow!("invalid Hue endpoint"))?
        .pop_if_empty()
        .extend(["api", instance.username.as_str(), "lights"]);
    // The existing runtime checks its configured interval on one-second ticks.
    let seconds = instance.interval()?.as_secs_f64().ceil().max(1.0);
    let every = std::time::Duration::try_from_secs_f64(seconds)?;
    let (sender, receiver) = mpsc::channel(32);
    let base = instance.topic;
    let task = tokio::spawn(run(
        base.clone(),
        lights,
        every,
        mqtt,
        http,
        receiver,
        shutdown,
    ));
    Ok((
        Worker {
            base,
            requests: sender,
        },
        task,
    ))
}

async fn run(
    base: String,
    lights: Url,
    every: std::time::Duration,
    mqtt: AsyncClient,
    http: Client,
    mut commands: mpsc::Receiver<Message>,
    mut shutdown: watch::Receiver<bool>,
) {
    let connected = format!("{base}/bridge/connected");
    let refresh_topic = format!("{base}/bridge/command/refresh");
    let light_prefix = format!("{base}/lights/");
    let mut discovered = HashSet::new();
    let mut refresh = None;
    let mut writes = JoinSet::new();
    let mut current_writes: HashMap<String, AbortHandle> = HashMap::new();
    let mut timer = interval_at(Instant::now() + every, every);
    timer.set_missed_tick_behavior(MissedTickBehavior::Delay);
    publish(&mqtt, connected.clone(), "false").await;
    start_refresh(&mut refresh, &http, &lights);
    loop {
        tokio::select! {
            _ = shutdown.changed() => break,
            _ = timer.tick() => start_refresh(&mut refresh, &http, &lights),
            response = refresh_result(&mut refresh) => {
                refresh = None;
                if let Some(response) = response {
                    discovered = publish_lights(&mqtt, &base, response).await;
                    publish(&mqtt, connected.clone(), "true").await;
                } else {
                    tracing::warn!("could not refresh Hue lights");
                    publish(&mqtt, connected.clone(), "false").await;
                }
            }
            Some(Ok((task_id, (light, success)))) = writes.join_next_with_id(), if !writes.is_empty() => {
                if current_writes.get(&light).is_some_and(|task| task.id() == task_id) {
                    current_writes.remove(&light);
                    if success {
                        start_refresh(&mut refresh, &http, &lights);
                    } else {
                        tracing::warn!("could not update Hue light");
                    }
                }
            }
            Some(message) = commands.recv() => {
                if message.payload.is_empty() { continue; }
                if message.topic == refresh_topic {
                    publish(&mqtt, message.topic, "").await;
                    start_refresh(&mut refresh, &http, &lights);
                    continue;
                }
                let Some(light) = message.topic.strip_prefix(&light_prefix)
                    .and_then(|suffix| suffix.strip_suffix("/command/json"))
                    .filter(|light| discovered.contains(*light)) else { continue; };
                let Some(state) = command(&message.payload) else { continue; };
                let light = light.to_owned();
                if let Some(task) = current_writes.remove(&light) { task.abort(); }
                publish(&mqtt, message.topic, "").await;
                let mut url = lights.clone();
                url.path_segments_mut().expect("HTTP URL").extend([light.as_str(), "state"]);
                let request = http.put(url).json(&state);
                let task_light = light.clone();
                current_writes.insert(light, writes.spawn(async move {
                    let success = request.send().await.and_then(reqwest::Response::error_for_status).is_ok();
                    (task_light, success)
                }));
            }
        }
    }
    writes.abort_all();
    if let Some(task) = refresh {
        task.abort();
    }
    publish(&mqtt, connected, "false").await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_hue_state() {
        assert!(command(br#"{"state":{"on":true,"xy":[0.2,0.3]}}"#).is_some());
        for invalid in [
            r#"{"state":{}}"#,
            r#"{"state":{"xy":[true]}}"#,
            r#"{"state":{"bad":{}}}"#,
        ] {
            assert!(command(invalid.as_bytes()).is_none());
        }
    }
}
