#!/usr/bin/env bash
# Run once from the repository root on a Linux x86-64 host. Supply the
# TypeScript package directory as the first argument. Never mount a checkout.
set -euo pipefail
unset DOCKER_HOST DOCKER_CONTEXT DOCKER_TLS DOCKER_TLS_VERIFY DOCKER_CERT_PATH
docker_local() { docker --host=unix:///var/run/docker.sock "$@"; }

base=python:3.12.14-trixie@sha256:4d1caded1f729ae443eb803f26ffde7b61e696aeaef62f099abb6dd6b14257c7
volume=blasto-syntax16-v1
if docker_local volume inspect "$volume" >/dev/null 2>&1; then
    echo "Use a fresh local Docker environment. Volume $volume already exists." >&2
    exit 1
fi
docker_local pull "$base"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/image" "$work/tools" "$work/tools/bin"
for dir in bin lib lib64; do ln -s "usr/$dir" "$work/image/$dir"; done
tar -C "$work/image" -cf - bin lib lib64 | docker_local import - blasto-syntax16:v1

# Seed one tool volume with /usr from the pinned image and only the
# requested binaries and libraries. VFS would copy >1 GiB on every launch.
rust=$(rustc --print sysroot)
cp "$rust/bin/rustc" "$(command -v node)" target/release/blasto "$work/tools/bin/"
cp -r "$rust/lib" "$work/tools/lib"
cp -r "$1" "$work/tools/typescript"
chmod -R a+rX "$work/tools"
ln -s /usr/bin/gcc "$work/tools/bin/cc"
docker_local volume create "$volume"
tar -C "$work/tools" -cf - bin lib typescript |
  docker_local run --rm -i --pull=never --network=none --read-only \
    --mount "type=volume,source=$volume,target=/usr" "$base" \
    sh -ec 'mkdir /usr/tools && tar -C /usr/tools -xf - --no-same-owner'
