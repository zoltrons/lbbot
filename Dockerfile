# CI builds the binary outside Docker (cached by rust-cache) and passes --build-arg BIN=prebuilt; local builds compile here.
ARG BIN=build

FROM rust:1-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src src
COPY migrations migrations
# Fonts for the iceberg picture are compiled into the binary (include_bytes!).
COPY assets assets
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked && cp /src/target/release/lbbot /src/lbbot

# A bookworm-built lbbot in the context root (glibc must not be newer than distroless's 2.36).
FROM scratch AS prebuilt
COPY --chmod=755 lbbot /src/lbbot

FROM ${BIN} AS bin

# Chart labels fall back to these for glyphs the bundled fonts lack (fontdb scans /usr/share/fonts).
FROM debian:bookworm-slim AS fonts
RUN apt-get update && apt-get install -y --no-install-recommends fonts-dejavu-core fonts-wqy-zenhei
# The telemetry snapshot's directory; a new named volume copies its owner (distroless nonroot, 65532).
RUN mkdir -p /out/var/lib/lbbot

# glibc, libgcc and CA certificates only: no shell or package manager (Dec 2026: 241 MB debian-slim image before).
FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=fonts /usr/share/fonts/truetype/dejavu /usr/share/fonts/truetype/dejavu
COPY --from=fonts /usr/share/fonts/truetype/wqy /usr/share/fonts/truetype/wqy
COPY --from=fonts --chown=65532:65532 /out/var/lib/lbbot /var/lib/lbbot
COPY --from=bin /src/lbbot /usr/local/bin/lbbot
CMD ["lbbot"]
