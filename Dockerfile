# 1: FRONTEND
FROM node:22-alpine AS frontend-builder

WORKDIR /app/web

COPY web/package.json web/pnpm-lock.yaml ./
ENV COREPACK_ENABLE_DOWNLOAD_PROMPT=0
RUN corepack enable
RUN pnpm install --frozen-lockfile

COPY web/ ./
RUN pnpm build

# 2: BACKEND
FROM rust:1.94-slim-bookworm AS backend-builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && echo "" > src/lib.rs
RUN cargo build --release 2>/dev/null || true
RUN rm -rf src

COPY src/ src/
COPY migrations/ migrations/
COPY --from=frontend-builder /app/web/dist ./web/dist
RUN touch src/main.rs src/lib.rs && cargo build --release
# 3: RUNTIME
FROM debian:bookworm-slim AS runtime

LABEL org.opencontainers.image.title="NetWeave" \
    org.opencontainers.image.description="Lightweight IPAM & HomeLab Dashboard" \
    org.opencontainers.image.url="https://github.com/mi7chal/netweave" \
    org.opencontainers.image.source="https://github.com/mi7chal/netweave" \
    org.opencontainers.image.licenses="Apache-2.0"

RUN apt-get update && apt-get install -y \
    ca-certificates \
    curl \
    && rm -rf /var/lib/apt/lists/*

RUN useradd -r -s /bin/false netweave

WORKDIR /app

COPY --from=backend-builder /app/target/release/netweave ./


USER netweave

# todo add customisable port
EXPOSE 8789

ENV RUST_LOG=info

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD curl -f http://localhost:${SERVER_PORT:-8789}/api/auth/check-oidc || exit 1

CMD ["./netweave"]
