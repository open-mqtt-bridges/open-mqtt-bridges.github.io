# AdGuard Home MQTT Bridge

Connect AdGuard Home to MQTT to monitor DNS filtering and expose protection controls to your automations.

## What the bridge publishes

The bridge publishes service status and DNS statistics under the configured topic prefix. It polls at `ADGUARD_POLL_INTERVAL` while the service is reachable and slows to `ADGUARD_TIMEOUT_DURATION` after `ADGUARD_TIMEOUT` of failed requests.

## Set up your first connection

Follow [Getting started](./getting-started.md) to bring up the bridge and confirm it is receiving data from AdGuard Home. For consumers and automations, the [MQTT contract](./mqtt.md) describes the topic and payload for each command.
