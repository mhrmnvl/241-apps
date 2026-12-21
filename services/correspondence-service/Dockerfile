FROM lukemathwalker/cargo-chef:latest-rust-1-bookworm AS chef
WORKDIR /app

FROM chef AS planner
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY crates ./crates
COPY services ./services
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
COPY rust-toolchain.toml ./
RUN cargo chef cook --release --recipe-path recipe.json
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY services ./services
RUN cargo build --release --package correspondence-service --bin correspondence-service

FROM gcr.io/distroless/cc-debian12:nonroot AS runtime
WORKDIR /app
COPY --from=builder /app/target/release/correspondence-service /usr/local/bin/correspondence-service
ENV PORT=4400
ENV TOKIO_WORKER_THREADS=1
ENV SCHOOL_TIME_ZONE=Asia/Jakarta
EXPOSE 4400
HEALTHCHECK --interval=15s --timeout=5s --start-period=10s --retries=5 \
  CMD ["/usr/local/bin/correspondence-service", "--healthcheck"]
ENTRYPOINT ["/usr/local/bin/correspondence-service"]
