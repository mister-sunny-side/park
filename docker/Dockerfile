# ── Stage 1: Build ───────────────────────────────────────────────────
FROM rust:1.88-bookworm AS build

WORKDIR /build

# Copy workspace manifests first for better layer caching
COPY Cargo.toml Cargo.lock* ./
COPY crates/common/Cargo.toml crates/common/Cargo.toml
COPY crates/web/Cargo.toml crates/web/Cargo.toml

# Create dummy sources for dep caching
RUN mkdir -p crates/common/src && echo "// dummy" > crates/common/src/lib.rs && \
    mkdir -p crates/web/src && echo "fn main() {}" > crates/web/src/main.rs && \
    cargo build --release -p park-web 2>/dev/null || true

# Copy real sources + content
COPY crates/ crates/
COPY docs/src/ docs/src/

# Touch source files to invalidate cache, then build for real
RUN touch crates/common/src/lib.rs crates/web/src/main.rs && \
    cargo build --release -p park-web

# ── Stage 2: Runtime ─────────────────────────────────────────────────
FROM debian:bookworm-slim AS runtime

RUN apt-get update && \
    apt-get install -y --no-install-recommends ca-certificates && \
    rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=build /build/target/release/park-web /app/park-web

EXPOSE 3000
ENV RUST_LOG=info

CMD ["/app/park-web"]
