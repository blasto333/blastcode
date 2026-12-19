# Match the project's Rust image. Build only from the small staged context in isolate.py.
FROM rust:1.88.0-slim-bookworm@sha256:38bc5a86d998772d4aec2348656ed21438d20fcdce2795b56ca434cf21430d89 AS toolchain

FROM toolchain AS builder
WORKDIR /build
ADD compiler.tar ./
COPY vendor/ vendor/
RUN cargo build --locked --offline --release --config 'source.crates-io.replace-with="vendored"' --config 'source.vendored.directory="vendor"'

FROM toolchain
ENV PATH="/usr/local/rustup/toolchains/1.88.0-x86_64-unknown-linux-gnu/bin:/usr/local/bin:/usr/bin:/bin" HOME="/tmp"
COPY --chmod=755 wasm32-wasip1/ /usr/local/rustup/toolchains/1.88.0-x86_64-unknown-linux-gnu/lib/rustlib/wasm32-wasip1/
COPY --from=builder /build/target/release/blasto /usr/local/bin/
COPY --chmod=755 node /usr/local/bin/
COPY --chmod=644 runner.cjs wasi.mjs /
WORKDIR /tmp
USER 65534:65534
ENTRYPOINT ["/usr/bin/timeout", "-k", "2s", "45s", "/usr/bin/prlimit", "--as=2147483648:2147483648", "--", "/usr/local/bin/node", "/runner.cjs"]
