# Research: AdGuard Home and Philips Hue Rust Ports

## Baseline and contract authority

**Decision**: Record baseline images from `2b167bd` and compare transport captures, health responses, and upstream request traces. Use explicit requirements where the malformed-input and credential-handling cases differ.

**Rationale**: AdGuard's MQTT guide says `null`, but the runtime publishes zero bytes, non-retained. The environment schema defaults `ADGUARD_TOPIC` to `adguard`; the Docker example still uses `TOPIC`. Hue's overview still refers to explicit light selection, while discovery and the MQTT guide describe all accessible lamps.

**Alternatives considered**: Use only documentation or copy the JavaScript internals line by line. Neither establishes the deployed contract.

## Async runtime, MQTT and TLS

**Decision**: Follow Ping/Display/Modbus with Tokio, Serde and tracing. Use `rumqttc-v4-next` 0.34.0 with `use-rustls-ring` and `websocket` for AdGuard Home, and verified TLS for Hue. Its MQTT 3.1.1 API preserves absent and explicitly empty credentials. Use Ping's rustls trust pattern, with system or compatible public roots plus optional PEM trust. Validate final bridge behavior with the same fixtures.

**Rationale**: The repository already has native broker-client patterns. AdGuard's MQTT-specific `NODE_EXTRA_CA_CERTS` compatibility cannot be inherited from Node; Rust must read the process-provided PEM path explicitly, preserve trust-chain and hostname verification, and test trusted, untrusted, and wrong-host certificates. Hue's existing `mqtt`/`mqtts` option stays in its YAML schema. AdGuard uses a persistent session; Hue uses a clean session. Readiness must reflect acknowledgment for the correct connection/session and command filters; use an event loop independent of slow HTTP.

**CONNECT verification**: On Rust 1.100.0, a loopback broker captured and decoded packets written by the actual `rumqttc-v4-next` 0.34.0 async event loop: no login (`0x02`), username only (`0x82`), username plus empty password (`0xc2`), and two explicitly empty fields (`0xc2`), all with clean session enabled. The older `rumqttc` 0.25.1 test emitted `0x82` for username and empty password. Map missing Hue passwords to username-only and explicit empty passwords to the username/password form. Keep this distinction covered by the candidate broker fixture.

**Transport verification**: The baseline AdGuard image became ready with `mqtt`, `tcp`, `mqtts`, `ssl`, `tls`, `ws`, and `wss` against isolated Mosquitto 2.0.22. The Rust client connected over WS and WSS with the existing request query and MQTT subprotocol, accepted trusted TLS, and rejected an untrusted CA and a wrong host. A 64 KiB QoS 0 publication and its successor arrived in order with explicit packet sizing. A loopback broker interrupted a connection before SUBACK; queued QoS 0 messages arrived in order after reconnect with both saved and lost sessions when the application reissued the unconfirmed subscription. Do not mark the application ready until it receives SUBACK. Keep extra CA roots additive (Ping's custom CA path replaces defaults).

**Intentional extension**: AdGuard's Node configuration reports `MQTT_PASSWORD=` as missing and exits. The Rust implementation must accept the explicitly empty value at the user's request while still distinguishing it from an unset required variable.

**Alternatives considered**: A Node sidecar or permissive TLS. A sidecar preserves the dependency being removed; permissive TLS regresses trust checks. Copying Display or Ping verbatim would also assume their transport/session choices are equivalent.

## HTTP, YAML and process configuration

**Decision**: Use reqwest for device HTTP, Axum for Hue's liveness/readiness, and `yaml_serde` 0.10.7 with typed Serde validation. The Node Hue image accepted the compatibility YAML fixture; the Rust parser preserved the tested fractional interval, scalar aliases, empty strings, string `yes`, and ignored extra fields. Parse `.env` without overriding process values. Map existing Node-specific operator knobs deliberately, rather than expecting the new runtime to interpret them automatically.

**Rationale**: AdGuard's upstream uses basic authentication and an operator-supplied HTTP(S) URL. Hue uses the local API and per-instance credentials in its URL; requests and errors must redact those URLs. Hue requires YAML precedence, YAML scalar compatibility, and CORS response compatibility rather than a new schema. Ping and the existing shared Node libraries supply behavioral references.

**Alternatives considered**: Add a configuration conversion or expose new health endpoints. Both add operator work and are unnecessary for parity.

## Distribution, health and rollback

**Decision**: Use standalone Cargo manifests and pinned native Docker builds, keep current UIDs/GIDs and writable-path expectations. Make release validation read crate versions and preserve image refs and aliases. Use native probe entry points where Docker CI or release smoke now invokes `node` directly.

**Rationale**: `scripts/select-release.mjs` branches on native slugs; `scripts/smoke-release-image.mjs` probes Hue via `node -e`; `scripts/check-native-readiness.sh` and AdGuard's smoke script invoke Node-specific tooling today. `.github/workflows/bridge-release.yml` targets `linux/amd64` and runs the current smoke helper against a separately checked-out tag. Dispatch the smoke probe from the tagged source's runtime so historical Node candidates still work. Operator config stays in place, so rollback is an image-only replacement.

**Alternatives considered**: Keep Node inside final images for probes or publish to a different image repository. Both defeat in-place migration goals.
