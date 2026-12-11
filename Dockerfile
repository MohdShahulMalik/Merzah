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
        tar \
    && rm -rf /var/lib/apt/lists/* \
    && rustup target add wasm32-unknown-unknown

# Prebuilt cargo-leptos; compiling it from source would take 10+ minutes.
ARG CARGO_LEPTOS_VERSION=0.3.11
RUN curl --proto '=https' --tlsv1.2 -LsSf \
        "https://github.com/leptos-rs/cargo-leptos/releases/download/v${CARGO_LEPTOS_VERSION}/cargo-leptos-installer.sh" \
        | sh

# Preinstall the exact wasm tools cargo-leptos 0.3.11 wants. Without these
# it downloads them from GitHub in the middle of the frontend build, which
# took about 5 minutes on a slow network and happens again on every cold
# cache. As their own layer they are reused by Docker layer cache instead.
# WASM_BINDGEN_VERSION must match the wasm-bindgen crate in Cargo.lock.
ARG WASM_BINDGEN_VERSION=0.2.130
ARG BINARYEN_VERSION=123
# Downloads resume on failure (-C -) with retries. A plain pipe into tar
# loses everything when the connection resets near the end of the file.
RUN ok=0; \
    for i in 1 2 3 4 5; do \
        if curl -LsSf --connect-timeout 30 -C - -o /tmp/wasm-bindgen.tar.gz \
            "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/${WASM_BINDGEN_VERSION}/wasm-bindgen-${WASM_BINDGEN_VERSION}-x86_64-unknown-linux-musl.tar.gz"; then ok=1; break; fi; \
        echo "wasm-bindgen download attempt $i failed, resuming"; sleep 5; \
    done; \
    test $ok -eq 1 \
    && tar -xzf /tmp/wasm-bindgen.tar.gz -C /tmp \
    && install -m 0755 "/tmp/wasm-bindgen-${WASM_BINDGEN_VERSION}-x86_64-unknown-linux-musl/wasm-bindgen" /usr/local/bin/wasm-bindgen \
    && wasm-bindgen --version
RUN ok=0; \
    for i in 1 2 3 4 5; do \
        if curl -LsSf --connect-timeout 30 -C - -o /tmp/binaryen.tar.gz \
            "https://github.com/WebAssembly/binaryen/releases/download/version_${BINARYEN_VERSION}/binaryen-version_${BINARYEN_VERSION}-x86_64-linux.tar.gz"; then ok=1; break; fi; \
        echo "binaryen download attempt $i failed, resuming"; sleep 5; \
    done; \
    test $ok -eq 1 \
    && tar -xzf /tmp/binaryen.tar.gz -C /tmp \
    && install -m 0755 "/tmp/binaryen-version_${BINARYEN_VERSION}/bin/wasm-opt" /usr/local/bin/wasm-opt \
    && wasm-opt --version

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY assets ./assets
COPY --from=css /app/style/output ./style/output

# Cache mounts keep the cargo registry and the target dirs out of the image
# layers. On a builder with a persistent cache (Hostless imports and exports
# one) repeat builds reuse already compiled dependencies instead of
# recompiling all ~600 crates because one source file changed. It also stops
# multi-GB target layers being written out on every build, which alone took
# about 6 minutes in the failed 30 minute build.
# Artifacts are copied to /out inside the same RUN because cache mount
# contents do not become part of a layer for later stages to copy from.
#
# Server and frontend build at the same time. cargo-leptos builds them one
# after the other, so the server sat idle while wasm compiled and the other
# way round. Separate CARGO_TARGET_DIR values give each cargo invocation its
# own target lock, so neither blocks the other. cargo-leptos puts the wasm
# build in /app/target/front and the site in /app/target/site; the server
# binary lands in /app/target-server/release. Jobs are split across the two
# builds so together they use roughly nproc rustc processes, not twice that.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/app/target \
    --mount=type=cache,target=/app/target-server \
    JOBS=$(nproc); JOBS=$((JOBS / 2)); if [ $JOBS -lt 1 ]; then JOBS=1; fi; \
    CARGO_BUILD_JOBS=$JOBS CARGO_TARGET_DIR=/app/target-server cargo leptos build --release --server-only > /tmp/server-build.log 2>&1 & \
    SERVER_PID=$!; \
    CARGO_BUILD_JOBS=$JOBS cargo leptos build --release --frontend-only; \
    FRONT_STATUS=$?; \
    wait $SERVER_PID; \
    SERVER_STATUS=$?; \
    if [ $FRONT_STATUS -ne 0 ]; then echo "--- server build log tail ---"; tail -n 50 /tmp/server-build.log; exit $FRONT_STATUS; fi; \
    if [ $SERVER_STATUS -ne 0 ]; then echo "--- server build log tail ---"; tail -n 50 /tmp/server-build.log; exit $SERVER_STATUS; fi; \
    echo "--- server build tail ---"; tail -n 5 /tmp/server-build.log; \
    mkdir -p /out \
    && cp /app/target-server/release/merzah /out/merzah \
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
