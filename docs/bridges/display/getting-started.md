# Getting started

Start with one external monitor on a Linux host. The bridge reads DDC/CI controls such as brightness, contrast, input source and power mode and exposes them through MQTT.

## Before you begin

Enable DDC/CI in the monitor's settings if it has a toggle. Run `i2cdetect -l` on the host to list adapters. A monitor, dock, cable, or adapter that does not pass through DDC/CI cannot be controlled by the bridge. See [Hardware](./hardware.md) for adapter selection.

## Configure and start

1. In `bridges/display/`, copy `config/config.example.yml` to `config/config.yml`.
2. Set the broker address, credentials and a dedicated `topic` prefix in [Configuration](./configuration.md).
3. Use the [deployment example](./deployment.md) to map the relevant `/dev/i2c-*` adapter and the host `i2c` group into the container.
4. Start the service with `docker compose up --build -d`.

## Verify MQTT publishing

Subscribe to `<topic>/displays/+/identity` and confirm that the reported model matches the connected monitor. Identity messages are retained. If the bridge reports no displays, check for missing adapter mappings or permission errors in the container logs and see [Troubleshooting](./troubleshooting.md).
