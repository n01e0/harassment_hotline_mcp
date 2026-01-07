FROM rust:1.92-bookworm AS builder
ARG TARGETARCH
RUN apt-get update \
    && apt-get install -y --no-install-recommends musl-tools \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
ENV RUSTFLAGS="-C target-feature=+crt-static"
RUN mkdir -p /out \
    && case "${TARGETARCH}" in \
        amd64) RUST_TARGET="x86_64-unknown-linux-musl" ;; \
        arm64) RUST_TARGET="aarch64-unknown-linux-musl" ;; \
        *) echo "unsupported arch: ${TARGETARCH}" && exit 1 ;; \
    esac \
    && rustup target add "${RUST_TARGET}" \
    && cargo build --release --target "${RUST_TARGET}" \
    && cp "target/${RUST_TARGET}/release/harassment_hotline_mcp" /out/harassment_hotline_mcp

FROM scratch
COPY --from=builder /out/harassment_hotline_mcp /harassment_hotline_mcp
EXPOSE 8080
ENTRYPOINT ["/harassment_hotline_mcp"]
