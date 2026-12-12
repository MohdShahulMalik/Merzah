# syntax=docker/dockerfile:1

# Builds the Merzah Leptos SSR app for Hostless (or any Docker host).
# Runtime: Debian slim; the app binds 0.0.0.0:$PORT.

# ---------- CSS stage ----------
FROM oven/bun:1-debian AS css
WORKDIR /app
COPY package.json bun.lock postcss.config.js ./
RUN --mount=type=cache,target=/root/.bun/install/cache \
    bun install --frozen-lockfile
COPY style ./style
# Tailwind v4 scans source files for class names (@source in style/main.css).
# Without src/ here the Docker build generates almost no utilities, while
# local builds (full checkout) work fine — production CSS ends up near-empty.
COPY src ./src
RUN bun run build:css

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
    && wasm-bindgen --version \
    && rm -rf /tmp/wasm-bindgen.tar.gz "/tmp/wasm-bindgen-${WASM_BINDGEN_VERSION}-x86_64-unknown-linux-musl"
RUN ok=0; \
    for i in 1 2 3 4 5; do \
        if curl -LsSf --connect-timeout 30 -C - -o /tmp/binaryen.tar.gz \
            "https://github.com/WebAssembly/binaryen/releases/download/version_${BINARYEN_VERSION}/binaryen-version_${BINARYEN_VERSION}-x86_64-linux.tar.gz"; then ok=1; break; fi; \
        echo "binaryen download attempt $i failed, resuming"; sleep 5; \
    done; \
    test $ok -eq 1 \
    && tar -xzf /tmp/binaryen.tar.gz -C /tmp \
    && install -m 0755 "/tmp/binaryen-version_${BINARYEN_VERSION}/bin/wasm-opt" /usr/local/bin/wasm-opt \
    && wasm-opt --version \
    && rm -rf /tmp/binaryen.tar.gz "/tmp/binaryen-version_${BINARYEN_VERSION}"

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY assets ./assets
COPY --from=css /app/style/output ./style/output

# Cache mounts keep the registry and target directories out of image layers.
# They help repeat builds when the builder retains them, but a cold build
# must also fit the time limit. Copy the finished artifacts out of the mounts.
# Hostless imposes CPU quotas; nproc on Bookworm can report the larger host
# CPU count. Respect the cgroup quota; default to at most two jobs in case
# a parent quota is hidden by the builder. An explicit build arg can override.
ARG BUILD_JOBS=auto
# Optimize the server for compile time on low-CPU builders. This is scoped to
# the Docker server build: local release and the size-focused WASM profile
# are unchanged. Use --build-arg SERVER_OPT_LEVEL=3 for maximum optimization.
ARG SERVER_OPT_LEVEL=1
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/app/target \
    --mount=type=cache,target=/app/target-server <<'BUILD'
set -eu
jobs="$BUILD_JOBS"
if [ "$jobs" = auto ]; then
    jobs=$(nproc)
    [ "$jobs" -le 2 ] || jobs=2
    quota=-1
    period=1
    if [ -r /sys/fs/cgroup/cpu.max ]; then
        read -r quota period < /sys/fs/cgroup/cpu.max
    else
        for cpu_dir in /sys/fs/cgroup/cpu /sys/fs/cgroup/cpu,cpuacct; do
            if [ -r "$cpu_dir/cpu.cfs_quota_us" ]; then
                quota=$(cat "$cpu_dir/cpu.cfs_quota_us")
                period=$(cat "$cpu_dir/cpu.cfs_period_us")
                break
            fi
        done
    fi
    if [ "$quota" != max ] && [ "$quota" -gt 0 ] && [ "$period" -gt 0 ]; then
        limit=$((quota / period))
        [ "$limit" -ge 1 ] || limit=1
        [ "$jobs" -le "$limit" ] || jobs=$limit
    fi
fi
case "$jobs" in
    ''|*[!0-9]*|0) echo "BUILD_JOBS must be auto or a positive integer" >&2; exit 1 ;;
esac
export CARGO_BUILD_JOBS="$jobs" BINARYEN_CORES="$jobs"
echo "Building with $CARGO_BUILD_JOBS cargo job(s); server opt-level=$SERVER_OPT_LEVEL"
# Run phases sequentially so each can use the available cores without
# competing with another compiler/linker for the limited memory. Keep both
# logs visible; fail immediately rather than waiting for the other phase.
CARGO_PROFILE_RELEASE_OPT_LEVEL="$SERVER_OPT_LEVEL" CARGO_TARGET_DIR=/app/target-server \
    cargo leptos build --release --cargo-locked --server-only
cargo leptos build --release --cargo-locked --frontend-only
mkdir -p /out
cp /app/target-server/release/merzah /out/merzah
cp -a target/site /out/site
BUILD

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
