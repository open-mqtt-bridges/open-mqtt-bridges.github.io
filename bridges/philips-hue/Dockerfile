FROM rust:1.100.0-bookworm AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY src ./src
RUN cargo build --locked --release

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 bridge
WORKDIR /app
COPY --from=build /app/target/release/hue-mqtt-bridge /usr/local/bin/
COPY config/config.example.yml /app/config/config.example.yml
ENV CONFIG_FILE=/app/config/config.yml
USER 10001
HEALTHCHECK --interval=30s --timeout=5s --start-period=20s --retries=3 CMD ["hue-mqtt-bridge", "--healthcheck"]
ENTRYPOINT ["hue-mqtt-bridge"]
