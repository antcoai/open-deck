# Multi-stage Dockerfile for opendeck-relay
FROM rust:1-bookworm AS builder
WORKDIR /src
COPY . .
RUN cargo build --release -p relay

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd -r -u 10001 -m -d /var/lib/opendeck-relay opendeck
COPY --from=builder /src/target/release/opendeck-relay /usr/local/bin/opendeck-relay
USER opendeck
WORKDIR /var/lib/opendeck-relay
ENV RELAY_ADDR=0.0.0.0:8787 \
    RELAY_DATA=/var/lib/opendeck-relay
VOLUME ["/var/lib/opendeck-relay"]
EXPOSE 8787
ENTRYPOINT ["/usr/local/bin/opendeck-relay"]
