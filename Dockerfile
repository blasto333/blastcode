# Pin the multi-platform index so each build gets its native rustc and linker.
FROM rust:1.88.0-slim-bookworm@sha256:38bc5a86d998772d4aec2348656ed21438d20fcdce2795b56ca434cf21430d89 AS toolchain

FROM toolchain AS builder
WORKDIR /build
COPY Cargo.toml Cargo.lock LICENSE THIRD_PARTY_NOTICES.txt ./
COPY src/ src/
COPY benchmarks/open-model/contexts/short-v3.txt \
     benchmarks/open-model/contexts/text-v2.txt \
     benchmarks/open-model/contexts/reading.txt \
     benchmarks/open-model/contexts/cards.txt \
     benchmarks/open-model/contexts/
COPY examples/hello.blasto examples/
RUN cargo fetch --locked
RUN cargo build --release --locked --offline

# Blasto invokes rustc and the system linker when compiling user programs.
FROM toolchain
LABEL org.opencontainers.image.title="Blasto" \
      org.opencontainers.image.source="https://github.com/blasto333/blasto" \
      org.opencontainers.image.licenses="MIT"
WORKDIR /work
# Bypass rustup's per-user configuration, including overrides from mounted projects.
RUN ln -s "$(rustc --print sysroot)/bin" /opt/rust-bin \
    && mkdir -p /usr/local/share/doc/blasto \
    && chmod 1777 /work
ENV PATH="/opt/rust-bin:${PATH}" HOME=/tmp
COPY --from=builder /build/target/release/blasto /usr/local/bin/blasto
COPY --chmod=0644 LICENSE /usr/local/share/doc/blasto/LICENSE
USER 1000:1000
ENTRYPOINT ["blasto"]
CMD ["--help"]
