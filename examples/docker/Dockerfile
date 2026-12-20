# BuildKit chooses a native toolchain for each target platform.
# Until the next release, compile the same source used by these examples.
# A release rehearsal overrides this argument and skips the source stage.
ARG BLASTO_IMAGE=source
FROM rust:1.88.0-slim-bookworm@sha256:38bc5a86d998772d4aec2348656ed21438d20fcdce2795b56ca434cf21430d89 AS source
WORKDIR /build
COPY Cargo.toml Cargo.lock LICENSE THIRD_PARTY_NOTICES.txt ./
COPY src/ src/
COPY examples/hello.blasto examples/
RUN cargo fetch --locked && cargo build --release --locked --offline \
    && install -m 0755 target/release/blasto /usr/local/bin/blasto

FROM ${BLASTO_IMAGE} AS builder
COPY --chmod=0444 examples/hello.blasto /work/hello.blasto
RUN blasto build /work/hello.blasto --release -o /work/hello

# Keep the system libraries required by the native executable.
FROM debian:bookworm-slim@sha256:8fc23199a66929a35c183c2592c022cd5a99f07fd512fc0e1b9cee4b7329fe2c
COPY --from=builder --chmod=0555 /work/hello /usr/local/bin/hello
COPY --chmod=0444 LICENSE /usr/local/share/doc/hello/LICENSE
USER 65532:65532
ENTRYPOINT ["/usr/local/bin/hello"]
