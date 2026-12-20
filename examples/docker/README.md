# One application image for two architectures

The [Dockerfile](Dockerfile) builds [hello.blasto](../hello.blasto) using the compiler from this checkout. It builds Blasto in a pinned multi-platform Rust image. Published Blasto 0.4.0 packages use earlier syntax. The final Debian image contains the executable, license and base system libraries. It runs as a non-root user without the compiler or Rust toolchain.

From the repository root, build and run for the current Docker host.

```sh
docker build -f examples/docker/Dockerfile -t blasto-hello:local .
docker run --rm --network none --read-only --cap-drop ALL blasto-hello:local
```

Expect `Hello, Blasto!`. The first build fetches the locked Rust dependencies.

## Publish an application you own

Use a Buildx builder with Linux amd64 and arm64 support. Check with `docker buildx inspect --bootstrap`. Native builder nodes work best for compilation. Emulation can be slower. The Docker daemon must be able to execute build steps for both platforms.

After logging in to a registry, set `IMAGE` to a tag you control. The following command uploads both platform images and their shared index.

```sh
docker buildx build --platform linux/amd64,linux/arm64 \
  -f examples/docker/Dockerfile -t "${IMAGE:?Set IMAGE to your registry and tag}" --push .
docker buildx imagetools inspect "$IMAGE"
```

BuildKit chooses the matching compiler and runtime for each target. An Intel Linux server pulls the amd64 application. Docker Desktop on Apple Silicon normally pulls the arm64 Linux application. Both run Linux executables. A macOS application needs a macOS build.

The [compiler release workflow](../../.github/workflows/docker.yml) uses separate native runners and overrides `BLASTO_IMAGE` with the candidate compiler on each. It checks the application architecture and output before pushing the compiler. The sample application stays local to each runner.
