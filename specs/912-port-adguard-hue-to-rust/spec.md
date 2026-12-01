# Feature Specification: Port AdGuard Home and Philips Hue to Rust

**Feature Branch**: `107-port-adguard-home-and-philips-hue-bridges-to-rust`

**Created**: 2026-12-01

**Status**: Draft

**Input**: Port the AdGuard Home and Philips Hue MQTT bridges to Rust.

## User Scenarios & Testing

### User Story 1 - Upgrade AdGuard Home in place (Priority: P1)

As an operator, I can replace the existing bridge image and keep my settings, DNS statistics subscriptions, and protection automations.

**Why this priority**: AdGuard Home is the first independent migration and validates that existing deployments can switch without changing configuration.

**Independent Test**: Start the old and new images in turn with the same configuration, a broker, and a controlled AdGuard Home API. Compare published messages and upstream calls.

**Acceptance Scenarios**:

1. **Given** a working configuration, **when** the replacement starts, **then** existing subscribers receive status, statistics, and availability on the same topics.
2. **Given** a command publisher, **when** it requests status or statistics or changes protection, **then** existing command payloads, protection duration and acknowledgment semantics still work.
3. **Given** broker or device loss, **when** the dependency returns, **then** the bridge recovers without restart; disabling scheduled polling still allows commands.

### User Story 2 - Upgrade Philips Hue in place (Priority: P2)

As an operator, I can replace the Hue bridge image and keep my per-instance configuration, light automations, discovery, and health monitors.

**Why this priority**: Hue is independently deployable and adds multi-instance and HTTP health compatibility to the work.

**Independent Test**: Use two enabled Hue instances and a disabled instance, a broker, and controlled Hue API responses. Compare discovery, commands, and probes with the previous image.

**Acceptance Scenarios**:

1. **Given** an existing YAML configuration, **when** the replacement starts, **then** each enabled instance discovers and publishes lights under its existing topic; disabled instances make no upstream requests.
2. **Given** a discovered light, **when** an existing automation sends a valid command, **then** the command is acknowledged and applied only to the intended instance and light; refresh requests still rediscover lights.
3. **Given** a broker interruption, **when** the broker returns, **then** readiness recovers after subscription acknowledgment and a subsequent command succeeds without restarting the bridge.

### User Story 3 - Roll back either bridge independently (Priority: P3)

As a maintainer or operator, I can restore the previous image without rewriting configuration or leaving two active command consumers.

**Why this priority**: A working rollback keeps device-control downtime and deployment risk bounded.

**Independent Test**: Replace and roll back each image in an isolated environment using the same configuration, mounts, and broker identity.

**Acceptance Scenarios**:

1. **Given** a previously working image digest, **when** the replacement is stopped and the previous image is restored, **then** the old image starts and receives commands with the unchanged configuration.

### Edge Cases

- Invalid JSON, empty acknowledgments, unknown Hue light IDs, and wrong-instance topics must not issue device writes or kill command handling.
- Broker loss with and without a saved session, private-CA validation failure, upstream outages, and shutdown must be observable through the existing signals.
- Documentation and runtime may disagree about defaults or examples; compatibility tests must establish the working contract before implementation.

## Requirements

### Functional Requirements

- **FR-001**: Both replacement bridges MUST use Rust and preserve working operator configuration, defaults, precedence, container identities, mount paths, and runtime access as applicable.
- **FR-002**: AdGuard Home MUST preserve MQTT status, statistics, online and command topics, existing payload modes, acknowledgments, polling and recovery behavior, and protection commands.
- **FR-003**: AdGuard Home MUST preserve its broker TLS trust and hostname checks, including the existing private-CA configuration and readiness behavior.
- **FR-004**: Philips Hue MUST preserve configured instance boundaries, light discovery and refresh, per-light JSON and scalar publications, commands and acknowledgments, and availability.
- **FR-005**: Philips Hue MUST preserve HTTP liveness, readiness, CORS, and bind settings. Both bridges MUST restore acknowledged command subscriptions after broker loss without replaying application writes on their own.
- **FR-006**: Each bridge MUST be independently buildable, verifiable, replaceable, and reversible. Existing image/tag conventions MUST remain valid.
- **FR-007**: Both bridges MUST reject malformed commands without writes or loss of processing and MUST avoid logging credentials, including values embedded in upstream URLs.

### Key Entities

- **Bridge configuration**: Broker connection, authentication, deployment settings, and either one AdGuard upstream or multiple Hue instances.
- **Command**: Topic, payload, target and acknowledgment; may request data, change DNS protection, or update light state.
- **Observed state**: Upstream snapshots, light inventory, availability and broker/subscription readiness.

## Success Criteria

### Measurable Outcomes

- **SC-001**: Both images pass their configuration, MQTT and health contract fixtures with zero required deployment edits and no unapproved differences.
- **SC-002**: Each bridge resumes command handling after every tested broker recovery scenario without restarting; every rejected-command fixture yields zero upstream writes and a subsequent valid command succeeds.
- **SC-003**: Both bridges pass a replacement and rollback drill with the original configuration and one active consumer per existing topic namespace.

## Assumptions

- One feature covers both bridges, with AdGuard Home first and separate validation and rollout checkpoints.
- Existing working behavior is the baseline. This scope excludes new configuration formats, device APIs, other bridges, publishing, and production deployment.
- Isolated fixtures provide deterministic automated validation; staging device checks precede any separately authorized production rollout.
