---
layout: home

hero:
  name: WLED MQTT Bridge
  text: Instant MQTT control for WLED controllers
  tagline: One persistent WebSocket per controller, predictable MQTT topics, and Docker-ready deployment.
  image:
    src: /logo.svg
    alt: WLED MQTT Bridge logo
  actions:
    - theme: brand
      text: Get started
      link: /getting-started
    - theme: alt
      text: MQTT contract
      link: /mqtt

features:
  - title: Low-latency state
    details: State and device information arrive over WLED's persistent WebSocket instead of repeated polling.
  - title: Predictable commands
    details: Send JSON to one command topic and receive the resulting WLED state immediately.
  - title: Multiple controllers
    details: Define independent controllers and MQTT topics in one configuration file.
---

## How it works

Each configured controller has its own WebSocket connection and MQTT topic prefix. A single bridge process can therefore publish state for multiple controllers without mixing their topics.

## Set up your first controller

Follow [Getting started](./getting-started.md) before adding more devices to `config/config.yml`. The [MQTT contract](./mqtt.md) explains how to subscribe to state and why clients should publish commands without the retain flag.
