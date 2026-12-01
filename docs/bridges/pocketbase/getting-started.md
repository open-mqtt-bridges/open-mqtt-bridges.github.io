# Getting started

Start with one PocketBase collection and one MQTT topic prefix. The configured PocketBase identity needs list and view access to that collection.

Use `events` to react to changes, `latest` for a current snapshot, or `records` for a retained view of each record. The [MQTT contract](./mqtt.md) explains the retention behavior of each mode.

## Configure the connection and collection

Copy the tracked examples and then replace every placeholder with your own deployment values:

```bash
cp .env.example .env
cp config/config.example.yml config/config.yml
```

Use the PocketBase server URL in `.env`. Dashboard URLs ending in `/_/` are normalized automatically.

In `config/config.yml`, replace the example collection names and topics with your own, or keep the example entries if you are connecting [Beszel](./beszel.md). See [Configuration](./configuration.md) for the available publishing modes.

## Start the bridge

Start the bridge with Docker Compose:

```bash
docker compose up -d
```

## Verify MQTT publishing

For `records` mode, subscribe to `<topic>/records/#` with a separate MQTT client and check a known record. For `events` mode, subscribe to `<topic>/events/#` before changing a test record because event messages are not retained. If you kept the Beszel examples, `mosquitto_sub -v -t 'home/beszel/#'` shows their topic tree.

The default health endpoint, `http://localhost:3000/health`, reports process liveness. If MQTT stays empty, inspect the logs for broker or PocketBase errors and see [Troubleshooting](./troubleshooting.md).
