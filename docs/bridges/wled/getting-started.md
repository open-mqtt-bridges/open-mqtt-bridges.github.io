# Getting started

Start with one WLED controller. The bridge opens a WebSocket to the controller and publishes its state to MQTT.

## Configure and start

1. In `bridges/wled/`, copy `config/config.example.yml` to `config/config.yml`.
2. Set the broker connection and keep one enabled WLED instance. Set its `host` to an address reachable from the container and give it a dedicated `topic` prefix. See [Configuration](./configuration.md) for reconnect and timing options.
3. Start the service with `docker compose up -d`. Review [Deployment](./deployment.md) for the configuration mount and any health-probe port mapping.

## Verify MQTT publishing

Subscribe to `<instance.topic>/connected` and `<instance.topic>/json`. Expect `connected: true` and a JSON state snapshot. The availability message is not retained; if you subscribe after startup, keep listening for the periodic refresh, which normally arrives within about 30 seconds. If no updates arrive, see [Troubleshooting](./troubleshooting.md).
