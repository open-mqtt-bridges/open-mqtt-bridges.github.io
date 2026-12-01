FROM rust:1.100.0-bookworm@sha256:75d26c23c24cc6ea1cdabf0714a6bff8fd7bf3248716043fd7ae86dac7f41b94 AS build
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY src/ src/
COPY third_party/ third_party/
RUN cargo build --release --locked --bin ping-mqtt-bridge

FROM debian:bookworm-slim@sha256:e67eeead736ff7bbe258ef088bff683635c561b1fcfefad0806c1df4ab49ce0e
LABEL org.opencontainers.image.title="Ping MQTT Bridge" \
      org.opencontainers.image.description="Publish Linux ICMP reachability and latency over MQTT" \
      org.opencontainers.image.source="https://github.com/open-mqtt-bridges/ping" \
      org.opencontainers.image.licenses="MIT"
COPY --from=build /build/target/release/ping-mqtt-bridge /usr/local/bin/
COPY LICENSE /usr/share/doc/ping-mqtt-bridge/LICENSE
COPY third_party/rumqttc-0.25.1/LICENSE /usr/share/doc/ping-mqtt-bridge/rumqttc-LICENSE
USER 65532:65532
ENTRYPOINT ["/usr/local/bin/ping-mqtt-bridge"]
CMD ["/etc/ping-mqtt-bridge/bridge.toml"]
