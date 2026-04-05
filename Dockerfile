FROM lukemathwalker/cargo-chef:latest-rust-1 AS chef
WORKDIR /olvid-webhooks

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder 
COPY --from=planner /olvid-webhooks/recipe.json recipe.json

RUN cargo chef cook --release --recipe-path recipe.json
# Build application
RUN apt-get update \
 && DEBIAN_FRONTEND=noninteractive \
    apt-get install --no-install-recommends --assume-yes \
      protobuf-compiler
COPY . .

ENV SQLX_OFFLINE="true"
RUN cargo build --release --bin olvid-webhooks

FROM debian:trixie-slim AS runtime
WORKDIR /olvid-webhooks
COPY --from=builder /olvid-webhooks/target/release/olvid-webhooks /usr/local/bin
ENTRYPOINT ["/usr/local/bin/olvid-webhooks"]