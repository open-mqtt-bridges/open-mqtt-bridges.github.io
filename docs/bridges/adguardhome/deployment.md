# Deployment

The Rust image runs as UID/GID `1000:1000`. Existing Compose environment settings and read-only mounts at `/app/.env` continue to work. Grant the container user or group read access to any mounted configuration.

The image defaults `BRIDGE_READY_PORT` to `38083` on loopback. Use `adguard-mqtt-bridge --readycheck` inside the container to check broker connection and command subscription. The probe does not test the AdGuard Home API.

<a id="🐋-docker"></a>

## Docker

Save this example as `compose.yaml`. Replace the broker and AdGuard Home details before starting it. Set `ADGUARD_HOST` to a full URL including the scheme.

```yaml
# compose.yaml

services:
  adguard-mqtt-bridge:
    container_name: adguard-mqtt-bridge
    image: ghcr.io/tobiaswaelde/adguard-mqtt-bridge
    restart: always
    environment:
      MQTT_HOST: 192.168.1.10
      MQTT_PORT: 1883
      MQTT_USERNAME: username
      MQTT_PASSWORD: password
      ADGUARD_HOST: http://192.168.178.11
      ADGUARD_USERNAME: admin
      ADGUARD_PASSWORD: secret
      ADGUARD_TOPIC: adguard
```

Run `docker compose up -d` to start the service or apply changes to its environment. In `docker compose logs adguard-mqtt-bridge`, check for errors connecting to the broker or signing in to AdGuard Home. Then follow the [MQTT publishing check](./getting-started.md#verify-mqtt-publishing).
