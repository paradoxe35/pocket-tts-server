# syntax=docker/dockerfile:1
FROM rust:1-bookworm AS build
RUN apt-get update && apt-get install -y --no-install-recommends cmake clang && rm -rf /var/lib/apt/lists/*
WORKDIR /src
COPY Cargo.toml Cargo.lock build.rs ./
COPY configs configs
COPY third_party third_party
COPY src src
COPY crates crates
COPY web web
# x86: a build for AVX2 CPUs (x86-64-v3) and one for older ones; the entrypoint picks at start.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/src/target \
    set -eux; \
    mkdir -p /out; \
    if [ "$(uname -m)" = "x86_64" ]; then \
      RUSTFLAGS="-C target-cpu=x86-64-v3" cargo build --release --locked; \
      cp target/release/pocket-tts-server /out/pocket-tts-server-v3; \
      RUSTFLAGS="-C target-cpu=x86-64-v2" cargo build --release --locked --target-dir target/v2; \
      cp target/v2/release/pocket-tts-server /out/pocket-tts-server-v2; \
    else \
      cargo build --release --locked; \
      cp target/release/pocket-tts-server /out/pocket-tts-server; \
    fi

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/* \
    && useradd --create-home --uid 10001 tts && mkdir -p /data && chown tts /data
COPY --from=build /out/ /usr/local/bin/
COPY docker/entrypoint.sh /usr/local/bin/pocket-tts-server-start
ENV HOST=0.0.0.0 PORT=8000 DATA_DIR=/data
VOLUME /data
EXPOSE 8000
USER tts
HEALTHCHECK --interval=30s --timeout=5s --start-period=30m CMD ["pocket-tts-server-start", "--healthcheck"]
ENTRYPOINT ["pocket-tts-server-start"]
