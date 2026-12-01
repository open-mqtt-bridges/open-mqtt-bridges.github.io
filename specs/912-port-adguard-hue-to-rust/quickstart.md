# Quickstart: Validate Both Rust Ports

Run these checks during implementation, first for AdGuard Home, then for Hue. Candidate commands below require the planned crates and harnesses; this document does not record executed tests.

## Prerequisites and baseline

From the repository root, use Docker with Linux/amd64 support, the Rust toolchain pinned in each crate, and the repository's Node/pnpm versions for root tooling. Use disposable Mosquitto and HTTP stub fixtures, throwaway certificates and synthetic credentials. Do not bind test services publicly.

```bash
baseline="$(mktemp -d /tmp/opencode/bridge-baseline.XXXXXX)"
git worktree add --detach "$baseline" 2b167bd
docker build -t adguard-node:baseline "$baseline/bridges/adguardhome"
docker buildx build --load --build-context "bridge-libs=$baseline/libs" \
  -t hue-node:baseline "$baseline/bridges/philips-hue"
bash "$baseline/bridges/adguardhome/test/container-smoke.sh" adguard-node:baseline
python3 bridges/adguardhome/tests/fixtures/check_adguard_image.py \
  adguard-node:baseline --expect-legacy-parse-failure
```

For the Hue startup fixture, run Mosquitto `2.0.22` with `listener 1883` and `allow_anonymous true` on an internal Docker network only, with the network alias `broker`. Run `hue-node:baseline` on the same network with this fixture mounted read-only at `/app/config/config.yml`:

```yaml
mqtt: { host: broker, clientId: hue-baseline }
instances:
  - { id: test, topic: fixture/hue, host: '127.0.0.1:9', username: fixture }
```

From within the Hue container, assert that `http://127.0.0.1:3000/health` and `/readyz` return `200`. The startup fixture has no reachable Hue API; broker readiness must still report `{"status":"ok"}`.

Baseline validation (T001): both Node images built on Linux/amd64. AdGuard's image build passed its five Node tests; its container smoke passed startup, broker loss, and recovery. Hue reported `hue-mqtt-bridge` version `1.0.3` and returned `200` from both probes.

AdGuard behavior capture (T003): all four output-switch combinations passed for status, statistics, and both forms of the protection command. The Node process exited on malformed JSON without sending an upstream request; the candidate must keep processing. Run the candidate against the same harness without `--expect-legacy-parse-failure`.

Capture the [compatibility contract](contracts/compatibility.md) against these images before replacing the Node code. Run old and new consumers in turn with the same configuration. After testing, remove the disposable fixture worktree with `git worktree remove "$baseline"`.

## Candidate checks

Run after each bridge implementation, passing `adguardhome` or `philips-hue` as `slug`:

```bash
slug=adguardhome
(
  cd "bridges/$slug"
  cargo fmt --all --check
  cargo clippy --locked --all-targets --all-features -- -D warnings
  cargo test --locked --all-targets --all-features
  cargo test --locked --test broker_contract -- --ignored
  cargo build --locked --release
)
docker build --platform linux/amd64 -t "$slug:local" "bridges/$slug"
```

The planned `broker_contract` fixture requires `mosquitto` on `PATH`; use a temporary broker listening on loopback. With each local image, run the established CI smoke entry point after its native probe has been wired. Verify that the exact image starts as the non-root UID, reads the original mount read-only, and recovers after broker stop/restart. The final image must run its probe without Node. Also run the release smoke against an OCI-labeled build using the detected image ID, matching Cargo version/revision, and tagged source path; exercise one legacy Node smoke path to protect old tags.

## Expected end-to-end results

| Scenario                 | Expected result                                                                                                                                                                                                                                                                                                      |
| ------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| AdGuard polling/commands | Whole JSON and flattened keys match each selected output switch. Poll backoff and recovery work; polling disabled leaves command operation intact. Duration and HTTP body match; malformed input issues no write and the next valid command succeeds.                                                                |
| AdGuard TLS              | Public or configured private CA trust succeeds with matching hostname. Untrusted and wrong-host certificates fail and readiness stays false. Exercise broker reconnect with saved/lost session and disconnect before SUBACK.                                                                                         |
| Hue discovery and writes | Two enabled instances publish only to their own roots; a disabled instance sends no requests. Nested values stay in the JSON topics. Valid updates and manual refresh work; invalid and unknown-light inputs issue no writes. Check overlapping refreshes and same-light writes.                                     |
| Hue probe behavior       | `/health` remains live with the expected name and version when the broker is disconnected. `/readyz` becomes ready only after all active subscriptions are acknowledged; test one rejected subscription, later recovery, an all-disabled config, and CORS preflight.                                                 |
| Replacement and rollback | Keep the prior image reference/digest; stop the old consumer before starting the candidate with the same config and mounts. Check a representative command and telemetry. Stop the candidate and restart the old digest with the unchanged configuration; repeat the same check. Perform separately for each bridge. |

## Repository checks

```bash
pnpm install --frozen-lockfile
pnpm --dir docs install --frozen-lockfile
pnpm lint
pnpm format:check
pnpm typecheck
pnpm test
pnpm build
pnpm check
```

Check selector coverage for each slug, version mismatch rejection, exact registry aliases, and unaffected bridge selection. Before any separately approved rollout, repeat the representative read/command and rollback checks on explicitly designated staging equipment.
