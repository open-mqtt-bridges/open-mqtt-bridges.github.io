FROM rust:1.100.0-bookworm AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY src ./src
RUN cargo build --locked --release

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /app/target/release/adguard-mqtt-bridge /usr/local/bin/
ENV BRIDGE_READY_PORT=38083
USER 1000:1000
ENTRYPOINT ["adguard-mqtt-bridge"]
