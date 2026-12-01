# Getting started

Use the Roborock app account that already contains the robot. The bridge connects through the Roborock cloud, so the Docker host needs access to the cloud and your MQTT broker.

## Configure and start

1. In `bridges/roborock/`, copy `config/config.example.yml` to `config/config.yml`.
2. Set the broker connection and one enabled account instance with an MQTT `topic` prefix. Start with `region: auto` unless you need to specify a region. See [Configuration](./configuration.md).
3. Start the service with `docker compose up -d`. If the bridge requests a verification code, complete the [authentication flow](./authentication.md) via MQTT. The [deployment guide](./deployment.md) explains how to retain the session across restarts.

## Verify MQTT publishing

Subscribe to `<instance.topic>/bridge/connected` and `<instance.topic>/devices/+/state/json`. After initialization, `bridge/connected` reports `true`; use the device state to confirm that the expected robot is being published. The retained connection value describes initialization. For missing or stale device data, see [Troubleshooting](./troubleshooting.md).
