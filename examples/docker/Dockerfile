# BuildKit chooses a native toolchain for each target platform.
ARG BLASTO_IMAGE=blasto333/blasto:0.2.0@sha256:0ac3331a32b72bbe95aed44e4dd38199c9d077618fb9183215ff8b006cbf2a53
FROM ${BLASTO_IMAGE} AS builder
COPY --chmod=0444 examples/hello.blasto /work/hello.blasto
RUN blasto build /work/hello.blasto --release -o /work/hello

# Keep the system libraries required by the native executable.
FROM debian:bookworm-slim@sha256:8fc23199a66929a35c183c2592c022cd5a99f07fd512fc0e1b9cee4b7329fe2c
COPY --from=builder --chmod=0555 /work/hello /usr/local/bin/hello
COPY --chmod=0444 LICENSE /usr/local/share/doc/hello/LICENSE
USER 65532:65532
ENTRYPOINT ["/usr/local/bin/hello"]
