FROM lukemathwalker/cargo-chef:latest-rust-1 AS chef

RUN apt-get update && apt-get install -y protobuf-compiler && rm -rf /var/lib/apt/lists/* && \
    rustup component add rustfmt clippy

ENV PROTOC=/usr/bin/protoc

WORKDIR /workspace

FROM chef AS planner

COPY auto-drive-edge/api /auto-drive-edge/api
COPY firmware/the-beginner-car-v1-wifi-firmware/api/the-beginner-car-tcp-protocol /firmware/the-beginner-car-v1-wifi-firmware/api/the-beginner-car-tcp-protocol
COPY auto-drive-editor /auto-drive-editor

COPY auto-drive-cloud .

RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder

ARG GIT_HASH
ENV GIT_HASH=${GIT_HASH}

COPY --from=planner /workspace/recipe.json recipe.json
COPY auto-drive-edge/api /auto-drive-edge/api
COPY firmware/the-beginner-car-v1-wifi-firmware/api/the-beginner-car-tcp-protocol /firmware/the-beginner-car-v1-wifi-firmware/api/the-beginner-car-tcp-protocol
COPY auto-drive-editor /auto-drive-editor
COPY auto-drive-cloud/api ./api

RUN cargo chef cook --release --locked --no-default-features --features production --recipe-path recipe.json

COPY auto-drive-cloud .

RUN cargo fmt --check && \
    cargo clippy --workspace --all-targets --release -- -D warnings && \
    cargo build --release --locked --no-default-features --features production

FROM debian:bookworm-slim AS production

RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

COPY --from=builder /workspace/target/release/auto-drive-cloud /bin/auto-drive-cloud

ENV RUST_LOG=INFO

ENTRYPOINT ["/bin/auto-drive-cloud"]