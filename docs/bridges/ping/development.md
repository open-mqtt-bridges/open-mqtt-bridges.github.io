# Development

Run the following checks from `bridges/ping/` on Linux. Cargo uses the toolchain pinned in `rust-toolchain.toml` and the dependency versions in `Cargo.lock`.

```bash
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

## Broker integration

Install Mosquitto and make `mosquitto` available on `PATH`, then run the integration test separately:

```bash
cargo test --locked --test mqtt_broker -- --ignored
```

This is the same opt-in broker test used by CI. When changing the container setup, follow [Deployment](./deployment.md) and check that the container can publish a result for a known reachable IPv4 target.
