FROM rust:1.99.1 AS build

ARG GIT_HASH
ENV GIT_HASH=${GIT_HASH}

RUN apt-get update && apt-get install -y protobuf-compiler && rm -rf /var/lib/apt/lists/*

COPY auto-drive-edge/api /auto-drive-edge/api
COPY firmware/the-beginner-car-v1-wasm-firmware/api/auto-drive-common-types firmware/the-beginner-car-v1-wasm-firmware/api/auto-drive-common-types
COPY firmware/the-beginner-car-v1-wifi-firmware/api/the-beginner-car-tcp-protocol firmware/the-beginner-car-v1-wifi-firmware/api/the-beginner-car-tcp-protocol
COPY auto-drive-editor auto-drive-editor

WORKDIR /workspace
COPY auto-drive-cloud .

ENV PROTOC=/usr/bin/protoc

RUN cargo build --release --no-default-features --features production

FROM debian:bookworm-slim AS production

RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

COPY --from=build /workspace/target/release/auto-drive-cloud /bin/auto-drive-cloud
ENV RUST_LOG=INFO

ENTRYPOINT ["/bin/auto-drive-cloud"]
