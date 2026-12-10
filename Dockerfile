# syntax=docker/dockerfile:1

# Builds the Merzah Leptos SSR app for Hostless (or any Docker host).
# Runtime: Debian slim; the app binds 0.0.0.0:$PORT.

# ---------- CSS stage ----------
FROM oven/bun:1-debian AS css
WORKDIR /app
COPY package.json bun.lock postcss.config.js ./
COPY style ./style
# Tailwind v4 scans source files for class names (@source in style/main.css).
# Without src/ here the Docker build generates almost no utilities, while
# local builds (full checkout) work fine — production CSS ends up near-empty.
COPY src ./src
RUN --mount=type=cache,target=/root/.bun/install/cache \
    bun install --frozen-lockfile \
    && bun run build:css

# ---------- Rust build stage ----------
FROM rust:1-bookworm AS build
# No libssl-dev: reqwest now uses rustls, so nothing compiles OpenSSL.
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        pkg-config \
        curl \
        ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && rustup target add wasm32-unknown-unknown

# Prebuilt cargo-leptos; compiling it from source would take 10+ minutes.
ARG CARGO_LEPTOS_VERSION=0.3.11
RUN curl --proto '=https' --tlsv1.2 -LsSf \
        "https://github.com/leptos-rs/cargo-leptos/releases/download/v${CARGO_LEPTOS_VERSION}/cargo-leptos-installer.sh" \
        | sh

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY assets ./assets
COPY --from=css /app/style/output ./style/output

# Cache mounts keep the cargo registry and the whole target dir out of the
# image layers. On a builder with a persistent cache (Hostless imports and
# exports one) repeat builds reuse already compiled dependencies instead of
# recompiling all ~600 crates because one source file changed. It also stops
# multi-GB target layers being written out on every build, which alone took
# about 6 minutes in the failed 30 minute build.
# Artifacts are copied to /out inside the same RUN because cache mount
# contents do not become part of a layer for later stages to copy from.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/app/target \
    cargo leptos build --release \
    && mkdir -p /out \
    && cp target/release/merzah /out/merzah \
    && cp -a target/site /out/site

# ---------- Runtime stage ----------
FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=build /out/merzah /app/merzah
COPY --from=build /out/site /app/site

ENV LEPTOS_SITE_ROOT=/app/site \
    LEPTOS_ENV=PROD

# Hostless sets PORT; default to 8080 for local docker runs.
EXPOSE 8080
CMD ["sh", "-c", "LEPTOS_SITE_ADDR=0.0.0.0:${PORT:-8080} ./merzah"]
