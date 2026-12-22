FROM rust:1.92-slim-bookworm AS tools
RUN rustup target add wasm32-unknown-unknown

# Install the CLI that matches renderer/Cargo.lock without compiling it on every architecture.
FROM tools AS bindgen-arm64
ADD --checksum=sha256:52552984965fbd125efc6be052b3cb8872fb3c69559e4ec7775cbff64ed440cf \
    https://github.com/wasm-bindgen/wasm-bindgen/releases/download/0.2.100/wasm-bindgen-0.2.100-aarch64-unknown-linux-gnu.tar.gz /bindgen.tar.gz

FROM tools AS bindgen-amd64
ADD --checksum=sha256:63d6a38deb65bd7023c02bdf382ab66b0d2c0241c8582fd3413b5a808b8aeb5b \
    https://github.com/wasm-bindgen/wasm-bindgen/releases/download/0.2.100/wasm-bindgen-0.2.100-x86_64-unknown-linux-musl.tar.gz /bindgen.tar.gz

FROM bindgen-${TARGETARCH} AS dev
RUN tar -xzf /bindgen.tar.gz --strip-components=1 -C /usr/local/bin --wildcards '*/wasm-bindgen'
RUN --mount=type=cache,target=/usr/local/cargo/registry cargo install --locked cargo-sweep --version 0.7.0
COPY --from=node:24-bookworm-slim /usr/local/ /usr/local/
WORKDIR /app
ENV CARGO_TARGET_DIR=/app/target
