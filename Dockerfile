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
# The telemetry snapshot's directory; a new named volume copies its owner (distroless nonroot, 65532).
RUN mkdir -p /out/var/lib/lbbot

# Chart labels fall back to these for glyphs the bundled fonts lack (fontdb scans /usr/share/fonts).
FROM debian:bookworm-slim AS fonts
RUN apt-get update && apt-get install -y --no-install-recommends fonts-dejavu-core fonts-wqy-zenhei

# glibc, libgcc and CA certificates only: no shell or package manager (Dec 2026: 241 MB debian-slim image before).
FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=fonts /usr/share/fonts/truetype/dejavu /usr/share/fonts/truetype/dejavu
COPY --from=fonts /usr/share/fonts/truetype/wqy /usr/share/fonts/truetype/wqy
COPY --from=build --chown=65532:65532 /out/var/lib/lbbot /var/lib/lbbot
COPY --from=build /src/lbbot /usr/local/bin/lbbot
CMD ["lbbot"]
