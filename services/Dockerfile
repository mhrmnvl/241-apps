FROM lukemathwalker/cargo-chef:latest-rust-1.100.1-bookworm@sha256:6d9504e5ce87e572bfd4f624899d3179c00206b2e7b02d9e03c332c6a17d384b AS chef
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
ARG PACKAGES
RUN test -n "$PACKAGES" && for name in $PACKAGES; do set -- "$@" --package "$name" --bin "$name"; done && cargo build --release --locked "$@"

FROM gcr.io/distroless/cc-debian12:nonroot@sha256:9dac0a79194e45a7da0158a9c6da57b217585af0786db3845d1f0ec1a0dd182f
ARG SERVICE
WORKDIR /app
COPY --from=builder /app/target/release/${SERVICE} /usr/local/bin/service
ENV TOKIO_WORKER_THREADS=1
ENV MALLOC_MMAP_THRESHOLD_=131072
ENV SCHOOL_TIME_ZONE=Asia/Jakarta
HEALTHCHECK --interval=15s --timeout=5s --start-period=10s --retries=5 \
  CMD ["/usr/local/bin/service", "--healthcheck"]
ENTRYPOINT ["/usr/local/bin/service"]
