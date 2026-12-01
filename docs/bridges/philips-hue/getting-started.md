# Getting started

Connect one physical Hue Bridge and confirm that its lights are discovered over the local API.

## Before you begin

Find the Hue Bridge's local address and check that the container can reach it. Create a Hue API username by pressing the link button as described in [Authentication](./authentication.md).

## Configure and start

1. In `bridges/philips-hue/`, copy `config/config.example.yml` to `config/config.yml`.
2. Enter the MQTT broker connection and set the Hue instance's `host`, `username`, and MQTT `topic`. See [Configuration](./configuration.md) for polling and multi-bridge options.
3. Start the service with `docker compose up -d`. Use [Deployment](./deployment.md) for container and health-probe settings.

## Verify MQTT publishing

Watch `<instance.topic>/#`. The bridge publishes `true` on `<instance.topic>/bridge/connected` after successfully discovering lights. Confirm that state appears for an expected light before publishing commands. If discovery fails, check the Hue address, API username and container connectivity in [Troubleshooting](./troubleshooting.md).
