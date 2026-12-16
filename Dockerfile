FROM node:22-bookworm-slim AS web

WORKDIR /web

COPY web/package.json web/package-lock.json ./

RUN npm ci

COPY web ./

RUN npm run build

FROM rust:slim-bookworm AS builder

WORKDIR /app

RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./

RUN mkdir src && echo "fn main() {}" > src/main.rs && cargo build --release && rm -rf src

COPY build.rs ./
COPY src ./src
COPY --from=web /web/dist ./web/dist

RUN touch src/main.rs && cargo build --release

FROM debian:bookworm-slim AS runtime

WORKDIR /app

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    curl \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/gyroxide /app/gyroxide

RUN mkdir -p /app/logs /app/data

VOLUME ["/app/logs", "/app/data"]

EXPOSE 8080 49152

CMD ["/app/gyroxide"]
