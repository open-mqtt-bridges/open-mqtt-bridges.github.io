# Implementation Plan: Port AdGuard Home and Philips Hue to Rust

**Branch**: `107-port-adguard-home-and-philips-hue-bridges-to-rust` | **Date**: 2026-12-01 | **Spec**: [spec.md](spec.md)

**Input**: `specs/912-port-adguard-hue-to-rust/spec.md`

## Summary

Replace the two Node runtimes with independent Rust binaries. Port and verify AdGuard Home first; carry the broker test approach into Philips Hue. Treat configuration, MQTT, runtime probes, and container identity as migration boundaries. Use controlled upstreams and a real local broker to compare the replacement with the Node baseline at `2b167bd`.

## Technical Context

**Language/Version**: Rust edition 2024, Rust 1.100.0 following Ping, one pinned toolchain and committed `Cargo.lock` per bridge.

**Primary Dependencies**: Tokio, Serde/JSON, tracing, `rumqttc-v4-next` as the MQTT 3.1.1 candidate with verified TLS required, reqwest for upstream HTTP; dotenv parsing for both bridges, Serde-compatible YAML and Axum for Hue. See [research](research.md) for choices and validation boundaries.

**Storage**: Existing environment and mounted files; read-only runtime config, no database, no data migration. Broker session ownership remains unchanged.

**Testing**: Locked Rust checks, differential protocol/config fixtures, Mosquitto and HTTP stubs, TLS trust cases, exact-image smoke, repository selector/release tests, replacement and rollback drills.

**Target Platform**: Existing `linux/amd64` release target and non-root container deployments; preserve operator overrides.

**Project Type**: Two independently built and released bridge binaries in the monorepo.

**Performance Goals**: Preserve poll and reconnect defaults and command responsiveness; broker I/O stays responsive when an upstream is slow or down; finite HTTP timeouts and bounded in-flight work.

**Constraints**: No Node runtime in either new image. No required configuration edit, topic migration, registry move or release/deployment operation in this feature. Other bridges retain their tooling and behavior.

**Scale/Scope**: One upstream and broker for AdGuard Home; one broker and multiple independently isolated Hue instances per Hue process.

## Constitution Check

| Principle                           | Design gate                                                                                                                                        |
| ----------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------- |
| I. Compatibility                    | Freeze existing configuration, wire behavior, probes and image/tag identity against Node fixtures; follow [contracts](contracts/compatibility.md). |
| II. Scoped ownership                | Only the two authorized runtime ports and their owning CI, release metadata and docs; separate crate lockfiles and existing CI conventions.        |
| III. Credential protection          | Synthetic fixtures and private CA material generated locally; no real endpoints, credentials, or credential-bearing URLs in logs.                  |
| IV. Documentation and accessibility | Update owning en-US bridge guides and runtime matrix; website behavior is outside scope.                                                           |
| V. Verified delivery                | Independent checks and rollback for both bridges; task commits, issue, implementation, and release remain separate workflow decisions.             |

**Post-design**: Pass. The explicit language change is limited to the requested bridge runtimes. Release compatibility and negative cases are defined in the contract and validation guide.

## Project Structure

### Documentation (this feature)

```text
specs/912-port-adguard-hue-to-rust/
├── spec.md
├── checklists/requirements.md
├── plan.md
├── research.md
├── data-model.md
├── contracts/compatibility.md
└── quickstart.md
```

### Source Code (repository root)

```text
bridges/adguardhome/{Cargo.toml,Cargo.lock,rust-toolchain.toml,Dockerfile,src/,tests/}
bridges/philips-hue/{Cargo.toml,Cargo.lock,rust-toolchain.toml,Dockerfile,src/,tests/,config/}
.github/{bridge-checks.json,dependabot.yml,workflows/bridge-ci.yml}
scripts/{select-bridges.mjs,select-release.mjs,smoke-release-image.mjs,check-native-readiness.sh}
test/
docs/{development.md,bridges/adguardhome/,bridges/philips-hue/}
```

**Structure Decision**: Keep each slug, container build context, README, and guide root. Use existing Rust crates as references; no new workspace or shared crate is required. Inspect runtime-specific Docker contexts, selectors, metadata, smoke scripts, and tests at each cutover.

## Design and rollout order

1. **Capture baselines**: Build the last Node images from the recorded revision in an isolated checkout. Record contract fixtures: MQTT payloads and flags, readiness and reconnect, upstream requests, image defaults, and config behavior. Exercise ambiguous cases before replacing code, including retained input and AdGuard WebSocket URL handling. Document runtime-backed corrections to stale guide examples.
2. **AdGuard Home**: Implement environment parsing, HTTP reads and protection requests, poll/backoff, serialized commands, broker connection, TLS and readiness. Verify parity including private CA tests and same-mount container smoke. Switch its CI, release manifest lookup and smoke probe with its own image cutover.
3. **Philips Hue**: Implement YAML and environment compatibility, per-instance discovery/polling, independent light command routing, single broker session, and HTTP probes. Preserve command acknowledgment ordering and refresh behavior. Switch only its CI/release path after parity. Preserve its changelog; inventory and carry forward pending changeset notes before retiring any Node-only metadata.
4. **Verification and rollback**: Run [quickstart](quickstart.md) for both boundaries, run root tests and build the guides. Make Docker and scripts consume crate versions while preserving Git and image naming; remove obsolete Node-only files for each port only with its validated cutover. In any approved rollout, keep the old digest, stop the old consumer, replace one bridge at a time, and restore the old digest if readiness or contract checks fail. Never run old and new consumers together on production command topics.
