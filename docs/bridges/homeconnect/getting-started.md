# Getting started

Connect one Home Connect account and discover its appliance IDs over MQTT.

## Before you begin

Have a paired appliance, access to the matching Home Connect account, and an application in the Home Connect Developer Portal. Register the exact `redirectUri` and assign the Home Connect/SingleKey user as a test user.

## Configure and authorize

1. In `bridges/homeconnect/`, copy `config/config.example.yml` to `config/config.yml`.
2. Set the broker connection and one enabled `instances[]` entry with its own `id`, MQTT `topic`, application credentials and `redirectUri`. Use [Configuration](./configuration.md) as the field reference.
3. Start the service with `docker compose up -d`. The browser must be able to reach the authorization and callback URLs; see [Deployment](./deployment.md) for the HTTP port and writable token storage.
4. Open `<redirectUri-origin>/home-connect/authorize?instance=<instance.id>` and complete consent. See [Authentication](./authentication.md) if the callback fails.

## Verify MQTT publishing

Subscribe to `<instance.topic>/bridge/connected` and `<instance.topic>/bridge/appliances/json`. After successful discovery, the first topic reports `true` and the second contains the appliance IDs used in the [MQTT contract](./mqtt.md). A successful response from `GET /health` alone does not confirm appliance discovery.
