# Getting started

Connect one AdGuard Home server to an MQTT broker and confirm that the bridge can publish its status and DNS statistics.

The bridge slows polling after consecutive upstream failures. It can also handle commands to refresh status or statistics and toggle protection; see the [MQTT contract](./mqtt.md).

## Before you begin

- Have the AdGuard Home URL and credentials available. Use the same scheme and port as the server's web interface.
- Check that the Docker host can reach both AdGuard Home and the MQTT broker. Have the broker credentials and TLS settings ready if required.

## Configure and start

1. Copy the Compose example from [Deployment](./deployment.md) to `compose.yaml`.
2. Set `MQTT_HOST` to the broker hostname and `ADGUARD_HOST` to the full AdGuard Home URL, such as `http://adguard.example.net`.
3. Replace the sample credentials and choose an `ADGUARD_TOPIC` prefix. See [Configuration](./configuration.md) for private CA certificates and polling options.
4. Run `docker compose up -d`, then `docker compose logs -f adguard-mqtt-bridge` to watch startup.

## Verify MQTT publishing

Subscribe to `<prefix>/status` and `<prefix>/stats` using the prefix you configured. With polling enabled and both JSON publishing options at their defaults, the bridge publishes complete status and statistics as JSON under those topics.

If the topics stay empty, check both broker connectivity and the AdGuard Home URL and credentials in the container logs. If only child topics appear, check `PUSH_JSON_OBJECT` and `PUSH_JSON_KEYS` before changing the subscriber.

The container's `--readycheck` verifies the broker connection and command subscription. The status and statistics topics confirm that the AdGuard Home API is returning data as well.
