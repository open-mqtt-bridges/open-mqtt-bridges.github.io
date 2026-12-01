# Getting started

Connect one vendor account and start with a single mower. Have its serial number ready and make sure the container can reach both your broker and the vendor cloud.

## Configure and start

1. In `bridges/landroid/`, copy `config/config.example.yml` to the ignored `config/config.yml`.
2. Set the MQTT broker and create one `instances[]` entry per vendor account. Give each entry a distinct `topic` prefix.
3. List only the mower serial numbers you want exposed to MQTT in `mowers`. See [Configuration](./configuration.md) for account and mower fields.
4. Start the service with `docker compose up -d`. Keep the authentication directory writable as described in [Deployment](./deployment.md), so the cloud session can persist between restarts.

## Verify MQTT publishing

Subscribe to `<instance.topic>/connected` and `<instance.topic>/mowers/<serial>/status`. Expect `connected` to become `true` after the cloud account and configured mowers are available. The per-mower JSON reports the device's `online` state separately. See [Troubleshooting](./troubleshooting.md) if the account connects but the expected mower is missing.
