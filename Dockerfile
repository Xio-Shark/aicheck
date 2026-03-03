FROM rust:1.82-bookworm AS builder
WORKDIR /app
COPY . .
RUN cargo build --release -p aidoc-cli

FROM debian:bookworm-slim
RUN useradd -m -u 10001 aidoc
COPY --from=builder /app/target/release/aidoc /usr/local/bin/aidoc
USER aidoc
HEALTHCHECK --interval=30s --timeout=5s --start-period=5s --retries=3 CMD aidoc explain >/dev/null || exit 1
ENTRYPOINT ["aidoc"]
