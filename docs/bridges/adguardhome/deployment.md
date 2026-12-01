# Deployment

The Rust image runs as UID/GID `1000:1000`. Existing Compose environment settings and read-only mounts at `/app/.env` continue to work. Grant the container user or group read access to any mounted configuration.

The image defaults `BRIDGE_READY_PORT` to `38083` on loopback. Use `adguard-mqtt-bridge --readycheck` inside the container to check broker connection and command subscription. The probe does not test the AdGuard Home API.

### 🐋 Docker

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
      ADGUARD_HOST: 192.168.178.11
      ADGUARD_USERNAME: admin
      ADGUARD_PASSWORD: secret
      ADGUARD_TOPIC: adguard
```
