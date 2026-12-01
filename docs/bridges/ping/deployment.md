# Deployment

The supplied Compose file builds the Ping bridge locally. It supports Linux on `linux/amd64` and `linux/arm64`. Prepare `bridge.toml` as described in [Getting started](./getting-started.md), then run these commands from `bridges/ping/`:

```bash
docker compose config --quiet
docker compose up -d --build
docker compose logs -f ping
```

## Container permissions

Compose mounts `bridge.toml` read-only and runs the container with all Linux capabilities dropped. The `net.ipv4.ping_group_range` setting lets the service group open ICMP datagram sockets. If the runtime rejects that setting, follow the [ICMP permissions guide](./operations.md#icmp-permissions).

## Monitoring and upgrades

Use the [health endpoints](./operations.md#health-endpoints) for process and broker checks. The default listener is inside the container and is not published to the host. A device timing out is a valid probe result and does not, by itself, make the service unready.

Back up `bridge.toml` before updating. For a replacement of an existing publisher, follow the [cutover and rollback steps](./operations.md#legacy-cutover-and-rollback) to avoid two bridges publishing to the same topic.
