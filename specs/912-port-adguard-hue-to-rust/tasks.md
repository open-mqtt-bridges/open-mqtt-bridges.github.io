---
description: 'Implementation tasks for the AdGuard Home and Philips Hue Rust ports'
---

# Tasks: Port AdGuard Home and Philips Hue to Rust

**Input**: [Specification](spec.md), [plan](plan.md), [research](research.md), [data model](data-model.md), [compatibility contract](contracts/compatibility.md), and [quickstart](quickstart.md).

**Format**: `[ID] [P?] [Story?] Description`. `[P]` marks independent tasks with no overlapping files. Commit each completed task after verification.

## Phase 1: Setup

**Purpose**: Establish repeatable local fixtures while keeping both current entry points working.

- [x] T001 Record the Node build revision and fixture invocation in `specs/912-port-adguard-hue-to-rust/quickstart.md`; verify both baseline images build and start with synthetic configs on an isolated broker network.

## Phase 2: Foundational

**Purpose**: Establish the runtime and release compatibility gates before replacing application code.

- [x] T002 Record and exercise the transport/library fixtures specified in `specs/912-port-adguard-hue-to-rust/research.md` under `bridges/adguardhome/tests/fixtures/` and `bridges/philips-hue/tests/fixtures/`; settle the MQTT CONNECT, offline QoS 0, TLS and packet-size checks and Hue YAML compatibility, with expectations from the Node baseline.

## Phase 3: User Story 1 - Upgrade AdGuard Home in place (P1, MVP)

**Independent test**: Run the old and new AdGuard images in turn with the same env, broker, and stub upstream; compare telemetry, commands, TLS, and broker recovery.

- [x] T003 [US1] Capture AdGuard status/stats, exact topic and acknowledgment flags, upstream command ordering, polling-disabled behavior, and reconnect/TLS expectations in `bridges/adguardhome/tests/fixtures/`; reproduce the malformed-input regression against the old path and use the fixtures as the candidate's acceptance cases.
- [x] T004 [US1] Build the Rust bridge in `bridges/adguardhome/Cargo.toml` and `bridges/adguardhome/src/`; preserve env precedence, the rule “interval `0` disables scheduled polling only,” persistent MQTT subscriptions, polling backoff, output modes, protection duration and empty non-retained acknowledgments. Implement the loopback readiness byte and additive extra-CA trust. Verify `bridges/adguardhome/tests/broker_contract.rs` and locked Rust checks alongside the still-working Node container path.
- [ ] T005 [US1] Cut over `bridges/adguardhome/Dockerfile`, `bridges/adguardhome/test/container-smoke.sh`, `.github/workflows/bridge-ci.yml`, `scripts/select-release.mjs`, `scripts/smoke-release-image.mjs`, and `scripts/check-native-readiness.sh`; move dependency tracking to Cargo, preserve UID/GID, read-only support and unprefixed immutable tags, and update `docs/bridges/adguardhome/`. Retire obsolete Node files after exact-image checks and retain historical image coverage in `test/release-smoke.test.mjs`.

## Phase 4: User Story 2 - Upgrade Philips Hue in place (P2)

**Independent test**: Compare Node and Rust Hue images against the same broker, two enabled upstream stubs and one disabled instance; test probes independently of upstream reachability.

- [ ] T006 [US2] Capture Hue config precedence, YAML corner cases, multi-instance topics, command and HTTP traces, CORS and health results in `bridges/philips-hue/tests/fixtures/`; include rejected SUBACK, all-disabled config, wrong-instance commands, unknown light IDs, and superseded updates.
- [ ] T007 [US2] Build the Rust bridge in `bridges/philips-hue/Cargo.toml` and `bridges/philips-hue/src/`; enforce “Validate duplicate IDs/topics even across disabled entries. Only enabled instances connect, poll, subscribe and publish.” Preserve full JSON and scalar topic separation, command validation, per-light cancellation, a clean shared broker session, and HTTP probe contracts. Verify locked Rust checks and `bridges/philips-hue/tests/broker_contract.rs` before switching the image.
- [ ] T008 [US2] Cut over `bridges/philips-hue/Dockerfile`, `.github/bridge-checks.json`, `.github/workflows/bridge-ci.yml`, `.github/dependabot.yml`, and the repository release helpers; preserve container UID, Compose overrides, `/app/config`, `v`-prefixed immutable tags, and older Node-tag smoke dispatch. Preserve pending release notes from `bridges/philips-hue/.changeset/` before retiring Node-only files. Update `docs/bridges/philips-hue/`, then verify exact-image smoke and `test/select-bridges.test.mjs` and `test/select-release.test.mjs`.

## Phase 5: User Story 3 - Roll back either bridge independently (P3)

**Independent test**: Replace and restore each image in an isolated environment, with unchanged config, the old digest, and only one live consumer.

- [ ] T009 [P] [US3] Execute and record the AdGuard Home replacement/rollback in `docs/bridges/adguardhome/verification.md`; validate one telemetry read and command after each transition.
- [ ] T010 [P] [US3] Execute and record the Hue replacement/rollback in `docs/bridges/philips-hue/verification.md`; validate liveness, readiness, discovery, and one light command after each transition.

## Final Phase: Cross-cutting verification

- [ ] T011 Update the runtime/check matrix in `docs/development.md` and run the complete repository and guide checks in `specs/912-port-adguard-hue-to-rust/quickstart.md`; record exact evidence and remaining staging limits in the corresponding bridge verification guides. Verify other bridge jobs are unaffected.

## Dependencies & Execution Order

`T001 → T002 → T003 → T004 → T005 → T006 → T007 → T008 → (T009, T010) → T011`.

- **US1** delivers the independent AdGuard Home MVP. **US2** follows it to reuse verified broker test techniques, with no runtime dependency on AdGuard. **US3** validates independent rollback for both.
- After T008, run T009 and T010 in separate local fixture networks and record results in their respective guides. The read-only fixture checks within T003 and T006 may use separate isolated runs, but changes to shared CI/release files are ordered.

## Implementation Strategy

Verify AdGuard Home end to end before cutting over Hue. Keep both Node baseline digests available until both local rollback drills pass. Stop after verified code, docs and artifacts are ready for review; publication and production rollout follow separate approvals.
