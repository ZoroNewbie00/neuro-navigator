# multi-stage build — keeps final image lean
FROM rust:1.88-slim AS builder


RUN apt-get update && apt-get install -y \
    pkg-config libssl-dev libsasl2-dev cmake g++ libcurl4-openssl-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY Cargo.toml ./
# cache deps layer
RUN mkdir src && echo "fn main(){}" > src/main.rs && cargo build --release && rm -rf src

COPY src ./src
RUN touch src/main.rs && cargo build --release

# ---- final image ----
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates libssl3 libsasl2-2 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /app/target/release/neuro-api .

EXPOSE 8080 9090 50051
CMD ["./neuro-api"]
