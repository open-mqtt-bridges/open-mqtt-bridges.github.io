# Research: AdGuard Home and Philips Hue Rust Ports

## Baseline and contract authority

**Decision**: Record baseline images from `2b167bd` and compare transport captures, health responses, and upstream request traces. Use explicit requirements where the malformed-input and credential-handling cases differ.

**Rationale**: AdGuard's MQTT guide says `null`, but the runtime publishes zero bytes, non-retained. The environment schema defaults `ADGUARD_TOPIC` to `adguard`; the Docker example still uses `TOPIC`. Hue's overview still refers to explicit light selection, while discovery and the MQTT guide describe all accessible lamps.

**Alternatives considered**: Use only documentation or copy the JavaScript internals line by line. Neither establishes the deployed contract.

## Async runtime, MQTT and TLS

**Decision**: Follow Ping/Display/Modbus with Tokio, Serde, tracing and rumqttc. Plan explicit transport configuration and use Ping's rustls trust pattern, with system or compatible public roots plus optional PEM trust. Characterize every functioning AdGuard MQTT URL variant (the runtime takes an unrestricted protocol string) and enable compatible WebSocket support where the baseline connects. Verify the selected client and features with local transport fixtures before choosing the final lockfile.

**Rationale**: The repository already has native broker-client patterns. AdGuard's MQTT-specific `NODE_EXTRA_CA_CERTS` compatibility cannot be inherited from Node; Rust must read the process-provided PEM path explicitly, preserve trust-chain and hostname verification, and test trusted, untrusted, and wrong-host certificates. Hue's existing `mqtt`/`mqtts` option stays in its YAML schema. AdGuard uses a persistent session; Hue uses a clean session. Readiness must reflect acknowledgment for the correct connection/session and command filters; use an event loop independent of slow HTTP.

**Library gate**: MQTT.js dispatches `mqtt`/`tcp`, `mqtts`/`ssl`/`tls`, and `ws`/`wss`; baseline the accepted aliases, WebSocket target/query and `mqtt` subprotocol. Ping's vendored rumqttc supports WS/WSS with the relevant features and has a repository-specific TLS dependency patch; inspect its `PATCHES.md` before applying the same dependency choice. Keep extra CA roots additive (Ping's custom CA path replaces defaults). Check optional versus explicitly empty login fields, IPv6/hostname validation, and statistics exceeding rumqttc's default packet limit. Test offline QoS 0 publications and matching reconnect ordering explicitly because rumqttc clears pending work on loss of broker session. If the crate cannot express a required CONNECT or transport form, use the smallest maintained compatible adaptation before signing off the baseline.

**Alternatives considered**: A Node sidecar or permissive TLS. A sidecar preserves the dependency being removed; permissive TLS regresses trust checks. Copying Display or Ping verbatim would also assume their transport/session choices are equivalent.

## HTTP, YAML and process configuration

**Decision**: Use reqwest for device HTTP and Axum for Hue's liveness/readiness. Use Serde for typed Hue validation and select a maintained Serde-compatible YAML parser by comparing against `js-yaml` fixtures; use Display/Modbus's `serde_yaml` configuration as a reference. Parse `.env` without overriding process values. Map existing Node-specific operator knobs deliberately, rather than expecting the new runtime to interpret them automatically.

**Rationale**: AdGuard's upstream uses basic authentication and an operator-supplied HTTP(S) URL. Hue uses the local API and per-instance credentials in its URL; requests and errors must redact those URLs. Hue requires YAML precedence, YAML scalar compatibility, and CORS response compatibility rather than a new schema. Ping and the existing shared Node libraries supply behavioral references.

**Alternatives considered**: Add a configuration conversion or expose new health endpoints. Both add operator work and are unnecessary for parity.

## Distribution, health and rollback

**Decision**: Use standalone Cargo manifests and pinned native Docker builds, keep current UIDs/GIDs and writable-path expectations. Make release validation read crate versions and preserve image refs and aliases. Use native probe entry points where Docker CI or release smoke now invokes `node` directly.

**Rationale**: `scripts/select-release.mjs` branches on native slugs; `scripts/smoke-release-image.mjs` probes Hue via `node -e`; `scripts/check-native-readiness.sh` and AdGuard's smoke script invoke Node-specific tooling today. `.github/workflows/bridge-release.yml` targets `linux/amd64` and runs the current smoke helper against a separately checked-out tag. Dispatch the smoke probe from the tagged source's runtime so historical Node candidates still work. Operator config stays in place, so rollback is an image-only replacement.

**Alternatives considered**: Keep Node inside final images for probes or publish to a different image repository. Both defeat in-place migration goals.
