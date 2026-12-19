#!/usr/bin/env bash
# Build the validation image and run one batch of inspected records.
# Usage:
#   bash sandbox.sh build <blasto-repo> <static-blasto> <rust-toolchain>
#   bash sandbox.sh run < reviewed.jsonl > validation.jsonl
set -euo pipefail

snapshot=900e0cbce6f309ec62406faf692cfc38e03b9f2a
base=rust:1.88-bookworm@sha256:af306cfa71d987911a781c37b59d7d67d934f49684058f96cf72079c3626bfe0
image=syntax-03-validation:local
toolchain=1.88.0-x86_64-unknown-linux-gnu
here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
docker_local=(env -u DOCKER_HOST -u DOCKER_CONTEXT -u DOCKER_TLS -u DOCKER_TLS_VERIFY
    -u DOCKER_CERT_PATH docker --host=unix:///var/run/docker.sock)

build_image() {
    local repo=${1:?Blasto repository path required}
    local compiler=${2:?static pinned Blasto executable required}
    local rust=${3:?Rust 1.88.0 toolchain directory required}
    local python_root python_exec node_exec
    python_root=$(python3 -c 'import sys; print(sys.base_prefix)')
    python_exec=$(python3 -c 'import sys; print(sys.executable)')
    node_exec=$(command -v node)
    test "$("$python_exec" --version)" = "Python 3.12.14"
    test "$("$node_exec" --version)" = "v24.22.3"
    test "$("$compiler" --version)" = "blasto 0.4.0"
    "$rust/bin/rustc" --version | grep -q '^rustc 1\.88\.0 '

    build_context=$(mktemp -d "${SYNTAX03_SCRATCH_DIR:-$PWD}/syntax03-image.XXXXXXXX")
    trap 'rm -rf -- "$build_context"' EXIT
    install -d -m 755 "$build_context/python/bin" "$build_context/python/lib"
    install -m 755 "$python_exec" "$build_context/python/bin/python3.12"
    tar -cf - --exclude=site-packages --exclude=test --exclude=__pycache__ \
        -C "$python_root/lib" python3.12 | tar -xf - -C "$build_context/python/lib"
    cp -a "$rust/lib/rustlib/wasm32-wasip1" "$build_context/wasm32-wasip1"
    chmod -R a+rX "$build_context/python"
    find "$build_context/wasm32-wasip1" -type d -exec chmod 755 {} +
    find "$build_context/wasm32-wasip1" -type f -exec chmod 644 {} +
    install -m 755 "$node_exec" "$build_context/node"
    install -m 755 "$compiler" "$build_context/blasto"
    install -m 644 "$here/validate.py" "$build_context/validate.py"
    git -C "$repo" show "$snapshot:tests/wasi.mjs" > "$build_context/wasi.mjs"
    chmod 644 "$build_context/wasi.mjs"

    cat > "$build_context/Dockerfile" <<EOF
FROM $base
COPY python /opt/syntax-python
COPY node /usr/local/bin/node
COPY wasm32-wasip1 /usr/local/rustup/toolchains/$toolchain/lib/rustlib/wasm32-wasip1
COPY blasto wasi.mjs validate.py /opt/syntax-03/
EOF
    "${docker_local[@]}" build --network=none -t "$image" "$build_context"
}

run_batch() {
    container_name="syntax03-$BASHPID-$RANDOM"
    trap '"${docker_local[@]}" rm -f "$container_name" >/dev/null 2>&1 || true' EXIT
    timeout --signal=TERM --kill-after=5s 180s \
        "${docker_local[@]}" run --rm --interactive --pull never --name "$container_name" \
        --network none --read-only --cap-drop ALL --security-opt no-new-privileges \
        --user 65534:65534 --workdir /tmp --entrypoint /usr/bin/env \
        --tmpfs /tmp:rw,nosuid,nodev,exec,size=192m,mode=1777 \
        --ulimit nproc=48:48 --ulimit nofile=128:128 --ulimit cpu=15:15 \
        --ulimit fsize=67108864:67108864 --ulimit core=0:0 \
        "$image" -i \
        PATH="/usr/local/rustup/toolchains/$toolchain/bin:/usr/local/bin:/usr/bin:/bin" \
        HOME=/tmp TMPDIR=/tmp LC_ALL=C.UTF-8 \
        /usr/bin/prlimit --as=3221225472:3221225472 -- \
        /opt/syntax-python/bin/python3.12 -I /opt/syntax-03/validate.py \
        --blasto /opt/syntax-03/blasto --wasi /opt/syntax-03/wasi.mjs
}

case ${1:-} in
    build) shift; build_image "$@" ;;
    run) run_batch ;;
    *) printf '%s\n' 'Usage: sandbox.sh build <repo> <static-blasto> <rust-toolchain> | run' >&2; exit 2 ;;
esac
